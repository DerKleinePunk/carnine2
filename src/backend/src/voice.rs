//! Spoken turn announcements: text to speech on the device.
//!
//! The map library says what to speak and when; this module turns the text
//! into a WAV file and hands it to the player, which plays it over the music.
//! Speech comes from sherpa-onnx (a Piper/VITS voice), loaded at run time from
//! `library_dir` - without the library or the voice the backend runs on with
//! no speech, so it starts and tests the same in WSL.
//!
//! Synthesis runs on one thread of its own, pinned to one core (`cpu`), so
//! the map's UI and raster threads keep the other three: measured on a Pi 4
//! (2026-10-06), the raster thread then waits no longer than without speech.
//! Texts announced ahead (`prepare`) are synthesized in the background and
//! kept, so the announcement itself only plays a file - straight from the
//! caller's thread, without waiting for a sentence being synthesized.
//! Fixed sentences (`[voice] fixed_texts`, the rerouting sentence) are
//! synthesized once the voice is on and a first route was prepared (or after
//! `FIXED_TEXTS_WAIT` without one), when nothing else waits, and stay in the
//! cache for good, whether or not a prepared list got to them.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;

use anyhow::{Context, Result};
use tracing::{info, warn};

use crate::config::VoiceConfig;
use crate::database::SavedVoiceSettings;
use crate::media_player::{AnnouncementLevels, AnnouncementPriority};

/// Synthesized speech, mono.
#[derive(Debug, Clone, PartialEq)]
pub struct Speech {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

/// Turns text into speech.
pub trait Synthesizer: Send {
    fn synthesize(&mut self, text: &str) -> Result<Speech>;
}

/// Plays a finished announcement; the backend wires it to the media player.
pub type AnnouncementSink = Box<dyn Fn(&Path, AnnouncementPriority) + Send + Sync>;

/// Builds the synthesizer on the voice thread; it may take seconds (the
/// voice model is loaded there, not on the caller's thread).
pub type SynthesizerFactory = Box<dyn FnOnce() -> Result<Box<dyn Synthesizer>> + Send>;

/// How many synthesized texts stay on disk.
const CACHE_ENTRIES: usize = 200;

/// How long fixed texts wait for a first route before they are synthesized
/// anyway. The rerouting sentence is only spoken on a route, so this is a
/// safety net, not a deadline.
#[cfg(not(test))]
const FIXED_TEXTS_WAIT: std::time::Duration = std::time::Duration::from_secs(20);
#[cfg(test)]
const FIXED_TEXTS_WAIT: std::time::Duration = std::time::Duration::from_millis(300);

/// How long dropping the voice waits for its thread to put the voice away.
/// A sentence being synthesized is finished first (about a second on a
/// Pi 4); a voice stuck longer is left behind so the backend still stops.
const STOP_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

enum Command {
    Prepare(Vec<String>),
    /// The fixed texts, sent whenever the voice is switched on.
    Fixed(Vec<String>),
    /// With the moment it was asked for, to log how late it came out, and
    /// its number among all announcements.
    Speak(String, AnnouncementPriority, std::time::Instant, u64),
    /// Played from the cache by the caller; drops what was prepared before it.
    Spoken(String),
}

/// Synthesized texts and their files, oldest first. Pinned texts (the fixed
/// ones) are never dropped and do not count against [`CACHE_ENTRIES`].
#[derive(Default)]
struct Cache {
    files: HashMap<String, PathBuf>,
    order: VecDeque<String>,
    pinned: HashSet<String>,
}

/// What the caller's side and the voice thread both use.
struct Shared {
    cache: Mutex<Cache>,
    sink: AnnouncementSink,
    /// Number of the last announcement played from the cache by the caller
    /// and its priority: one the voice thread finishes later and that is not
    /// more urgent is out of date.
    played_direct: Mutex<Option<(u64, AnnouncementPriority)>>,
}

impl Shared {
    fn cached(&self, text: &str) -> Option<PathBuf> {
        self.cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .files
            .get(text)
            .cloned()
    }

    /// Whether an announcement played directly after `number` makes it
    /// out of date.
    fn overtaken(&self, number: u64, priority: AnnouncementPriority) -> bool {
        matches!(
            *self
                .played_direct
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
            Some((direct, direct_priority)) if direct > number && direct_priority >= priority
        )
    }
}

/// The voice: takes texts to prepare and to speak, works on its own thread.
pub struct Voice {
    commands: Mutex<Sender<Command>>,
    enabled: Arc<AtomicBool>,
    /// The voice loaded; until then, or when it failed, nothing is spoken.
    loaded: Arc<AtomicBool>,
    shared: Arc<Shared>,
    announced: AtomicU64,
    fixed_texts: Vec<String>,
    /// Disconnects once the voice thread ended and put the voice away.
    thread_ended: Mutex<Receiver<()>>,
}

impl Voice {
    /// Starts the voice thread. `cpu` pins it to that core when given;
    /// `fixed_texts` are synthesized ahead whenever the voice is on.
    pub fn start(
        factory: SynthesizerFactory,
        cache_dir: PathBuf,
        cpu: Option<usize>,
        enabled: bool,
        fixed_texts: Vec<String>,
        sink: AnnouncementSink,
    ) -> Self {
        let (commands, receiver) = mpsc::channel();
        let enabled = Arc::new(AtomicBool::new(enabled));
        let loaded = Arc::new(AtomicBool::new(false));
        let thread_loaded = Arc::clone(&loaded);
        let shared = Arc::new(Shared {
            cache: Mutex::new(Cache {
                pinned: fixed_texts.iter().cloned().collect(),
                ..Cache::default()
            }),
            sink,
            played_direct: Mutex::new(None),
        });
        let thread_shared = Arc::clone(&shared);
        let thread_enabled = Arc::clone(&enabled);
        let (ended_sender, thread_ended) = mpsc::channel::<()>();
        thread::Builder::new()
            .name("carnine-voice".to_string())
            .spawn(move || {
                // Declared first, dropped last: after the synthesizer.
                let _ended = ended_sender;
                if let Some(cpu) = cpu {
                    let _ = pin_to_cpu(cpu);
                }
                let synthesizer = match factory() {
                    Ok(synthesizer) => synthesizer,
                    Err(error) => {
                        let error = format!("{error:#}");
                        if load_failure_is_a_warning(thread_enabled.load(Ordering::Acquire)) {
                            warn!(%error, "no speech output: the voice did not load");
                        } else {
                            // Speech is off (e.g. run_linux.sh): no voice is
                            // expected, so this is no fault (#339).
                            info!(%error, "voice not loaded; speech output is off");
                        }
                        // Keep taking commands so callers never block or fail.
                        while receiver.recv().is_ok() {}
                        return;
                    }
                };
                thread_loaded.store(true, Ordering::Release);
                info!("voice ready");
                Worker::new(synthesizer, cache_dir, thread_shared).run(receiver);
            })
            .expect("the voice thread starts");
        let voice = Self {
            commands: Mutex::new(commands),
            enabled,
            loaded,
            shared,
            announced: AtomicU64::new(0),
            fixed_texts,
            thread_ended: Mutex::new(thread_ended),
        };
        if voice.enabled() {
            voice.send_fixed_texts();
        }
        voice
    }

    /// Whether a voice is loaded and speech can come out.
    pub fn available(&self) -> bool {
        self.loaded.load(Ordering::Acquire)
    }

    pub fn set_enabled(&self, enabled: bool) {
        let was = self.enabled.swap(enabled, Ordering::AcqRel);
        if enabled && !was {
            self.send_fixed_texts();
        }
    }

    fn send_fixed_texts(&self) {
        if !self.fixed_texts.is_empty() {
            self.send(Command::Fixed(self.fixed_texts.clone()));
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Acquire)
    }

    /// Texts that may be spoken soon; synthesized in the background. A new
    /// list replaces one not yet worked through.
    pub fn prepare(&self, texts: Vec<String>) {
        if self.enabled() {
            self.send(Command::Prepare(texts));
        }
    }

    /// Speaks `text` now: a prepared one plays at once, others are
    /// synthesized first.
    pub fn announce(&self, text: String, priority: AnnouncementPriority) {
        if !self.enabled() || text.trim().is_empty() {
            return;
        }
        let asked = std::time::Instant::now();
        let number = self.announced.fetch_add(1, Ordering::AcqRel) + 1;
        if let Some(path) = self.shared.cached(&text) {
            *self
                .shared
                .played_direct
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some((number, priority));
            (self.shared.sink)(&path, priority);
            info!(
                text,
                late_ms = asked.elapsed().as_millis() as u64,
                "announcement spoken"
            );
            self.send(Command::Spoken(text));
        } else {
            self.send(Command::Speak(text, priority, asked, number));
        }
    }

    fn send(&self, command: Command) {
        let _ = self
            .commands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .send(command);
    }
}

impl Drop for Voice {
    /// Ends the voice thread and waits (up to `STOP_WAIT`) until it put the
    /// voice away. Unwaited, the thread tore sherpa-onnx down while the
    /// process was already running onnxruntime's static destructors at exit:
    /// SEGV on stopping, after hours of running (2026-12-16/17).
    fn drop(&mut self) {
        // Replacing the sender drops the only one: the thread sees the
        // channel closed once it finished what it is doing.
        let (closed, _) = mpsc::channel();
        drop(std::mem::replace(
            self.commands
                .get_mut()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
            closed,
        ));
        let thread_ended = self
            .thread_ended
            .get_mut()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match thread_ended.recv_timeout(STOP_WAIT) {
            Err(RecvTimeoutError::Disconnected) => {}
            Ok(()) | Err(RecvTimeoutError::Timeout) => {
                warn!(
                    wait_ms = STOP_WAIT.as_millis() as u64,
                    "the voice thread did not end in time"
                );
            }
        }
    }
}

/// Applies announcement and music levels; wired to the media player.
pub type LevelSetter = Box<dyn Fn(AnnouncementLevels) + Send + Sync>;

/// The voice with its settings: what the navigation service talks to.
pub struct VoiceControl {
    voice: Voice,
    voice_name: String,
    volume_percent: AtomicU32,
    music_under_percent: AtomicU32,
    /// Spoken lane hints after the turn announcements (#159).
    lane_hints: AtomicBool,
    set_levels: LevelSetter,
    /// Media database that keeps the settings; `None` in tests.
    database: Option<PathBuf>,
}

/// The settings as the options show them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceState {
    pub available: bool,
    pub enabled: bool,
    pub volume_percent: u32,
    /// The music's level while a sentence plays, 0-100.
    pub music_under_percent: u32,
    pub voice: String,
    /// Spoken lane hints on (#159).
    pub lane_hints: bool,
}

impl std::fmt::Debug for VoiceControl {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("VoiceControl")
            .field("state", &self.state())
            .finish_non_exhaustive()
    }
}

impl VoiceControl {
    /// `saved` is what the options saved, overriding `config`.
    pub fn new(
        voice: Voice,
        config: &VoiceConfig,
        saved: SavedVoiceSettings,
        set_levels: LevelSetter,
        database: Option<PathBuf>,
    ) -> Self {
        voice.set_enabled(saved.enabled.unwrap_or(config.enabled));
        let control = Self {
            voice,
            voice_name: config.voice.clone(),
            volume_percent: AtomicU32::new(
                saved
                    .volume_percent
                    .unwrap_or(config.volume_percent)
                    .min(100),
            ),
            music_under_percent: AtomicU32::new(
                saved
                    .music_under_percent
                    .unwrap_or(config.music_under_percent)
                    .min(100),
            ),
            lane_hints: AtomicBool::new(saved.lane_hints.unwrap_or(config.lane_hints)),
            set_levels,
            database,
        };
        control.apply_levels();
        control
    }

    pub fn state(&self) -> VoiceState {
        VoiceState {
            available: self.voice.available(),
            enabled: self.voice.enabled(),
            volume_percent: self.volume_percent.load(Ordering::Acquire),
            music_under_percent: self.music_under_percent.load(Ordering::Acquire),
            voice: self.voice_name.clone(),
            lane_hints: self.lane_hints.load(Ordering::Acquire),
        }
    }

    /// Changes what is given, saves it and answers with the new state; a
    /// level above 100 is refused, and then nothing changes.
    pub fn update(
        &self,
        enabled: Option<bool>,
        volume_percent: Option<u32>,
        music_under_percent: Option<u32>,
        lane_hints: Option<bool>,
    ) -> Result<VoiceState> {
        if let Some(volume) = volume_percent.filter(|volume| *volume > 100) {
            anyhow::bail!("volume_percent {volume} is above 100");
        }
        if let Some(music) = music_under_percent.filter(|music| *music > 100) {
            anyhow::bail!("music_under_percent {music} is above 100");
        }
        if let Some(volume) = volume_percent {
            self.volume_percent.store(volume, Ordering::Release);
        }
        if let Some(music) = music_under_percent {
            self.music_under_percent.store(music, Ordering::Release);
        }
        if volume_percent.is_some() || music_under_percent.is_some() {
            self.apply_levels();
        }
        if let Some(enabled) = enabled {
            self.voice.set_enabled(enabled);
        }
        if let Some(lane_hints) = lane_hints {
            self.lane_hints.store(lane_hints, Ordering::Release);
        }
        let state = self.state();
        info!(
            enabled = state.enabled,
            volume_percent = state.volume_percent,
            music_under_percent = state.music_under_percent,
            lane_hints = state.lane_hints,
            "voice settings changed"
        );
        if let Some(database) = &self.database {
            // Live already; a failed save only means the next start forgets it.
            if let Err(error) = crate::database::Database::open(database).and_then(|database| {
                database.save_voice_settings(
                    state.enabled,
                    state.volume_percent,
                    state.music_under_percent,
                    state.lane_hints,
                )
            }) {
                warn!(error = %format!("{error:#}"), "voice settings not saved");
            }
        }
        Ok(state)
    }

    pub fn prepare(&self, texts: Vec<String>) {
        self.voice.prepare(texts);
    }

    pub fn announce(&self, text: String, priority: AnnouncementPriority) {
        self.voice.announce(text, priority);
    }

    fn apply_levels(&self) {
        (self.set_levels)(AnnouncementLevels {
            volume: self.volume_percent.load(Ordering::Acquire) as f32 / 100.0,
            music_under: self.music_under_percent.load(Ordering::Acquire) as f32 / 100.0,
        });
    }
}

struct Worker {
    synthesizer: Box<dyn Synthesizer>,
    cache_dir: PathBuf,
    shared: Arc<Shared>,
    next_file: u64,
}

/// The prepared sentences ahead of a spoken one were for earlier steps of
/// the maneuver; they will not come.
fn drop_through(pending: &mut VecDeque<String>, spoken: &str) {
    if let Some(index) = pending.iter().position(|queued| queued == spoken) {
        pending.drain(..=index);
    }
}

impl Worker {
    fn new(synthesizer: Box<dyn Synthesizer>, cache_dir: PathBuf, shared: Arc<Shared>) -> Self {
        if let Err(error) = std::fs::create_dir_all(&cache_dir) {
            warn!(dir = %cache_dir.display(), %error, "voice cache directory missing");
        }
        Self {
            synthesizer,
            cache_dir,
            shared,
            next_file: 0,
        }
    }

    fn run(mut self, receiver: Receiver<Command>) {
        let mut pending: VecDeque<String> = VecDeque::new();
        // Fixed texts come after a route's: those are needed first. Until the
        // first route was prepared they also wait (up to FIXED_TEXTS_WAIT):
        // the voice is often ready a moment before the route after a start,
        // and a fixed sentence begun then held up the first announcement
        // past its moment (2026-10-23, 7.5 s late after a cold start).
        let mut fixed: VecDeque<String> = VecDeque::new();
        let mut route_prepared = false;
        let mut fixed_since = std::time::Instant::now();
        loop {
            let fixed_wait =
                (!route_prepared).then(|| FIXED_TEXTS_WAIT.saturating_sub(fixed_since.elapsed()));
            let fixed_due = !fixed.is_empty() && fixed_wait.is_none_or(|wait| wait.is_zero());
            // Waits only when there is nothing to prepare.
            let command = if !pending.is_empty() || fixed_due {
                match receiver.try_recv() {
                    Ok(command) => Some(command),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => return,
                }
            } else if let Some(wait) = fixed_wait.filter(|_| !fixed.is_empty()) {
                match receiver.recv_timeout(wait) {
                    Ok(command) => Some(command),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            } else {
                match receiver.recv() {
                    Ok(command) => Some(command),
                    Err(_) => return,
                }
            };
            match command {
                Some(Command::Prepare(texts)) => {
                    pending = texts.into();
                    route_prepared = true;
                }
                Some(Command::Fixed(texts)) => {
                    fixed = texts.into();
                    fixed_since = std::time::Instant::now();
                }
                Some(Command::Spoken(text)) => drop_through(&mut pending, &text),
                Some(Command::Speak(text, priority, asked, number)) => {
                    // Announcements that queued up while one was synthesized
                    // are out of date; only the newest is spoken.
                    let mut newest = (text, priority, asked, number);
                    loop {
                        match receiver.try_recv() {
                            Ok(Command::Prepare(texts)) => {
                                pending = texts.into();
                                route_prepared = true;
                            }
                            Ok(Command::Fixed(texts)) => {
                                fixed = texts.into();
                                fixed_since = std::time::Instant::now();
                            }
                            Ok(Command::Spoken(text)) => drop_through(&mut pending, &text),
                            Ok(Command::Speak(text, priority, asked, number)) => {
                                if priority >= newest.1 {
                                    newest = (text, priority, asked, number);
                                }
                            }
                            Err(_) => break,
                        }
                    }
                    let (text, priority, asked, number) = newest;
                    drop_through(&mut pending, &text);
                    if self.shared.overtaken(number, priority) {
                        continue;
                    }
                    let path = self.speech_file(&text);
                    // A newer one may have played while this was synthesized.
                    if let Some(path) = path.filter(|_| !self.shared.overtaken(number, priority)) {
                        (self.shared.sink)(&path, priority);
                        info!(
                            text,
                            late_ms = asked.elapsed().as_millis() as u64,
                            "announcement spoken"
                        );
                    }
                }
                // One text at a time, so a Speak waits for at most one.
                None => {
                    let next = pending
                        .pop_front()
                        .or_else(|| fixed_due.then(|| fixed.pop_front()).flatten());
                    if let Some(text) = next {
                        self.speech_file(&text);
                    }
                }
            }
        }
    }

    /// The WAV file for `text`, synthesized now unless cached.
    fn speech_file(&mut self, text: &str) -> Option<PathBuf> {
        if let Some(path) = self.shared.cached(text) {
            return Some(path);
        }
        let started = std::time::Instant::now();
        let speech = match self.synthesizer.synthesize(text) {
            Ok(speech) => normalized(speech),
            Err(error) => {
                warn!(text, error = %format!("{error:#}"), "speech synthesis failed");
                return None;
            }
        };
        let path = self
            .cache_dir
            .join(format!("speech-{}.wav", self.next_file));
        self.next_file += 1;
        if let Err(error) = write_wav(&path, &speech) {
            warn!(path = %path.display(), %error, "writing speech failed");
            return None;
        }
        info!(
            text,
            synthesis_ms = started.elapsed().as_millis() as u64,
            audio_ms = (speech.samples.len() as u64 * 1000) / u64::from(speech.sample_rate.max(1)),
            "speech ready"
        );
        let mut cache = self
            .shared
            .cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cache.files.insert(text.to_string(), path.clone());
        if !cache.pinned.contains(text) {
            cache.order.push_back(text.to_string());
        }
        while cache.order.len() > CACHE_ENTRIES {
            if let Some(oldest) = cache.order.pop_front() {
                if let Some(old_path) = cache.files.remove(&oldest) {
                    let _ = std::fs::remove_file(old_path);
                }
            }
        }
        Some(path)
    }
}

/// Peak the speech is raised to: the Piper voices peak at about a third of
/// full scale, too quiet over the music in the car (Michael, 2026-10-06).
const SPEECH_PEAK: f32 = 0.9;
/// At most this much louder, so near-silence is not blown up into noise.
const MAX_SPEECH_GAIN: f32 = 4.0;

/// Raises the speech so its loudest sample sits at [`SPEECH_PEAK`].
fn normalized(mut speech: Speech) -> Speech {
    let peak = speech
        .samples
        .iter()
        .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    if peak > 0.0 {
        let gain = (SPEECH_PEAK / peak).min(MAX_SPEECH_GAIN);
        for sample in &mut speech.samples {
            *sample *= gain;
        }
    }
    speech
}

/// A voice that did not load is a fault only while speech is on; with speech
/// off nothing will be spoken, so it is logged as information (#339).
fn load_failure_is_a_warning(speech_enabled: bool) -> bool {
    speech_enabled
}

/// What [`pin_to_cpu`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pinning {
    Pinned,
    /// The core is not one this process may run on (e.g. `[voice] cpu = 3`
    /// on a machine with fewer cores); the thread runs unpinned.
    NoSuchCore {
        available: usize,
    },
    Failed,
}

/// Pins the calling thread to one core; logs and goes on when it cannot. A
/// core the machine does not have is expected on a PC with fewer cores than
/// the Pi 4 and logged as information, not as a warning (#339).
fn pin_to_cpu(cpu: usize) -> Pinning {
    // SAFETY: cpu_set_t is plain data; sched_getaffinity(0, ..) only reads
    // the calling thread's mask into it.
    let mut allowed: libc::cpu_set_t = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::cpu_set_t>();
    // SAFETY: `allowed` is a valid cpu_set_t of `size` bytes.
    let read = unsafe { libc::sched_getaffinity(0, size, &mut allowed) };
    // CPU_ISSET panics past the set's size, so check the index first.
    let in_set = cpu < 8 * size
        // SAFETY: the index is inside the set (checked above).
        && (read != 0 || unsafe { libc::CPU_ISSET(cpu, &allowed) });
    if !in_set {
        // SAFETY: as above; CPU_COUNT only reads the set.
        let available = if read == 0 {
            (unsafe { libc::CPU_COUNT(&allowed) }) as usize
        } else {
            0
        };
        info!(
            cpu,
            available, "voice thread not pinned: no such core here, it runs on any core"
        );
        return Pinning::NoSuchCore { available };
    }
    // SAFETY: cpu_set_t is plain data; sched_setaffinity(0, ..) changes only
    // the calling thread.
    let result = unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(cpu, &mut set);
        libc::sched_setaffinity(0, size, &set)
    };
    if result != 0 {
        warn!(cpu, error = %std::io::Error::last_os_error(), "voice thread not pinned");
        return Pinning::Failed;
    }
    Pinning::Pinned
}

/// Writes mono speech as 16-bit PCM WAV.
pub fn write_wav(path: &Path, speech: &Speech) -> Result<()> {
    let data_len = u32::try_from(speech.samples.len() * 2).context("speech too long for WAV")?;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&speech.sample_rate.to_le_bytes());
    bytes.extend_from_slice(&(speech.sample_rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for sample in &speech.samples {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    // Written aside and renamed, so the player never reads half a file.
    let partial = path.with_extension("wav.part");
    std::fs::write(&partial, &bytes)
        .with_context(|| format!("failed to write {}", partial.display()))?;
    std::fs::rename(&partial, path)
        .with_context(|| format!("failed to move speech to {}", path.display()))?;
    Ok(())
}

/// sherpa-onnx's offline TTS through its C API, loaded with dlopen.
pub mod sherpa {
    use std::ffi::{c_char, c_void, CString};
    use std::path::Path;

    use anyhow::{bail, Context, Result};

    use super::{Speech, Synthesizer};

    /// The C API library; it finds libonnxruntime.so next to itself.
    pub const LIBRARY: &str = "libsherpa-onnx-c-api.so";

    // The structs below mirror sherpa-onnx v1.13.8's c-api.h field for field;
    // the library reads the whole config, so the layout must match exactly.
    #[repr(C)]
    struct Vits {
        model: *const c_char,
        lexicon: *const c_char,
        tokens: *const c_char,
        data_dir: *const c_char,
        noise_scale: f32,
        noise_scale_w: f32,
        length_scale: f32,
        dict_dir: *const c_char,
    }
    #[repr(C)]
    struct Matcha {
        acoustic_model: *const c_char,
        vocoder: *const c_char,
        lexicon: *const c_char,
        tokens: *const c_char,
        data_dir: *const c_char,
        noise_scale: f32,
        length_scale: f32,
        dict_dir: *const c_char,
    }
    #[repr(C)]
    struct Kokoro {
        model: *const c_char,
        voices: *const c_char,
        tokens: *const c_char,
        data_dir: *const c_char,
        length_scale: f32,
        dict_dir: *const c_char,
        lexicon: *const c_char,
        lang: *const c_char,
    }
    #[repr(C)]
    struct Kitten {
        model: *const c_char,
        voices: *const c_char,
        tokens: *const c_char,
        data_dir: *const c_char,
        length_scale: f32,
    }
    #[repr(C)]
    struct Zipvoice {
        tokens: *const c_char,
        encoder: *const c_char,
        decoder: *const c_char,
        vocoder: *const c_char,
        data_dir: *const c_char,
        lexicon: *const c_char,
        feat_scale: f32,
        t_shift: f32,
        target_rms: f32,
        guidance_scale: f32,
    }
    #[repr(C)]
    struct Pocket {
        lm_flow: *const c_char,
        lm_main: *const c_char,
        encoder: *const c_char,
        decoder: *const c_char,
        text_conditioner: *const c_char,
        vocab_json: *const c_char,
        token_scores_json: *const c_char,
        voice_embedding_cache_capacity: i32,
    }
    #[repr(C)]
    struct Supertonic {
        duration_predictor: *const c_char,
        text_encoder: *const c_char,
        vector_estimator: *const c_char,
        vocoder: *const c_char,
        tts_json: *const c_char,
        unicode_indexer: *const c_char,
        voice_style: *const c_char,
    }
    #[repr(C)]
    struct ModelConfig {
        vits: Vits,
        num_threads: i32,
        debug: i32,
        provider: *const c_char,
        matcha: Matcha,
        kokoro: Kokoro,
        kitten: Kitten,
        zipvoice: Zipvoice,
        pocket: Pocket,
        supertonic: Supertonic,
    }
    #[repr(C)]
    struct TtsConfig {
        model: ModelConfig,
        rule_fsts: *const c_char,
        max_num_sentences: i32,
        rule_fars: *const c_char,
        silence_scale: f32,
    }
    #[repr(C)]
    struct GeneratedAudio {
        samples: *const f32,
        n: i32,
        sample_rate: i32,
    }

    type Create = unsafe extern "C" fn(*const TtsConfig) -> *const c_void;
    type Destroy = unsafe extern "C" fn(*const c_void);
    type Generate =
        unsafe extern "C" fn(*const c_void, *const c_char, i32, f32) -> *const GeneratedAudio;
    type DestroyAudio = unsafe extern "C" fn(*const GeneratedAudio);

    pub struct SherpaSynthesizer {
        tts: *const c_void,
        generate: Generate,
        destroy: Destroy,
        destroy_audio: DestroyAudio,
        // Keeps the code behind the function pointers loaded.
        _library: libloading::Library,
    }

    // SAFETY: the TTS object is used from one thread at a time (the voice
    // thread owns the synthesizer).
    unsafe impl Send for SherpaSynthesizer {}

    impl SherpaSynthesizer {
        /// Loads the library from `library_dir` and the voice in `voice_dir`
        /// (one `*.onnx`, `tokens.txt`, `espeak-ng-data/`).
        pub fn load(library_dir: &Path, voice_dir: &Path, threads: i32) -> Result<Self> {
            let model = std::fs::read_dir(voice_dir)
                .with_context(|| format!("voice {} not found", voice_dir.display()))?
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .find(|path| {
                    path.extension()
                        .is_some_and(|extension| extension == "onnx")
                })
                .with_context(|| format!("no .onnx model in {}", voice_dir.display()))?;
            let tokens = voice_dir.join("tokens.txt");
            let data_dir = voice_dir.join("espeak-ng-data");
            if !tokens.is_file() || !data_dir.is_dir() {
                bail!("{} lacks tokens.txt or espeak-ng-data", voice_dir.display());
            }
            let library_path = library_dir.join(LIBRARY);
            // RTLD_NODELETE: the library (and onnxruntime with it) stays
            // loaded until the process ends. Unloaded while the process
            // exits, its static destructors ran on code already unmapped.
            // SAFETY: loading runs the library's initialisers; it is the
            // sherpa-onnx release we package.
            let library: libloading::Library = unsafe {
                libloading::os::unix::Library::open(
                    Some(&library_path),
                    libc::RTLD_NOW | libc::RTLD_LOCAL | libc::RTLD_NODELETE,
                )
            }
            .with_context(|| format!("cannot load {}", library_path.display()))?
            .into();
            // SAFETY: the symbols have these signatures in v1.13.8.
            let (create, destroy, generate, destroy_audio) = unsafe {
                (
                    *library.get::<Create>(b"SherpaOnnxCreateOfflineTts\0")?,
                    *library.get::<Destroy>(b"SherpaOnnxDestroyOfflineTts\0")?,
                    *library.get::<Generate>(b"SherpaOnnxOfflineTtsGenerate\0")?,
                    *library.get::<DestroyAudio>(b"SherpaOnnxDestroyOfflineTtsGeneratedAudio\0")?,
                )
            };
            let c = |path: &Path| {
                CString::new(path.to_string_lossy().as_bytes()).context("path with NUL")
            };
            let (model, tokens, data_dir) = (c(&model)?, c(&tokens)?, c(&data_dir)?);
            let provider = CString::new("cpu").expect("no NUL");
            // SAFETY: all-zero is a valid "unset" for every field (null
            // pointers, zero numbers); the needed ones are set below.
            let mut config: TtsConfig = unsafe { std::mem::zeroed() };
            config.model.vits.model = model.as_ptr();
            config.model.vits.tokens = tokens.as_ptr();
            config.model.vits.data_dir = data_dir.as_ptr();
            config.model.vits.noise_scale = 0.667;
            config.model.vits.noise_scale_w = 0.8;
            config.model.vits.length_scale = 1.0;
            config.model.num_threads = threads.max(1);
            config.model.provider = provider.as_ptr();
            config.max_num_sentences = 1;
            config.silence_scale = 0.2;
            // SAFETY: config and its strings live until the call returns;
            // sherpa-onnx copies what it keeps.
            let tts = unsafe { create(&config) };
            if tts.is_null() {
                bail!(
                    "sherpa-onnx did not accept the voice in {}",
                    voice_dir.display()
                );
            }
            Ok(Self {
                tts,
                generate,
                destroy,
                destroy_audio,
                _library: library,
            })
        }
    }

    impl Synthesizer for SherpaSynthesizer {
        fn synthesize(&mut self, text: &str) -> Result<Speech> {
            let text = CString::new(text).context("text with NUL")?;
            // SAFETY: tts is valid until drop; speaker 0, normal speed.
            let audio = unsafe { (self.generate)(self.tts, text.as_ptr(), 0, 1.0) };
            if audio.is_null() {
                bail!("sherpa-onnx produced no audio");
            }
            // SAFETY: audio points to n samples until it is destroyed below.
            let speech = unsafe {
                let generated = &*audio;
                let samples = if generated.samples.is_null() || generated.n <= 0 {
                    Vec::new()
                } else {
                    std::slice::from_raw_parts(generated.samples, generated.n as usize).to_vec()
                };
                let sample_rate = generated.sample_rate.max(1) as u32;
                (self.destroy_audio)(audio);
                Speech {
                    samples,
                    sample_rate,
                }
            };
            if speech.samples.is_empty() {
                bail!("sherpa-onnx produced empty audio");
            }
            Ok(speech)
        }
    }

    impl Drop for SherpaSynthesizer {
        fn drop(&mut self) {
            // SAFETY: created in load, destroyed once.
            unsafe { (self.destroy)(self.tts) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_core_the_machine_does_not_have_is_skipped_not_a_fault() {
        // Far beyond any machine and beyond the size of cpu_set_t: neither
        // a panic nor a warning, the thread just runs unpinned (#339).
        let pinning = std::thread::spawn(|| (pin_to_cpu(100_000), pin_to_cpu(1023)))
            .join()
            .expect("pinning never panics");
        assert!(
            matches!(pinning.0, Pinning::NoSuchCore { .. }),
            "{:?}",
            pinning.0
        );
        assert!(
            matches!(pinning.1, Pinning::NoSuchCore { available } if available >= 1),
            "{:?}",
            pinning.1
        );
    }

    #[test]
    fn a_core_the_thread_may_run_on_is_pinned() {
        // Core 0 is not always allowed (cgroups, taskset), so take the
        // first core of the current mask.
        let pinning = std::thread::spawn(|| {
            // SAFETY: reads the calling thread's mask into a zeroed set.
            let first = unsafe {
                let mut set: libc::cpu_set_t = std::mem::zeroed();
                assert_eq!(
                    libc::sched_getaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &mut set),
                    0
                );
                (0..1024)
                    .find(|&cpu| libc::CPU_ISSET(cpu, &set))
                    .expect("one allowed core")
            };
            pin_to_cpu(first)
        })
        .join()
        .unwrap();
        assert_eq!(pinning, Pinning::Pinned);
    }

    #[test]
    fn a_voice_that_did_not_load_warns_only_while_speech_is_on() {
        assert!(load_failure_is_a_warning(true));
        assert!(!load_failure_is_a_warning(false));
    }
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    /// Counts what it synthesizes; "fail" fails, "slow" takes 300 ms.
    struct Fake {
        calls: Arc<Mutex<Vec<String>>>,
    }

    impl Synthesizer for Fake {
        fn synthesize(&mut self, text: &str) -> Result<Speech> {
            self.calls.lock().unwrap().push(text.to_string());
            if text.starts_with("slow") {
                thread::sleep(Duration::from_millis(300));
            }
            if text == "fail" {
                anyhow::bail!("broken voice");
            }
            Ok(Speech {
                samples: vec![0.0, 0.5, -0.5, 1.5],
                sample_rate: 22_050,
            })
        }
    }

    struct Rig {
        voice: Voice,
        calls: Arc<Mutex<Vec<String>>>,
        played: Receiver<(PathBuf, AnnouncementPriority)>,
        dir: PathBuf,
    }

    impl Rig {
        fn new(name: &str) -> Self {
            Self::with_fixed(name, Vec::new())
        }

        fn with_fixed(name: &str, fixed_texts: Vec<String>) -> Self {
            let calls = Arc::new(Mutex::new(Vec::new()));
            let factory_calls = Arc::clone(&calls);
            let (played_sender, played) = mpsc::channel();
            let played_sender = Mutex::new(played_sender);
            let dir =
                std::env::temp_dir().join(format!("carnine-voice-{name}-{}", std::process::id()));
            let voice = Voice::start(
                Box::new(move || {
                    Ok(Box::new(Fake {
                        calls: factory_calls,
                    }) as Box<dyn Synthesizer>)
                }),
                dir.clone(),
                None,
                true,
                fixed_texts,
                Box::new(move |path, priority| {
                    let _ = played_sender
                        .lock()
                        .unwrap()
                        .send((path.to_path_buf(), priority));
                }),
            );
            Self {
                voice,
                calls,
                played,
                dir,
            }
        }

        fn next_played(&self) -> Result<(PathBuf, AnnouncementPriority), RecvTimeoutError> {
            self.played.recv_timeout(Duration::from_secs(5))
        }

        /// Waits until the voice thread synthesized `count` texts.
        fn wait_for_calls(&self, count: usize) -> Vec<String> {
            for _ in 0..500 {
                let calls = self.calls.lock().unwrap().clone();
                if calls.len() >= count {
                    return calls;
                }
                thread::sleep(Duration::from_millis(10));
            }
            panic!("only {:?}", self.calls.lock().unwrap());
        }
    }

    impl Drop for Rig {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn a_prepared_text_is_spoken_from_the_cache() {
        let rig = Rig::new("prepared");
        rig.voice.prepare(vec![
            "In 300 Metern rechts abbiegen.".into(),
            "Jetzt rechts abbiegen.".into(),
        ]);
        assert_eq!(rig.wait_for_calls(2).len(), 2);

        rig.voice.announce(
            "Jetzt rechts abbiegen.".into(),
            AnnouncementPriority::Maneuver,
        );
        let (path, priority) = rig.next_played().expect("played");
        assert_eq!(priority, AnnouncementPriority::Maneuver);
        assert!(path.starts_with(&rig.dir) && path.is_file());
        assert_eq!(rig.calls.lock().unwrap().len(), 2, "not synthesized again");
    }

    #[test]
    fn a_text_never_prepared_is_synthesized_when_announced() {
        let rig = Rig::new("unprepared");
        rig.voice.announce(
            "Die Route wird neu berechnet.".into(),
            AnnouncementPriority::Info,
        );
        let (_, priority) = rig.next_played().expect("played");
        assert_eq!(priority, AnnouncementPriority::Info);
        assert_eq!(rig.wait_for_calls(1), ["Die Route wird neu berechnet."]);
    }

    #[test]
    fn announcements_that_queue_up_are_dropped_for_the_newest() {
        let rig = Rig::new("queued");
        rig.voice
            .announce("slow first".into(), AnnouncementPriority::Maneuver);
        // Sent while the first one is synthesized.
        thread::sleep(Duration::from_millis(100));
        rig.voice
            .announce("old turn".into(), AnnouncementPriority::Maneuver);
        rig.voice
            .announce("newest turn".into(), AnnouncementPriority::Maneuver);
        rig.voice
            .announce("an information".into(), AnnouncementPriority::Info);

        rig.next_played().expect("the first plays");
        rig.next_played().expect("then one more");
        assert!(
            rig.played.recv_timeout(Duration::from_millis(300)).is_err(),
            "no backlog"
        );
        assert_eq!(
            rig.wait_for_calls(2),
            ["slow first", "newest turn"],
            "the newest turn instruction wins over older ones and the information"
        );
    }

    #[test]
    fn a_spoken_sentence_drops_the_prepared_ones_before_it() {
        let rig = Rig::new("drops");
        // The first one keeps the voice busy while the rest arrives.
        rig.voice.prepare(vec![
            "slow 1 km".into(),
            "400 m".into(),
            "300 m".into(),
            "now".into(),
        ]);
        thread::sleep(Duration::from_millis(100));
        rig.voice
            .announce("300 m".into(), AnnouncementPriority::Maneuver);
        rig.next_played().expect("played");
        assert_eq!(
            rig.wait_for_calls(3),
            ["slow 1 km", "300 m", "now"],
            "400 m skipped"
        );
        thread::sleep(Duration::from_millis(200));
        assert_eq!(rig.calls.lock().unwrap().len(), 3, "nothing else");
    }

    #[test]
    fn a_prepared_announcement_does_not_wait_for_a_sentence_being_synthesized() {
        let rig = Rig::new("direct");
        rig.voice.prepare(vec!["Jetzt links abbiegen.".into()]);
        rig.wait_for_calls(1);
        rig.voice.prepare(vec!["slow next maneuver".into()]);
        rig.wait_for_calls(2);

        // The voice thread is busy for another ~300 ms.
        rig.voice.announce(
            "Jetzt links abbiegen.".into(),
            AnnouncementPriority::Maneuver,
        );
        let (path, _) = rig
            .played
            .recv_timeout(Duration::from_millis(150))
            .expect("played at once");
        assert!(path.is_file());
        thread::sleep(Duration::from_millis(400));
        assert_eq!(
            rig.calls.lock().unwrap().as_slice(),
            ["Jetzt links abbiegen.", "slow next maneuver"],
            "the next maneuver is still prepared"
        );
    }

    #[test]
    fn an_announcement_finished_after_a_newer_one_played_is_dropped() {
        let rig = Rig::new("overtaken");
        rig.voice.prepare(vec!["Jetzt rechts abbiegen.".into()]);
        rig.wait_for_calls(1);
        rig.voice
            .announce("slow old turn".into(), AnnouncementPriority::Maneuver);
        rig.wait_for_calls(2);
        rig.voice.announce(
            "Jetzt rechts abbiegen.".into(),
            AnnouncementPriority::Maneuver,
        );

        let (path, _) = rig.next_played().expect("the newer one plays");
        assert!(path.is_file());
        assert!(
            rig.played.recv_timeout(Duration::from_millis(600)).is_err(),
            "the older one, finished later, stays silent"
        );
    }

    #[test]
    fn a_failing_text_plays_nothing_and_the_voice_goes_on() {
        let rig = Rig::new("failing");
        rig.voice
            .announce("fail".into(), AnnouncementPriority::Maneuver);
        rig.voice.announce(
            "Jetzt links abbiegen.".into(),
            AnnouncementPriority::Maneuver,
        );
        let (path, _) = rig.next_played().expect("the second one plays");
        assert!(path.is_file());
        assert!(
            rig.played.recv_timeout(Duration::from_millis(300)).is_err(),
            "nothing for the failed one"
        );
    }

    #[test]
    fn switched_off_it_neither_prepares_nor_speaks() {
        let rig = Rig::new("off");
        rig.voice.set_enabled(false);
        rig.voice.prepare(vec!["a".into()]);
        rig.voice
            .announce("b".into(), AnnouncementPriority::Maneuver);
        assert!(rig.played.recv_timeout(Duration::from_millis(300)).is_err());
        assert!(rig.calls.lock().unwrap().is_empty());
    }

    #[test]
    fn a_fixed_text_is_synthesized_ahead_and_plays_at_once() {
        let rig = Rig::with_fixed("fixed", vec!["Die Route wird neu berechnet.".into()]);
        // Nobody prepared or announced anything yet.
        assert_eq!(rig.wait_for_calls(1), ["Die Route wird neu berechnet."]);

        rig.voice.announce(
            "Die Route wird neu berechnet.".into(),
            AnnouncementPriority::Info,
        );
        let (path, priority) = rig.next_played().expect("played");
        assert_eq!(priority, AnnouncementPriority::Info);
        assert!(path.is_file());
        assert_eq!(rig.calls.lock().unwrap().len(), 1, "not synthesized again");
    }

    #[test]
    fn a_fixed_text_is_never_pushed_out_of_the_cache() {
        let rig = Rig::with_fixed("pinned", vec!["fest".into()]);
        rig.wait_for_calls(1);
        let others: Vec<String> = (0..CACHE_ENTRIES + 5)
            .map(|n| format!("Satz {n}"))
            .collect();
        rig.voice.prepare(others);
        rig.wait_for_calls(CACHE_ENTRIES + 6);

        rig.voice
            .announce("fest".into(), AnnouncementPriority::Info);
        rig.next_played().expect("played");
        assert_eq!(
            rig.calls.lock().unwrap().len(),
            CACHE_ENTRIES + 6,
            "the fixed text was still cached"
        );
        assert!(
            rig.voice.shared.cached("Satz 0").is_none(),
            "the oldest other text was pushed out"
        );
    }

    #[test]
    fn a_route_is_prepared_before_the_fixed_texts() {
        let rig = Rig::with_fixed("order", Vec::new());
        // Keep the thread busy so both lists are waiting at once.
        rig.voice.prepare(vec!["slow first".into()]);
        rig.wait_for_calls(1);
        rig.voice.send(Command::Fixed(vec!["fest".into()]));
        rig.voice.prepare(vec!["Route 1".into(), "Route 2".into()]);
        assert_eq!(
            rig.wait_for_calls(4),
            ["slow first", "Route 1", "Route 2", "fest"]
        );
    }

    #[test]
    fn a_route_coming_just_after_the_voice_is_prepared_before_the_fixed_texts() {
        // After a cold start the voice was ready 0.5 s before the route; the
        // fixed sentence went first and the first announcement came too late.
        let rig = Rig::with_fixed("cold-start", vec!["fest".into()]);
        // Long enough for the idle thread to pick up the fixed text at once,
        // well inside FIXED_TEXTS_WAIT.
        thread::sleep(Duration::from_millis(100));
        rig.voice.prepare(vec!["Route 1".into(), "Route 2".into()]);
        assert_eq!(rig.wait_for_calls(3), ["Route 1", "Route 2", "fest"]);
    }

    #[test]
    fn fixed_texts_wait_until_the_voice_is_switched_on() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let factory_calls = Arc::clone(&calls);
        let dir = std::env::temp_dir().join(format!("carnine-voice-off-{}", std::process::id()));
        let voice = Voice::start(
            Box::new(move || {
                Ok(Box::new(Fake {
                    calls: factory_calls,
                }) as Box<dyn Synthesizer>)
            }),
            dir.clone(),
            None,
            false,
            vec!["fest".into()],
            Box::new(|_, _| {}),
        );
        thread::sleep(Duration::from_millis(200));
        assert!(calls.lock().unwrap().is_empty(), "nothing while off");

        voice.set_enabled(true);
        for _ in 0..500 {
            if !calls.lock().unwrap().is_empty() {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(*calls.lock().unwrap(), ["fest"]);
        // Switching on again does not synthesize it twice.
        voice.set_enabled(false);
        voice.set_enabled(true);
        thread::sleep(Duration::from_millis(200));
        assert_eq!(*calls.lock().unwrap(), ["fest"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn without_a_voice_announcements_are_taken_and_dropped() {
        let (sender, played) = mpsc::channel::<PathBuf>();
        let sender = Mutex::new(sender);
        let voice = Voice::start(
            Box::new(|| anyhow::bail!("no libsherpa-onnx-c-api.so")),
            std::env::temp_dir().join("carnine-voice-none"),
            None,
            true,
            vec!["fixed".into()],
            Box::new(move |path, _| {
                let _ = sender.lock().unwrap().send(path.to_path_buf());
            }),
        );
        voice.prepare(vec!["a".into()]);
        voice.announce("b".into(), AnnouncementPriority::Maneuver);
        assert!(played.recv_timeout(Duration::from_millis(300)).is_err());
    }

    /// Takes 300 ms to be put away, like sherpa-onnx after hours of running.
    struct SlowToDrop {
        dropped: Arc<AtomicBool>,
    }

    impl Synthesizer for SlowToDrop {
        fn synthesize(&mut self, _text: &str) -> Result<Speech> {
            anyhow::bail!("not needed")
        }
    }

    impl Drop for SlowToDrop {
        fn drop(&mut self) {
            thread::sleep(Duration::from_millis(300));
            self.dropped.store(true, Ordering::SeqCst);
        }
    }

    #[test]
    fn dropping_the_voice_waits_until_its_thread_put_the_voice_away() {
        let dropped = Arc::new(AtomicBool::new(false));
        let thread_dropped = Arc::clone(&dropped);
        let (loaded_sender, loaded) = mpsc::channel();
        let voice = Voice::start(
            Box::new(move || {
                let _ = loaded_sender.send(());
                Ok(Box::new(SlowToDrop {
                    dropped: thread_dropped,
                }) as Box<dyn Synthesizer>)
            }),
            std::env::temp_dir().join("carnine-voice-drop"),
            None,
            false,
            Vec::new(),
            Box::new(|_, _| {}),
        );
        loaded.recv_timeout(Duration::from_secs(5)).unwrap();
        let started = std::time::Instant::now();
        drop(voice);
        assert!(
            dropped.load(Ordering::SeqCst),
            "the voice thread was still putting the voice away"
        );
        assert!(started.elapsed() < STOP_WAIT);
    }

    #[test]
    fn dropping_a_voice_that_did_not_load_returns_at_once() {
        let voice = Voice::start(
            Box::new(|| anyhow::bail!("no voice")),
            std::env::temp_dir().join("carnine-voice-none-drop"),
            None,
            false,
            Vec::new(),
            Box::new(|_, _| {}),
        );
        let started = std::time::Instant::now();
        drop(voice);
        assert!(started.elapsed() < Duration::from_secs(1));
    }

    fn voice_control(
        config: &VoiceConfig,
        saved: SavedVoiceSettings,
    ) -> (VoiceControl, Arc<Mutex<Vec<AnnouncementLevels>>>) {
        let levels = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&levels);
        let voice = Voice::start(
            Box::new(|| anyhow::bail!("no voice in tests")),
            std::env::temp_dir().join("carnine-voice-control"),
            None,
            false,
            Vec::new(),
            Box::new(|_, _| {}),
        );
        let control = VoiceControl::new(
            voice,
            config,
            saved,
            Box::new(move |level| seen.lock().unwrap().push(level)),
            None,
        );
        (control, levels)
    }

    #[test]
    fn the_saved_settings_win_over_the_configuration() {
        let config = VoiceConfig {
            volume_percent: 90,
            music_under_percent: 20,
            ..VoiceConfig::default()
        };
        let (control, levels) = voice_control(&config, SavedVoiceSettings::default());
        assert!(control.state().enabled, "on by default");
        assert_eq!(control.state().volume_percent, 90);
        assert_eq!(control.state().voice, "thorsten-medium");
        assert!(!control.state().available, "no voice loaded");
        assert_eq!(
            levels.lock().unwrap().last(),
            Some(&AnnouncementLevels {
                volume: 0.9,
                music_under: 0.2
            })
        );

        let saved = SavedVoiceSettings {
            enabled: Some(false),
            volume_percent: Some(40),
            music_under_percent: Some(0),
            lane_hints: Some(false),
        };
        let (control, levels) = voice_control(&config, saved);
        assert!(!control.state().enabled);
        assert_eq!(control.state().volume_percent, 40);
        assert_eq!(control.state().music_under_percent, 0);
        assert!(!control.state().lane_hints, "saved off wins over [voice]");
        assert_eq!(
            levels.lock().unwrap().last(),
            Some(&AnnouncementLevels {
                volume: 0.4,
                music_under: 0.0
            })
        );
    }

    #[test]
    fn settings_change_live_and_a_loudness_above_100_is_refused() {
        let (control, levels) =
            voice_control(&VoiceConfig::default(), SavedVoiceSettings::default());
        assert_eq!(control.state().music_under_percent, 30, "as [voice] says");
        assert!(control.state().lane_hints, "on as [voice] says");
        let state = control.update(Some(false), Some(55), None, None).unwrap();
        assert!(!state.enabled);
        assert_eq!(state.volume_percent, 55);
        assert_eq!(levels.lock().unwrap().last().unwrap().volume, 0.55);

        assert!(control.update(None, Some(101), None, None).is_err());
        assert_eq!(control.state().volume_percent, 55, "unchanged");
        let state = control.update(Some(true), None, None, None).unwrap();
        assert!(state.enabled);
        assert!(state.lane_hints, "only what is given changes");
        let state = control.update(None, None, None, Some(false)).unwrap();
        assert!(!state.lane_hints, "lane hints switched off");
        assert_eq!(state.volume_percent, 55, "only what is given changes");
        assert_eq!(state.music_under_percent, 30, "only what is given changes");
    }

    #[test]
    fn the_music_level_changes_live_and_above_100_nothing_changes() {
        let (control, levels) =
            voice_control(&VoiceConfig::default(), SavedVoiceSettings::default());
        let state = control.update(None, None, Some(10), None).unwrap();
        assert_eq!(state.music_under_percent, 10);
        assert_eq!(
            levels.lock().unwrap().last(),
            Some(&AnnouncementLevels {
                volume: 1.0,
                music_under: 0.1
            })
        );
        let seen = levels.lock().unwrap().len();

        // One value out of range refuses the whole request.
        assert!(control
            .update(Some(false), Some(40), Some(101), None)
            .is_err());
        let state = control.state();
        assert!(state.enabled && state.volume_percent == 100 && state.music_under_percent == 10);
        assert_eq!(levels.lock().unwrap().len(), seen, "no levels applied");
    }

    #[test]
    fn the_options_survive_a_restart_through_the_database() {
        let path = std::env::temp_dir().join(format!(
            "carnine-voice-saved-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        crate::database::Database::open(&path).expect("database should open");
        let start = |saved| {
            VoiceControl::new(
                Voice::start(
                    Box::new(|| anyhow::bail!("no voice in tests")),
                    std::env::temp_dir().join("carnine-voice-saved"),
                    None,
                    false,
                    Vec::new(),
                    Box::new(|_, _| {}),
                ),
                &VoiceConfig::default(),
                saved,
                Box::new(|_| {}),
                Some(path.clone()),
            )
        };
        start(SavedVoiceSettings::default())
            .update(Some(false), Some(70), Some(0), Some(false))
            .unwrap();

        // The next start reads what the options saved, as main does.
        let saved = crate::database::Database::open(&path)
            .unwrap()
            .load_voice_settings()
            .unwrap();
        let state = start(saved).state();
        assert!(!state.enabled);
        assert_eq!(state.volume_percent, 70);
        assert_eq!(state.music_under_percent, 0);
        assert!(
            !state.lane_hints,
            "the lane hints switch survives a restart"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn quiet_speech_is_raised_to_the_peak_but_never_more_than_four_times() {
        let speech = |samples: Vec<f32>| Speech {
            samples,
            sample_rate: 22_050,
        };
        let raised = normalized(speech(vec![0.3, -0.15, 0.0]));
        assert!((raised.samples[0] - 0.9).abs() < 1e-6);
        assert!((raised.samples[1] + 0.45).abs() < 1e-6);

        let whisper = normalized(speech(vec![0.01, -0.02]));
        assert!((whisper.samples[1] + 0.08).abs() < 1e-6, "capped at 4x");

        let loud = normalized(speech(vec![1.2]));
        assert!((loud.samples[0] - 0.9).abs() < 1e-6, "too loud comes down");
        assert_eq!(normalized(speech(vec![0.0, 0.0])).samples, [0.0, 0.0]);
    }

    #[test]
    fn the_wav_is_16_bit_mono_with_clamped_samples() {
        let path =
            std::env::temp_dir().join(format!("carnine-voice-wav-{}.wav", std::process::id()));
        write_wav(
            &path,
            &Speech {
                samples: vec![0.0, 1.0, -2.0],
                sample_rate: 22_050,
            },
        )
        .unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..16], b"WAVEfmt ");
        assert_eq!(u16::from_le_bytes([bytes[22], bytes[23]]), 1, "mono");
        assert_eq!(
            u32::from_le_bytes(bytes[24..28].try_into().unwrap()),
            22_050
        );
        assert_eq!(
            u32::from_le_bytes(bytes[40..44].try_into().unwrap()),
            6,
            "3 samples"
        );
        let samples: Vec<i16> = bytes[44..]
            .chunks(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect();
        assert_eq!(samples, [0, i16::MAX, -i16::MAX]);
    }

    /// Against the real library and a real voice, when they are given:
    /// CARNINE_TEST_SHERPA_LIB=<dir with libsherpa-onnx-c-api.so>
    /// CARNINE_TEST_SHERPA_VOICE=<voice dir>. Checks the C struct layout.
    #[test]
    fn the_real_sherpa_voice_speaks_when_installed() {
        let (Ok(library), Ok(voice)) = (
            std::env::var("CARNINE_TEST_SHERPA_LIB"),
            std::env::var("CARNINE_TEST_SHERPA_VOICE"),
        ) else {
            return;
        };
        let mut synthesizer =
            sherpa::SherpaSynthesizer::load(Path::new(&library), Path::new(&voice), 1)
                .expect("the voice loads");
        let speech = synthesizer
            .synthesize("In 300 Metern rechts abbiegen.")
            .expect("speech");
        let seconds = speech.samples.len() as f32 / speech.sample_rate as f32;
        assert_eq!(speech.sample_rate, 22_050);
        assert!((1.0..5.0).contains(&seconds), "{seconds} s");
        if let Ok(out) = std::env::var("CARNINE_TEST_SHERPA_OUT") {
            write_wav(Path::new(&out), &speech).unwrap();
        }
    }

    #[test]
    fn the_sherpa_voice_needs_its_files() {
        let empty =
            std::env::temp_dir().join(format!("carnine-voice-empty-{}", std::process::id()));
        std::fs::create_dir_all(&empty).unwrap();
        let error = match sherpa::SherpaSynthesizer::load(&empty, &empty, 1) {
            Err(error) => format!("{error:#}"),
            Ok(_) => panic!("an empty directory is no voice"),
        };
        let _ = std::fs::remove_dir_all(&empty);
        assert!(error.contains("no .onnx model"), "{error}");
    }
}
