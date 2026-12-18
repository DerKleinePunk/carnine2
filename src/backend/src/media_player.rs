use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Context, Result};
use rand::seq::SliceRandom;
use rand::thread_rng;
use tokio::sync::broadcast;

use crate::audio_engine::{AudioEngine, Playback, RetryingAudioEngine, StreamStart};
use crate::carnine::{
    AudioEvent, AudioEventType, PlaybackSource, PlayerEvent, PlayerEventType, PlayerState,
    RepeatMode,
};
use crate::cpal_audio_engine::CpalAudioEngine;

#[derive(Debug, Clone, Copy, Default)]
enum PlaybackState {
    #[default]
    Stopped,
    Playing,
    Paused,
}

pub struct MediaPlayer {
    engine: Box<dyn AudioEngine>,
    playback: Mutex<Option<Box<dyn Playback>>>,
    state: Mutex<PlaybackState>,
    queue: Mutex<Vec<String>>,
    queue_entry_ids: Mutex<Vec<i64>>,
    queue_index: Mutex<Option<usize>>,
    playlist_id: Mutex<Option<i64>>,
    media_path: Mutex<Option<String>>,
    position_ms: Mutex<i64>,
    started_at: Mutex<Option<Instant>>,
    repeat_mode: Mutex<RepeatMode>,
    shuffle_enabled: Mutex<bool>,
    shuffle_order: Mutex<Vec<usize>>,
    shuffle_position: Mutex<usize>,
    events: broadcast::Sender<PlayerEvent>,
    audio_events: broadcast::Sender<AudioEvent>,
    duration_lookup: Mutex<Option<DurationLookup>>,
    /// Whether an output device was there when last reported (#56), so only
    /// a change goes out as an audio event.
    output_reported: Mutex<Option<bool>>,
    /// Duration of the last looked-up path, so position events - one a
    /// second - do not each open the library.
    duration_cache: Mutex<Option<(String, i64)>>,
    /// The spoken announcement playing over the music, if any.
    announcement: Mutex<Option<ActiveAnnouncement>>,
    /// Gain of announcements and of the music under them.
    announcement_levels: Mutex<AnnouncementLevels>,
    /// Counts the playbacks started, so the music held for an announcement
    /// is only taken up again if it is still the same playback.
    playback_starts: AtomicU64,
    /// Set while an announcement at music level 0 holds the music: the
    /// mixer stops pulling a source at gain 0, so the track stands still,
    /// and the position clock must stand still with it. The number is the
    /// playback that was held.
    music_held: Mutex<Option<u64>>,
    /// Music from the phone playing through the mixer (#225).
    phone: Mutex<Option<PhonePlayback>>,
    /// Pauses and plays the phone itself (AVRCP): when the own music takes
    /// over, and around an announcement at music level 0.
    phone_remote: Mutex<Option<Box<dyn PhoneRemote>>>,
    /// The phone this player paused for an announcement; only that pause
    /// is taken back when the announcement ends.
    phone_held: Mutex<Option<String>>,
    /// Tracks in a row that could not be played (#358). At one full round
    /// of the queue (one track with repeat-track) the player stops instead
    /// of starting ffmpeg again and again. Back to 0 when a track plays to
    /// its end and on every command.
    failed_in_a_row: Mutex<usize>,
    /// Serialises the commands that stop one track and start another
    /// (#356). Without it two overlapping calls (a double tap on Next, a
    /// track end racing a command) could each start a track, the second
    /// overwriting the first playback, whose mixer slot then leaked.
    commands: Mutex<()>,
}

/// How the active track ended on its own (#358).
#[derive(Debug, Clone, PartialEq, Eq)]
enum TrackEnd {
    /// Played to its end.
    Finished,
    /// Could not be played, with the reason.
    Failed(String),
}

struct PhonePlayback {
    playback: Box<dyn Playback>,
    /// The phone's Bluetooth address.
    address: String,
    /// What the phone calls itself, for the player state.
    name: String,
}

/// The phone's own play and pause (AVRCP), by its address.
pub trait PhoneRemote: Send + Sync {
    /// Held for a moment, played on afterwards (announcements).
    fn pause(&self, address: &str);
    fn play(&self, address: &str);
    /// Let go for good (the own music took over). Spotify keeps playing
    /// after an AVRCP Pause and sends sound again after ~15 s; after Stop
    /// it stays quiet (Michael's phone test 04.12.2026, decision A).
    fn stop(&self, address: &str);
}

/// Which announcement wins when two meet: a turn instruction cuts an
/// information short, an information never cuts a turn instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnnouncementPriority {
    Info,
    Maneuver,
}

struct ActiveAnnouncement {
    playback: Box<dyn Playback>,
    priority: AnnouncementPriority,
}

impl ActiveAnnouncement {
    /// Spoken to its end, or its file could not be played (#358): either
    /// way the music comes back up.
    fn ended(&self) -> bool {
        self.playback.is_finished() || self.playback.failure().is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnnouncementLevels {
    /// Gain of the spoken announcement, 0..1.
    pub volume: f32,
    /// Gain of the music while an announcement plays, 0..1.
    pub music_under: f32,
}

impl Default for AnnouncementLevels {
    fn default() -> Self {
        Self {
            volume: 1.0,
            music_under: 0.3,
        }
    }
}

/// Finds a track's duration by its path; the player knows no database.
pub type DurationLookup = Box<dyn Fn(&str) -> Option<i64> + Send + Sync>;

impl MediaPlayer {
    fn with_state(engine: Box<dyn AudioEngine>) -> Self {
        let (events, _) = broadcast::channel(32);
        let (audio_events, _) = broadcast::channel(32);
        Self {
            engine,
            playback: Mutex::new(None),
            state: Mutex::new(PlaybackState::default()),
            queue: Mutex::new(Vec::new()),
            queue_entry_ids: Mutex::new(Vec::new()),
            queue_index: Mutex::new(None),
            playlist_id: Mutex::new(None),
            media_path: Mutex::new(None),
            position_ms: Mutex::new(0),
            started_at: Mutex::new(None),
            repeat_mode: Mutex::new(RepeatMode::RepeatOff),
            shuffle_enabled: Mutex::new(false),
            shuffle_order: Mutex::new(Vec::new()),
            shuffle_position: Mutex::new(0),
            events,
            audio_events,
            duration_lookup: Mutex::new(None),
            output_reported: Mutex::new(None),
            duration_cache: Mutex::new(None),
            announcement: Mutex::new(None),
            announcement_levels: Mutex::new(AnnouncementLevels::default()),
            playback_starts: AtomicU64::new(0),
            music_held: Mutex::new(None),
            phone: Mutex::new(None),
            phone_remote: Mutex::new(None),
            phone_held: Mutex::new(None),
            failed_in_a_row: Mutex::new(0),
            commands: Mutex::new(()),
        }
    }

    /// Plays the phone (#225). The last source started wins: the own music
    /// pauses where it is and does not come back on its own. Under a
    /// running announcement the phone starts lowered like the music.
    pub fn start_phone(&self, start: StreamStart, address: &str, name: &str) -> Result<()> {
        let _commands = self.command_lock();
        let previous = self
            .phone
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(previous) = previous {
            let _ = previous.playback.stop();
        }
        // Started first: a phone that fails to start leaves the music alone.
        let playback = self.engine.start_stream(start);
        self.report_output_availability();
        let playback = playback?;
        let playing = matches!(
            *self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
            PlaybackState::Playing
        );
        if playing {
            if let Err(error) = self.pause() {
                tracing::warn!(%error, "pausing the own music for the phone failed");
            }
        }
        if self
            .announcement
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .is_some()
        {
            let music_under = self
                .announcement_levels
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .music_under;
            let _ = playback.set_levels(music_under, 1.0);
        }
        tracing::info!(address, "phone: playing");
        *self
            .phone
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(PhonePlayback {
            playback,
            address: address.to_owned(),
            name: name.to_owned(),
        });
        self.publish(PlayerEventType::PlayerSnapshot, "phone playing");
        Ok(())
    }

    /// The phone stopped sending (paused, disconnected). The own music
    /// stays where it is.
    pub fn stop_phone(&self) {
        let _commands = self.command_lock();
        let phone = self
            .phone
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(phone) = phone {
            tracing::info!(address = %phone.address, "phone: stopped");
            if let Err(error) = phone.playback.stop() {
                tracing::warn!(%error, "stopping the phone failed");
            }
            self.publish(PlayerEventType::PlayerSnapshot, "phone stopped");
        }
    }

    /// Address of the phone playing now.
    pub fn phone_address(&self) -> Option<String> {
        self.phone
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .map(|phone| phone.address.clone())
    }

    pub fn set_phone_remote(&self, remote: Box<dyn PhoneRemote>) {
        *self
            .phone_remote
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(remote);
    }

    fn with_phone_remote(&self, action: impl FnOnce(&dyn PhoneRemote)) {
        if let Some(remote) = self
            .phone_remote
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_deref()
        {
            action(remote);
        }
    }

    /// An announcement at music level 0: the phone pauses itself (the
    /// mixer pulling nothing would only lose its sound) and plays on after.
    fn hold_phone(&self) {
        let Some(address) = self.phone_address() else {
            return;
        };
        let mut held = self
            .phone_held
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if held.is_some() {
            return;
        }
        tracing::info!(%address, "phone: paused for an announcement");
        self.with_phone_remote(|remote| remote.pause(&address));
        *held = Some(address);
    }

    /// The announcement is over: play the phone again, if this player
    /// paused it and nothing else took over meanwhile.
    fn release_phone(&self) {
        let held = self
            .phone_held
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(address) = held {
            tracing::info!(%address, "phone: plays on after the announcement");
            self.with_phone_remote(|remote| remote.play(&address));
        }
    }

    /// The own music starts: the phone goes quiet and is asked to pause.
    fn yield_phone(&self) {
        // A phone paused for an announcement stays paused now.
        self.phone_held
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        let phone = self
            .phone
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        let Some(phone) = phone else {
            return;
        };
        tracing::info!(address = %phone.address, "phone: the own music takes over");
        self.with_phone_remote(|remote| remote.stop(&phone.address));
        if let Err(error) = phone.playback.stop() {
            tracing::warn!(%error, "stopping the phone failed");
        }
        self.publish(PlayerEventType::PlayerSnapshot, "the own music takes over");
    }

    pub fn set_announcement_levels(&self, levels: AnnouncementLevels) {
        *self
            .announcement_levels
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = levels;
    }

    /// Plays a spoken announcement (a WAV file) over the music and lowers
    /// the music while it lasts; at music level 0 the track stands still
    /// and goes on from there afterwards. A newer announcement replaces a running one
    /// of the same or lower priority; an information that meets a running
    /// turn instruction is dropped (false).
    ///
    /// The replaced announcement fades out beside the new one, which starts
    /// at once: stopping waits for the fade (250 ms in the cpal engine,
    /// against a click), and the new one used to wait for it (07.10.2026,
    /// every overlapping announcement ~¼ s late).
    pub fn play_announcement(&self, path: &str, priority: AnnouncementPriority) -> Result<bool> {
        let mut active = self
            .announcement
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if active
            .as_ref()
            .is_some_and(|current| !current.ended() && current.priority > priority)
        {
            return Ok(false);
        }
        if let Some(previous) = active.take() {
            std::thread::spawn(move || {
                if let Err(error) = previous.playback.stop() {
                    tracing::warn!(%error, "stopping the replaced announcement failed");
                }
            });
        }
        let levels = *self
            .announcement_levels
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let playback = self.engine.start(path)?;
        // Announcements only in front; rear speakers keep the music alone.
        playback.set_levels(levels.volume, 0.0)?;
        *active = Some(ActiveAnnouncement { playback, priority });
        self.set_music_gain(levels.music_under);
        // With rear speakers the music goes on there, so the track runs.
        if levels.music_under == 0.0 && !self.engine.has_rear_speakers() {
            self.hold_music();
            self.hold_phone();
        }
        Ok(true)
    }

    /// Stops the position clock of the playing track: at music level 0 the
    /// track stands still for the announcement (the mixer pulls nothing from
    /// a source at gain 0) and goes on from the same place afterwards.
    fn hold_music(&self) {
        let mut held = self
            .music_held
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let playing = matches!(
            *self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
            PlaybackState::Playing
        );
        if held.is_some() || !playing {
            return;
        }
        let position_ms = self.position_ms();
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = position_ms;
        *self
            .started_at
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        *held = Some(self.playback_starts.load(Ordering::Acquire));
    }

    /// Starts the position clock again after a held announcement, unless
    /// the track was paused, stopped, changed or sought meanwhile (those
    /// set the clock themselves).
    fn release_music(&self) {
        let Some(held) = self
            .music_held
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
        else {
            return;
        };
        let playing = matches!(
            *self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
            PlaybackState::Playing
        );
        if playing && held == self.playback_starts.load(Ordering::Acquire) {
            self.started_at
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .get_or_insert_with(Instant::now);
        }
    }

    /// Ends a finished announcement and brings the music back up; keeps the
    /// music down while one still plays (a track that started meanwhile, or
    /// one resumed, comes up at full gain). Called by the completion watcher.
    pub fn follow_announcement(&self) {
        let mut active = self
            .announcement
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(current) = active.as_ref() else {
            return;
        };
        // A lost output takes the announcement with it; it would never
        // report finished and the music would stay down.
        if current.ended() || !self.engine.output_available() {
            if let Some(finished) = active.take() {
                let _ = finished.playback.stop();
            }
            self.release_music();
            self.release_phone();
            self.set_music_gain(1.0);
        } else {
            let music_under = self
                .announcement_levels
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .music_under;
            self.set_music_gain(music_under);
        }
    }

    /// Sets the music's gain in front, only while it plays: a paused track
    /// sits at 0 and must stay silent. Rear speakers keep the full level.
    fn set_music_gain(&self, gain: f32) {
        // The phone is music too (#225).
        if let Some(phone) = self
            .phone
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
        {
            if let Err(error) = phone.playback.set_levels(gain, 1.0) {
                tracing::warn!(%error, "setting the phone's level failed");
            }
        }
        let playing = matches!(
            *self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
            PlaybackState::Playing
        );
        if !playing {
            return;
        }
        if let Some(playback) = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
        {
            if let Err(error) = playback.set_levels(gain, 1.0) {
                tracing::warn!(%error, "setting the music level failed");
            }
        }
    }

    /// Where the player state's `duration_ms` comes from. Without a lookup it
    /// stays 0.
    pub fn set_duration_lookup(&self, lookup: DurationLookup) {
        *self
            .duration_lookup
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(lookup);
        *self
            .duration_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
    }

    fn duration_ms(&self) -> i64 {
        let path = self.media_path();
        if path.is_empty() {
            return 0;
        }
        let mut cache = self
            .duration_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((cached_path, duration)) = cache.as_ref() {
            if *cached_path == path {
                return *duration;
            }
        }
        let duration = self
            .duration_lookup
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .and_then(|lookup| lookup(&path))
            .unwrap_or(0);
        *cache = Some((path, duration));
        duration
    }

    /// Builds the sole production player, backed by `cpal`. `cpal` opens
    /// the default output device eagerly, with `channels` (`[audio]
    /// channels`) or the device's own default, and plays the rear speakers
    /// at `rear_level` (`[audio] rear_percent`); without a device the player
    /// still comes up and retries on the next start (#55).
    /// `[audio] output_card` (#48) is opened by its own name (#250).
    pub fn new(channels: Option<u16>, rear_level: f32) -> Self {
        Self::with_state(Box::new(RetryingAudioEngine::new(Box::new(move || {
            Ok(Box::new(CpalAudioEngine::new(channels, rear_level)?) as Box<dyn AudioEngine>)
        }))))
    }

    /// False while there is no output device to play on.
    pub fn audio_output_available(&self) -> bool {
        self.engine.output_available()
    }

    /// Publishes AUDIO_OUTPUT_UNAVAILABLE or AUDIO_OUTPUT_AVAILABLE when the
    /// output device went away or came back since the last report (#56), so a
    /// UI can keep its hint for exactly as long. A missing device is also
    /// reported the first time; a present one only as a change.
    pub fn report_output_availability(&self) {
        let available = self.engine.output_available();
        let mut reported = self
            .output_reported
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let previous = reported.replace(available);
        if previous == Some(available) || (previous.is_none() && available) {
            return;
        }
        drop(reported);
        if available {
            tracing::info!("audio output available again");
            self.publish_audio(
                AudioEventType::AudioOutputAvailable,
                "audio output available",
            );
        } else {
            tracing::warn!("no audio output available");
            self.publish_audio(
                AudioEventType::AudioOutputUnavailable,
                "no audio output available",
            );
        }
    }

    /// Starts `input_path` on the engine; `None` starts at the beginning.
    /// A device that went away or came back is reported as an audio event,
    /// which the UI keeps its hint for (#56).
    fn start_engine(
        &self,
        input_path: &str,
        position_ms: Option<i64>,
    ) -> Result<Box<dyn Playback>> {
        self.playback_starts.fetch_add(1, Ordering::AcqRel);
        let started = match position_ms {
            Some(position_ms) => self.engine.start_at(input_path, position_ms),
            None => self.engine.start(input_path),
        };
        // A start is where a missing device is opened again, or found gone.
        self.report_output_availability();
        started
    }

    /// Injects a fake engine; the tests are the only callers.
    #[cfg(test)]
    pub(crate) fn with_engine(engine: Box<dyn AudioEngine>) -> Self {
        Self::with_state(engine)
    }

    pub fn execute(&self, command: &str, parameters: &str) -> Result<String> {
        let _commands = self.command_lock();
        self.reset_failures();
        let result = match command.trim().to_ascii_lowercase().as_str() {
            "play" | "resume" => self.play(parameters),
            "pause" => self.pause(),
            "stop" => self.stop_playback(true),
            "next" => self.next(),
            "previous" => self.previous(),
            "restart" => self.switch_track(0),
            "seek" => parameters
                .trim()
                .parse::<i64>()
                .with_context(|| format!("invalid seek delta: {parameters}"))
                .and_then(|delta_ms| self.seek(delta_ms)),
            "queue-entry" => self.play_queue_entry(parameters),
            unknown => Err(anyhow!("unknown media command: {unknown}")),
        };
        if let Err(error) = &result {
            self.publish(PlayerEventType::PlayerError, error.to_string());
        }
        result
    }

    pub fn subscribe_events(&self) -> broadcast::Receiver<PlayerEvent> {
        self.events.subscribe()
    }

    pub fn audio_event_sender(&self) -> broadcast::Sender<AudioEvent> {
        self.audio_events.clone()
    }

    pub fn snapshot_event(&self) -> PlayerEvent {
        PlayerEvent {
            event: PlayerEventType::PlayerSnapshot as i32,
            state: Some(self.player_state()),
            message: "current player state".to_string(),
        }
    }

    pub fn position_event(&self) -> PlayerEvent {
        PlayerEvent {
            event: PlayerEventType::PlayerPositionChanged as i32,
            state: Some(self.player_state()),
            message: "playback position updated".to_string(),
        }
    }

    pub fn position_ms(&self) -> i64 {
        let stored = *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let elapsed = self
            .started_at
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .map(|started| started.elapsed().as_millis() as i64)
            .unwrap_or(0);
        stored.saturating_add(elapsed)
    }

    pub fn playlist_id(&self) -> Option<i64> {
        *self
            .playlist_id
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The loose track loaded, if what is loaded is no playlist (#68). Still
    /// there after `stop`, which drops the current path but keeps the queue
    /// of one - the shutdown saves once more after stopping the player.
    pub fn loose_track_path(&self) -> Option<String> {
        if self.playlist_id().is_some() {
            return None;
        }
        let path = self.media_path();
        if !path.is_empty() {
            return Some(path);
        }
        let index = (*self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()))?;
        self.queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(index)
            .cloned()
    }

    pub fn playlist_entry_id(&self) -> Option<i64> {
        let index = *self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        index.and_then(|index| {
            self.queue_entry_ids
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .get(index)
                .copied()
        })
    }

    pub fn state(&self) -> &'static str {
        match *self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
        {
            PlaybackState::Stopped => "stopped",
            PlaybackState::Playing => "playing",
            PlaybackState::Paused => "paused",
        }
    }

    pub fn media_path(&self) -> String {
        self.media_path
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
            .unwrap_or_default()
    }

    /// Name of the phone playing now.
    pub fn phone_name(&self) -> Option<String> {
        self.phone
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .map(|phone| phone.name.clone())
    }

    pub fn player_state(&self) -> PlayerState {
        let phone_name = self.phone_name();
        PlayerState {
            source: if phone_name.is_some() {
                PlaybackSource::Phone
            } else {
                PlaybackSource::Library
            } as i32,
            phone_name: phone_name.unwrap_or_default(),
            status: self.state().to_string(),
            media_path: self.media_path(),
            position_ms: self.position_ms(),
            duration_ms: self.duration_ms(),
            playlist_id: self.playlist_id().unwrap_or_default() as u64,
            repeat_mode: self.repeat_mode() as i32,
            shuffle_enabled: self.shuffle_enabled(),
        }
    }

    pub fn repeat_mode(&self) -> RepeatMode {
        *self
            .repeat_mode
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn shuffle_enabled(&self) -> bool {
        *self
            .shuffle_enabled
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn set_repeat_mode(&self, mode: RepeatMode) {
        *self
            .repeat_mode
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = mode;
    }

    pub fn set_shuffle_mode(&self, enabled: bool) {
        *self
            .shuffle_enabled
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = enabled;
        if enabled {
            self.reshuffle_from_current();
        }
    }

    fn reshuffle_from_current(&self) {
        let queue_len = self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len();
        let current_index = *self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *self
            .shuffle_order
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) =
            shuffled_order(queue_len, current_index);
        *self
            .shuffle_position
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = 0;
    }

    fn publish(&self, event: PlayerEventType, message: impl Into<String>) {
        let _ = self.events.send(PlayerEvent {
            event: event as i32,
            state: Some(self.player_state()),
            message: message.into(),
        });
    }

    fn publish_audio(&self, event: AudioEventType, message: impl Into<String>) {
        let _ = self.audio_events.send(AudioEvent {
            event: event as i32,
            message: message.into(),
        });
    }

    /// Stops for the shutdown: unlike the Stop command the position stays,
    /// so the save after it resumes the track where it was. A running
    /// announcement and the phone's music stop too, rather than being
    /// dropped without a stop; the phone itself is not told (it keeps its
    /// own state for the next start).
    pub fn shutdown(&self) -> Result<()> {
        let announcement = self
            .announcement
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(announcement) = announcement {
            if let Err(error) = announcement.playback.stop() {
                tracing::warn!(%error, "stopping the announcement during shutdown failed");
            }
        }
        let phone = self
            .phone
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(phone) = phone {
            if let Err(error) = phone.playback.stop() {
                tracing::warn!(%error, "stopping the phone during shutdown failed");
            }
        }
        self.stop_playback(false).map(|_| ())
    }

    pub fn shutdown_output(&self) -> Result<()> {
        self.engine.shutdown()
    }

    fn stop_active_playback(&self) -> Result<()> {
        let active_playback = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(active_playback) = active_playback {
            active_playback.stop()?;
        }
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = 0;
        *self
            .started_at
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        Ok(())
    }

    pub fn play_playlist(
        &self,
        playlist_id: i64,
        entries: Vec<(i64, String)>,
        resume_entry_id: Option<i64>,
        resume_position_ms: i64,
        resume_mode: &str,
    ) -> Result<String> {
        let _commands = self.command_lock();
        if entries.is_empty() {
            bail!("playlist has no playable entries");
        }
        self.reset_failures();
        self.stop_active_playback()?;
        let selected_index = match resume_mode {
            "auto-play" | "start-last-title" | "restore_paused" => resume_entry_id
                .and_then(|entry_id| entries.iter().position(|(id, _)| *id == entry_id))
                .unwrap_or(0),
            mode => bail!("unsupported resume mode: {mode}"),
        };
        *self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) =
            entries.iter().map(|(_, path)| path.clone()).collect();
        *self
            .queue_entry_ids
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) =
            entries.iter().map(|(id, _)| *id).collect();
        *self
            .playlist_id
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(playlist_id);
        *self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(selected_index);
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = if resume_mode == "start-last-title"
        {
            0
        } else {
            resume_position_ms.max(0)
        };
        *self
            .media_path
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) =
            Some(entries[selected_index].1.clone());
        *self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Paused;
        if self.shuffle_enabled() {
            self.reshuffle_from_current();
        }
        if resume_mode == "auto-play" {
            self.start_current_path()?;
        }
        Ok("playlist loaded".to_string())
    }

    /// The playlist `playlist_id` was deleted (#14). If it is the one
    /// loaded, the current track stays as a loose track - a queue of one -
    /// so the music does not stop; what came after it went with the playlist.
    pub fn forget_playlist(&self, playlist_id: i64) {
        let _commands = self.command_lock();
        if self.playlist_id() != Some(playlist_id) {
            return;
        }
        let current_path = self.current_queue_path();
        {
            let mut queue = self
                .queue
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *queue = current_path.into_iter().collect();
            *self
                .queue_index
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) =
                (!queue.is_empty()).then_some(0);
        }
        self.queue_entry_ids
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clear();
        *self
            .playlist_id
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        self.reshuffle_from_current();
        self.publish(PlayerEventType::PlayerSnapshot, "playlist deleted");
    }

    /// The playlist entry `entry_id` was removed (#14). If it is in the
    /// loaded playlist, the queue follows, so its indexes keep matching the
    /// playlist's positions. For the current track the player goes on to the
    /// one that followed it - playing if it played, paused at the start
    /// otherwise - and stops when none follows.
    pub fn remove_playlist_entry(&self, entry_id: i64) -> Result<()> {
        let _commands = self.command_lock();
        let removed = {
            let mut entry_ids = self
                .queue_entry_ids
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let Some(removed) = entry_ids.iter().position(|id| *id == entry_id) else {
                return Ok(());
            };
            entry_ids.remove(removed);
            removed
        };
        let queue_len = {
            let mut queue = self
                .queue
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            queue.remove(removed);
            queue.len()
        };
        if queue_len == 0 {
            // Nothing of the playlist is left to come back to (#355): with
            // its id kept, the resume state named an empty playlist and the
            // next start failed on it.
            *self
                .playlist_id
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        }
        let current = *self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // Where the removed track stood in the shuffle order; the one after
        // it moves into that place.
        let shuffle_slot = self.drop_from_shuffle_order(removed);
        match current {
            Some(current) if current == removed => {
                let following = if self.shuffle_enabled() {
                    self.following_shuffled_index(shuffle_slot)
                } else if removed < queue_len {
                    Some(removed)
                } else {
                    (self.repeat_mode() == RepeatMode::RepeatQueue && queue_len > 0).then_some(0)
                };
                self.go_on_after_removed(following)
            }
            Some(current) if current > removed => {
                *self
                    .queue_index
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(current - 1);
                self.publish(PlayerEventType::PlayerSnapshot, "queue entry removed");
                Ok(())
            }
            _ => {
                self.publish(PlayerEventType::PlayerSnapshot, "queue entry removed");
                Ok(())
            }
        }
    }

    fn current_queue_path(&self) -> Option<String> {
        let index = (*self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()))?;
        self.queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(index)
            .cloned()
    }

    /// Takes queue index `removed` out of the shuffle order and renumbers the
    /// rest. Returns the slot it held, if it was in the order.
    fn drop_from_shuffle_order(&self, removed: usize) -> Option<usize> {
        let mut order = self
            .shuffle_order
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let slot = order.iter().position(|index| *index == removed);
        if let Some(slot) = slot {
            order.remove(slot);
            let mut position = self
                .shuffle_position
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if slot < *position {
                *position -= 1;
            }
        }
        for index in order.iter_mut() {
            if *index > removed {
                *index -= 1;
            }
        }
        slot
    }

    /// The track that follows in the shuffle order once the current one, at
    /// `slot`, is gone; at the end a new round for repeat=queue.
    fn following_shuffled_index(&self, slot: Option<usize>) -> Option<usize> {
        let queue_len = self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len();
        if queue_len == 0 {
            return None;
        }
        let mut order = self
            .shuffle_order
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut position = self
            .shuffle_position
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let slot = slot.unwrap_or(*position);
        if slot < order.len() {
            *position = slot;
            return order.get(slot).copied();
        }
        if self.repeat_mode() != RepeatMode::RepeatQueue {
            return None;
        }
        *order = shuffled_order(queue_len, None);
        *position = 0;
        order.first().copied()
    }

    fn go_on_after_removed(&self, following: Option<usize>) -> Result<()> {
        let was_playing = self.state() == "playing";
        self.stop_active_playback()?;
        match following {
            Some(index) if was_playing => self.start_at_index(index).map(|_| ()),
            Some(index) => {
                let path = self
                    .queue
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .get(index)
                    .cloned();
                *self
                    .queue_index
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(index);
                *self
                    .media_path
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = path;
                self.publish(PlayerEventType::PlayerTrackChanged, "queue entry removed");
                Ok(())
            }
            None => {
                *self
                    .queue_index
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
                *self
                    .media_path
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
                *self
                    .state
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Stopped;
                self.publish(PlayerEventType::PlayerStopped, "queue entry removed");
                Ok(())
            }
        }
    }

    /// Brings back a loose track that played last (#68), the way
    /// [`Self::play_playlist`] brings back a playlist: paused at
    /// `position_ms`, at the start for `start-last-title`, playing for
    /// `auto-play`. A file that is gone by now is left out rather than
    /// failing the start.
    pub fn restore_path(
        &self,
        input_path: &str,
        position_ms: i64,
        resume_mode: &str,
    ) -> Result<String> {
        let _commands = self.command_lock();
        if !matches!(
            resume_mode,
            "auto-play" | "start-last-title" | "restore_paused"
        ) {
            bail!("unsupported resume mode: {resume_mode}");
        }
        self.reset_failures();
        if !Path::new(input_path).is_file() {
            tracing::warn!(input_path, "last track is gone, nothing to restore");
            return Ok("last track is gone".to_string());
        }
        self.stop_active_playback()?;
        *self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = vec![input_path.to_string()];
        self.queue_entry_ids
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clear();
        *self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(0);
        *self
            .playlist_id
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = if resume_mode == "start-last-title"
        {
            0
        } else {
            position_ms.max(0)
        };
        *self
            .media_path
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(input_path.to_string());
        *self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Paused;
        if self.shuffle_enabled() {
            self.reshuffle_from_current();
        }
        if resume_mode == "auto-play" {
            self.start_current_path()?;
        }
        Ok("track loaded".to_string())
    }

    /// Without a path: resume what is loaded, or start the current track.
    /// With a path: play that file from the start as a queue of one, also
    /// over a paused or playing track - a path that only resumed the old
    /// track would silently play something other than what was asked for.
    fn play(&self, input_path: &str) -> Result<String> {
        if !input_path.is_empty() {
            return self.play_path(input_path);
        }
        let playback = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(active_playback) = playback.as_ref() {
            self.yield_phone();
            if let Err(error) = active_playback.resume() {
                // The output under this playback failed and was dropped
                // (#59): start the track again where it stopped, which opens
                // a new output.
                tracing::warn!(%error, "resume failed, restarting the track on a new output");
                drop(playback);
                return self.restart_at_current_position();
            }
            *self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Playing;
            *self
                .started_at
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Instant::now());
            self.publish_audio(
                AudioEventType::AudioSourceResumeRequested,
                "audio source resume requested",
            );
            self.publish(PlayerEventType::PlayerResumed, "playback resumed");
            return Ok("playback resumed".to_string());
        }
        drop(playback);
        if self.media_path().is_empty() {
            // Only answered to the caller before (#251), so nobody saw why
            // the play button did nothing.
            tracing::warn!("play without a track: nothing to play");
            bail!("nothing to play: choose a track or a playlist");
        }
        self.start_current_path()
    }

    fn restart_at_current_position(&self) -> Result<String> {
        let position_ms = self.position_ms();
        let path = self.media_path();
        let stale = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(stale) = stale {
            if let Err(error) = stale.stop() {
                tracing::warn!(%error, "failed to stop the playback of the lost output");
            }
        }
        self.start_path_at(&path, position_ms)
    }

    /// Pauses the bookkeeping when the output under a playing track failed
    /// (#59): nothing is audible any more, so the state must not say
    /// "playing" and the position must not keep running. Play resumes from
    /// here on a new output. True when it did so.
    pub fn handle_output_lost(&self) -> bool {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !matches!(*state, PlaybackState::Playing) || self.engine.output_available() {
            return false;
        }
        let position_ms = self.position_ms();
        *state = PlaybackState::Paused;
        drop(state);
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = position_ms;
        *self
            .started_at
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        tracing::warn!(position_ms, "audio output lost while playing; paused");
        self.report_output_availability();
        self.publish(
            PlayerEventType::PlayerPaused,
            "playback paused: audio output failed",
        );
        true
    }

    fn play_path(&self, input_path: &str) -> Result<String> {
        // Checked before anything stops, so a wrong path leaves the current
        // track alone.
        if !Path::new(input_path).is_file() {
            bail!("audio file does not exist: {input_path}");
        }
        self.stop_active_playback()?;
        *self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = vec![input_path.to_string()];
        // The loose file is no playlist entry; a stale id here would report
        // the previous playlist's first entry as playing.
        self.queue_entry_ids
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clear();
        *self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(0);
        *self
            .playlist_id
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = 0;
        if self.shuffle_enabled() {
            self.reshuffle_from_current();
        }
        self.start_path(input_path)
    }

    fn start_current_path(&self) -> Result<String> {
        let path = self.media_path();
        if path.is_empty() {
            bail!("no current media");
        }
        self.start_path_at(&path, self.position_ms())
    }

    fn start_path(&self, input_path: &str) -> Result<String> {
        self.start_path_at(input_path, 0)
    }

    fn start_path_at(&self, input_path: &str, position_ms: i64) -> Result<String> {
        self.yield_phone();
        let started_playback = self.start_engine(input_path, Some(position_ms))?;
        self.store_playback(started_playback);
        *self
            .media_path
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(input_path.to_string());
        *self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Playing;
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = position_ms.max(0);
        *self
            .started_at
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Instant::now());
        self.publish_audio(AudioEventType::AudioSourceStarted, "audio source started");
        self.publish(PlayerEventType::PlayerPlaybackStarted, "playback started");
        Ok("playback started".to_string())
    }

    /// Moves the current track by `delta_ms`, relative so a client with a
    /// slightly stale position still lands where it meant. Below the start it
    /// stops at 0; past a known duration it stops at the end, so the track
    /// finishes as if it had played out and repeat and shuffle take over. A
    /// paused track stays paused at the new position. The queue is untouched.
    pub fn seek(&self, delta_ms: i64) -> Result<String> {
        let state = *self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let path = self.media_path();
        if matches!(state, PlaybackState::Stopped) || path.is_empty() {
            bail!("no active playback to seek in");
        }
        let mut target_ms = self.position_ms().saturating_add(delta_ms).max(0);
        let duration_ms = self.duration_ms();
        if duration_ms > 0 {
            target_ms = target_ms.min(duration_ms);
        }
        let active_playback = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(active_playback) = active_playback {
            active_playback.stop()?;
        }
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = target_ms;
        *self
            .started_at
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        if matches!(state, PlaybackState::Playing) {
            match self.start_engine(&path, Some(target_ms)) {
                Ok(started_playback) => {
                    self.store_playback(started_playback);
                    *self
                        .started_at
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Instant::now());
                }
                Err(error) => {
                    // Nothing plays any more; paused at the target, Play
                    // tries again from there.
                    *self
                        .state
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Paused;
                    return Err(error);
                }
            }
        }
        self.publish(
            PlayerEventType::PlayerPositionChanged,
            "playback position sought",
        );
        Ok(format!("position {target_ms} ms"))
    }

    fn next(&self) -> Result<String> {
        self.switch_track(1)
    }

    fn previous(&self) -> Result<String> {
        self.switch_track(-1)
    }

    fn play_queue_entry(&self, index: &str) -> Result<String> {
        let index = index
            .parse::<usize>()
            .with_context(|| format!("invalid queue index: {index}"))?;
        self.switch_to_index(index)
    }

    fn switch_track(&self, direction: isize) -> Result<String> {
        let target_index = self
            .resolve_next_index(direction)
            .context("no adjacent track in queue")?;
        self.switch_to_index(target_index)
    }

    fn switch_to_index(&self, target_index: usize) -> Result<String> {
        let queue_len = self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len();
        if target_index >= queue_len {
            bail!("queue index out of range: {target_index}");
        }
        // Without a running track - a playlist restored paused after a
        // restart - picking an entry simply starts it; refusing that with
        // "no active playback" made no sense to someone tapping a title.
        let active_playback = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(active_playback) = active_playback {
            active_playback.stop()?;
        }
        self.start_at_index(target_index)
    }

    fn start_at_index(&self, target_index: usize) -> Result<String> {
        let next_path = self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(target_index)
            .cloned()
            .with_context(|| format!("queue index out of range: {target_index}"))?;
        // Like every other start: the last source started wins (#357).
        self.yield_phone();
        let started_playback = self.start_engine(&next_path, None)?;
        self.store_playback(started_playback);
        *self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(target_index);
        *self
            .media_path
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(next_path);
        *self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Playing;
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = 0;
        *self
            .started_at
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Instant::now());
        self.publish(PlayerEventType::PlayerTrackChanged, "playback switched");
        Ok("playback switched".to_string())
    }

    /// Resolves the queue index to move to from the current position,
    /// honoring repeat/shuffle. `None` means there is nowhere to go (e.g.
    /// past the end of the queue with repeat off).
    fn resolve_next_index(&self, direction: isize) -> Option<usize> {
        let queue_len = self
            .queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len();
        if queue_len == 0 {
            return None;
        }
        let repeat_mode = self.repeat_mode();
        let current_index = *self
            .queue_index
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if repeat_mode == RepeatMode::RepeatTrack {
            return current_index;
        }
        if self.shuffle_enabled() {
            return self.resolve_next_shuffled_index(direction, queue_len, repeat_mode);
        }
        let current_index = current_index?;
        let raw_next = current_index as isize + direction;
        if raw_next < 0 {
            return (repeat_mode == RepeatMode::RepeatQueue).then(|| queue_len - 1);
        }
        if raw_next as usize >= queue_len {
            return (repeat_mode == RepeatMode::RepeatQueue).then_some(0);
        }
        Some(raw_next as usize)
    }

    fn resolve_next_shuffled_index(
        &self,
        direction: isize,
        queue_len: usize,
        repeat_mode: RepeatMode,
    ) -> Option<usize> {
        let mut order = self
            .shuffle_order
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if order.len() != queue_len {
            *order = shuffled_order(queue_len, None);
        }
        let mut position = self
            .shuffle_position
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let raw_next = *position as isize + direction;
        if raw_next < 0 {
            return None;
        }
        if raw_next as usize >= order.len() {
            if repeat_mode != RepeatMode::RepeatQueue {
                return None;
            }
            *order = shuffled_order(queue_len, None);
            *position = 0;
            return order.first().copied();
        }
        *position = raw_next as usize;
        order.get(*position).copied()
    }

    /// How the active track ended on its own, if it did, while the player
    /// plays: played to its end, or could not be played (#358).
    fn active_track_end(&self) -> Option<TrackEnd> {
        let playing = matches!(
            *self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
            PlaybackState::Playing
        );
        if !playing {
            return None;
        }
        let playback = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let playback = playback.as_ref()?;
        if let Some(reason) = playback.failure() {
            return Some(TrackEnd::Failed(reason));
        }
        playback.is_finished().then_some(TrackEnd::Finished)
    }

    /// Held for the whole of a command, see `commands`. Taken only by the
    /// entry points, never by what they call, so it cannot be taken twice.
    fn command_lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.commands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Stores the playback just started. One that is still stored is
    /// stopped rather than overwritten (#356): an overwritten playback was
    /// never stopped and kept its slot in the mixer for good.
    fn store_playback(&self, started: Box<dyn Playback>) {
        let previous = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .replace(started);
        if let Some(previous) = previous {
            tracing::warn!("a playback was still active when the next one started; stopped now");
            if let Err(error) = previous.stop() {
                tracing::warn!(%error, "stopping the earlier playback failed");
            }
        }
    }

    fn reset_failures(&self) {
        *self
            .failed_in_a_row
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = 0;
    }

    /// The active track could not be played (#358): reported as an error,
    /// then the player goes on like after a track's end - unless that would
    /// only try the same failing tracks again: after one full round of
    /// failures in a row (one track with repeat-track) it stops.
    /// For the tests: what the watcher does for this end.
    #[cfg(test)]
    fn handle_track_failed(&self, reason: &str) {
        let _commands = self.command_lock();
        self.track_failed(reason);
    }

    fn track_failed(&self, reason: &str) {
        let path = self.media_path();
        let active_playback = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(active_playback) = active_playback {
            let _ = active_playback.stop();
        }
        tracing::warn!(path, reason, "track could not be played");
        self.publish(PlayerEventType::PlayerError, format!("{path}: {reason}"));
        let failed = {
            let mut failed = self
                .failed_in_a_row
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *failed += 1;
            *failed
        };
        let round = if self.repeat_mode() == RepeatMode::RepeatTrack {
            1
        } else {
            self.queue
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .len()
                .max(1)
        };
        if failed >= round {
            self.reset_failures();
            tracing::warn!(
                failed,
                "no track of the queue could be played, the player stops"
            );
            let _ = self.stop_playback(true);
            return;
        }
        self.go_on_after_track();
    }

    /// For the tests: what the watcher does for this end.
    #[cfg(test)]
    fn handle_track_finished(&self) {
        let _commands = self.command_lock();
        self.track_finished();
    }

    /// What the watcher saw, handled under the command lock - unless a
    /// command started another track in between, which must not be skipped
    /// for the old one's end (#356).
    fn handle_track_end(&self, end: TrackEnd) {
        let _commands = self.command_lock();
        if self.active_track_end().as_ref() != Some(&end) {
            return;
        }
        match end {
            TrackEnd::Finished => self.track_finished(),
            TrackEnd::Failed(reason) => self.track_failed(&reason),
        }
    }

    fn track_finished(&self) {
        self.reset_failures();
        let active_playback = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
        if let Some(active_playback) = active_playback {
            if let Err(error) = active_playback.stop() {
                self.publish(PlayerEventType::PlayerError, error.to_string());
                return;
            }
        }
        self.go_on_after_track();
    }

    /// After a track ended (played or failed): the next one by repeat and
    /// shuffle, or the end of the queue.
    fn go_on_after_track(&self) {
        match self.resolve_next_index(1) {
            Some(next_index) => {
                if let Err(error) = self.start_at_index(next_index) {
                    self.publish(PlayerEventType::PlayerError, error.to_string());
                }
            }
            None => {
                *self
                    .position_ms
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = 0;
                *self
                    .started_at
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
                *self
                    .state
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Stopped;
                self.publish(PlayerEventType::PlayerQueueFinished, "playlist finished");
            }
        }
    }

    fn pause(&self) -> Result<String> {
        let playback = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        playback.as_ref().context("no active playback")?.pause()?;
        let position_ms = self.position_ms();
        *self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Paused;
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = position_ms;
        *self
            .started_at
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        self.publish_audio(
            AudioEventType::AudioSourcePauseRequested,
            "audio source pause requested",
        );
        self.publish(PlayerEventType::PlayerPaused, "playback paused");
        Ok("playback paused".to_string())
    }

    /// Stops the track but keeps it, and the queue, as the current one (#251):
    /// Play afterwards starts it again. The UI only sends Play while it
    /// knows a track, so dropping it here left the play button dead after a
    /// Stop. `rewind` (the Stop command) puts the position back to the start;
    /// the shutdown keeps it for the resume state.
    fn stop_playback(&self, rewind: bool) -> Result<String> {
        let mut playback = self
            .playback
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let position_ms = if rewind { 0 } else { self.position_ms() };
        if let Some(active_playback) = playback.take() {
            self.publish_audio(
                AudioEventType::AudioSourceStopRequested,
                "audio source stop requested",
            );
            active_playback.stop()?;
            self.publish_audio(AudioEventType::AudioDecoderStopped, "audio decoder stopped");
            self.publish_audio(AudioEventType::AudioSourceRemoved, "audio source removed");
        }
        *self
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = position_ms;
        *self
            .started_at
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        *self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = PlaybackState::Stopped;
        self.publish(PlayerEventType::PlayerStopped, "playback stopped");
        Ok("playback stopped".to_string())
    }

    /// Spawns a background task that polls for natural track completion
    /// and auto-advances (honoring repeat/shuffle), independent of whether
    /// any gRPC client is subscribed to the player event stream.
    pub fn spawn_completion_watcher(player: Arc<MediaPlayer>) {
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(250));
            loop {
                interval.tick().await;
                player.handle_output_lost();
                player.report_output_availability();
                player.follow_announcement();
                if let Some(end) = player.active_track_end() {
                    let player = Arc::clone(&player);
                    let _ = tokio::task::spawn_blocking(move || player.handle_track_end(end)).await;
                }
            }
        });
    }
}

fn shuffled_order(len: usize, pinned_first: Option<usize>) -> Vec<usize> {
    let mut order: Vec<usize> = (0..len).collect();
    match pinned_first.filter(|index| *index < len) {
        Some(pinned) => {
            order.retain(|&index| index != pinned);
            order.shuffle(&mut thread_rng());
            order.insert(0, pinned);
        }
        None => order.shuffle(&mut thread_rng()),
    }
    order
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use super::{MediaPlayer, TrackEnd};
    use crate::audio_engine::{AudioEngine, Playback};
    use crate::carnine::{PlayerEvent, PlayerEventType, RepeatMode};
    use anyhow::Result;

    fn player() -> MediaPlayer {
        player_with_finish_control().0
    }

    #[test]
    fn without_an_output_device_play_fails_and_reports_the_missing_output() {
        use crate::audio_engine::RetryingAudioEngine;
        use crate::carnine::AudioEventType;

        let player = MediaPlayer::with_engine(Box::new(RetryingAudioEngine::new(Box::new(|| {
            Err(anyhow::anyhow!("snd_pcm_open failed"))
        }))));
        let mut audio_events = player.audio_event_sender().subscribe();
        let track =
            std::env::temp_dir().join(format!("carnine-no-output-test-{}.mp3", std::process::id()));
        std::fs::write(&track, b"").expect("test track should be writable");

        assert!(!player.audio_output_available());
        let error = player
            .execute("play", &track.to_string_lossy())
            .expect_err("play must fail without a device");
        let _ = std::fs::remove_file(&track);
        assert!(format!("{error:#}").contains("no audio output available"));
        let event = audio_events
            .try_recv()
            .expect("the missing output is published");
        assert_eq!(event.event, AudioEventType::AudioOutputUnavailable as i32);
        // Once, not on every further attempt (#56).
        let _ = player.execute("play", &track.to_string_lossy());
        assert!(audio_events.try_recv().is_err());
        assert!(player.shutdown_output().is_ok());
    }

    // #56: HDMI that comes up late. The hint must stay while the device is
    // missing and go once a later start opens it - each change reported once.
    #[test]
    fn a_device_that_appears_later_is_reported_as_available_again() {
        use crate::audio_engine::RetryingAudioEngine;
        use crate::carnine::AudioEventType;
        use std::sync::atomic::AtomicBool;

        let present = Arc::new(AtomicBool::new(false));
        let factory_present = Arc::clone(&present);
        let player =
            MediaPlayer::with_engine(Box::new(RetryingAudioEngine::new(Box::new(move || {
                if factory_present.load(Ordering::SeqCst) {
                    Ok(Box::new(FakeAudioEngine {
                        finished: Arc::new(AtomicBool::new(false)),
                        starts: StartLog::default(),
                    }) as Box<dyn AudioEngine>)
                } else {
                    Err(anyhow::anyhow!("snd_pcm_open failed"))
                }
            }))));
        let mut audio_events = player.audio_event_sender().subscribe();
        let track =
            std::env::temp_dir().join(format!("carnine-late-output-{}.mp3", std::process::id()));
        std::fs::write(&track, b"").expect("test track should be writable");
        let path = track.to_string_lossy().into_owned();
        let mut events = || -> Vec<i32> {
            std::iter::from_fn(|| audio_events.try_recv().ok())
                .map(|event| event.event)
                .collect()
        };

        assert!(player.execute("play", &path).is_err());
        player.report_output_availability();
        assert_eq!(events(), [AudioEventType::AudioOutputUnavailable as i32]);

        present.store(true, Ordering::SeqCst);
        player
            .execute("play", &path)
            .expect("the device is there now");
        player.report_output_availability();

        let after = events();
        assert_eq!(
            after
                .iter()
                .filter(|event| **event == AudioEventType::AudioOutputAvailable as i32)
                .count(),
            1
        );
        assert!(!after.contains(&(AudioEventType::AudioOutputUnavailable as i32)));
        let _ = std::fs::remove_file(track);
    }

    /// A playback that records every gain it is set to.
    struct LevelPlayback {
        path: String,
        finished: Arc<AtomicBool>,
        failed: Arc<Mutex<std::collections::HashSet<String>>>,
        gains: Arc<Mutex<Vec<(String, f32)>>>,
        speaker_levels: Arc<Mutex<Vec<(String, f32, f32)>>>,
        /// How long stopping takes, like the cpal engine's fade.
        stop_delay: Duration,
    }

    impl Playback for LevelPlayback {
        fn pause(&self) -> Result<()> {
            self.gains.lock().unwrap().push((self.path.clone(), 0.0));
            Ok(())
        }
        fn resume(&self) -> Result<()> {
            self.gains.lock().unwrap().push((self.path.clone(), 1.0));
            Ok(())
        }
        fn set_gain(&self, gain: f32) -> Result<()> {
            self.gains.lock().unwrap().push((self.path.clone(), gain));
            Ok(())
        }
        fn set_levels(&self, front: f32, rear: f32) -> Result<()> {
            self.speaker_levels
                .lock()
                .unwrap()
                .push((self.path.clone(), front, rear));
            self.set_gain(front)
        }
        fn stop(self: Box<Self>) -> Result<()> {
            std::thread::sleep(self.stop_delay);
            self.gains.lock().unwrap().push((self.path.clone(), -1.0));
            Ok(())
        }
        fn is_finished(&self) -> bool {
            self.finished.load(Ordering::Acquire)
        }
        fn failure(&self) -> Option<String> {
            self.failed
                .lock()
                .unwrap()
                .contains(&self.path)
                .then(|| "ffmpeg could not decode the file".to_owned())
        }
    }

    /// Each started path gets its own "finished" flag.
    #[derive(Default)]
    struct LevelEngine {
        finished: Arc<Mutex<std::collections::HashMap<String, Arc<AtomicBool>>>>,
        /// Paths whose playback reports that it could not be decoded (#358).
        failed: Arc<Mutex<std::collections::HashSet<String>>>,
        gains: Arc<Mutex<Vec<(String, f32)>>>,
        speaker_levels: Arc<Mutex<Vec<(String, f32, f32)>>>,
        rear_speakers: bool,
        stop_delay: Duration,
    }

    impl AudioEngine for LevelEngine {
        fn start(&self, input_path: &str) -> Result<Box<dyn Playback>> {
            let finished = Arc::new(AtomicBool::new(false));
            self.finished
                .lock()
                .unwrap()
                .insert(input_path.to_string(), Arc::clone(&finished));
            Ok(Box::new(LevelPlayback {
                path: input_path.to_string(),
                finished,
                failed: Arc::clone(&self.failed),
                gains: Arc::clone(&self.gains),
                speaker_levels: Arc::clone(&self.speaker_levels),
                stop_delay: self.stop_delay,
            }))
        }

        fn has_rear_speakers(&self) -> bool {
            self.rear_speakers
        }

        /// The phone (#225) as a playback named "phone".
        fn start_stream(
            &self,
            start: crate::audio_engine::StreamStart,
        ) -> Result<Box<dyn Playback>> {
            let (source, _consumer) = start(48_000)?;
            drop(source);
            Ok(Box::new(LevelPlayback {
                path: "phone".to_string(),
                finished: Arc::new(AtomicBool::new(false)),
                failed: Arc::clone(&self.failed),
                gains: Arc::clone(&self.gains),
                speaker_levels: Arc::clone(&self.speaker_levels),
                stop_delay: self.stop_delay,
            }))
        }
    }

    struct Levels {
        player: MediaPlayer,
        finished: Arc<Mutex<std::collections::HashMap<String, Arc<AtomicBool>>>>,
        failed: Arc<Mutex<std::collections::HashSet<String>>>,
        gains: Arc<Mutex<Vec<(String, f32)>>>,
        speaker_levels: Arc<Mutex<Vec<(String, f32, f32)>>>,
        track: String,
    }

    impl Levels {
        fn new() -> Self {
            Self::with_engine(LevelEngine::default())
        }

        /// An output with rear speakers (`[audio] channels = 4`).
        fn with_rear_speakers() -> Self {
            Self::with_engine(LevelEngine {
                rear_speakers: true,
                ..LevelEngine::default()
            })
        }

        fn with_engine(engine: LevelEngine) -> Self {
            let finished = Arc::clone(&engine.finished);
            let failed = Arc::clone(&engine.failed);
            let gains = Arc::clone(&engine.gains);
            let speaker_levels = Arc::clone(&engine.speaker_levels);
            let player = MediaPlayer::with_engine(Box::new(engine));
            let track = std::env::temp_dir()
                .join(format!(
                    "carnine-levels-{}-{:?}.mp3",
                    std::process::id(),
                    std::thread::current().id()
                ))
                .to_string_lossy()
                .into_owned();
            std::fs::write(&track, b"").unwrap();
            player.execute("play", &track).expect("music plays");
            Self {
                player,
                finished,
                failed,
                gains,
                speaker_levels,
                track,
            }
        }

        /// Front and rear levels set since the last call, as (path, front, rear).
        fn take_speaker_levels(&self) -> Vec<(String, f32, f32)> {
            std::mem::take(&mut *self.speaker_levels.lock().unwrap())
        }

        fn finish(&self, path: &str) {
            self.finished.lock().unwrap()[path].store(true, Ordering::Release);
        }

        /// `path` could not be decoded (#358).
        fn fail(&self, path: &str) {
            self.failed.lock().unwrap().insert(path.to_string());
        }

        /// Gains set since the last call, up to the moment `path` has been
        /// stopped; a replaced announcement stops on its own thread.
        fn take_until_stopped(&self, path: &str) -> Vec<(String, f32)> {
            let deadline = Instant::now() + Duration::from_secs(3);
            let mut seen = Vec::new();
            while !seen.contains(&(path.to_string(), -1.0)) {
                assert!(Instant::now() < deadline, "{path} never stopped: {seen:?}");
                seen.extend(self.take());
                std::thread::sleep(Duration::from_millis(5));
            }
            seen
        }

        /// Gains set since the last call, as (path, gain).
        fn take(&self) -> Vec<(String, f32)> {
            std::mem::take(&mut *self.gains.lock().unwrap())
        }
    }

    impl Drop for Levels {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.track);
        }
    }

    use super::{AnnouncementLevels, AnnouncementPriority};

    const PHONE: &str = "AA:BB:CC:DD:EE:0F";

    /// Records "pause …" and "play …" as the phone would get them.
    struct RecordingRemote(Arc<Mutex<Vec<String>>>);

    impl super::PhoneRemote for RecordingRemote {
        fn pause(&self, address: &str) {
            self.0.lock().unwrap().push(format!("pause {address}"));
        }
        fn play(&self, address: &str) {
            self.0.lock().unwrap().push(format!("play {address}"));
        }
        fn stop(&self, address: &str) {
            self.0.lock().unwrap().push(format!("stop {address}"));
        }
    }

    fn remote(levels: &Levels) -> Arc<Mutex<Vec<String>>> {
        let asked = Arc::new(Mutex::new(Vec::new()));
        levels
            .player
            .set_phone_remote(Box::new(RecordingRemote(Arc::clone(&asked))));
        asked
    }

    fn announce_silent(levels: &Levels) {
        levels.player.set_announcement_levels(AnnouncementLevels {
            volume: 1.0,
            music_under: 0.0,
        });
        assert!(levels
            .player
            .play_announcement("/run/a.wav", AnnouncementPriority::Maneuver)
            .unwrap());
    }

    #[test]
    fn at_music_level_0_the_phone_pauses_for_the_announcement_and_plays_on() {
        let levels = Levels::new();
        let asked = remote(&levels);
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        announce_silent(&levels);
        assert_eq!(*asked.lock().unwrap(), [format!("pause {PHONE}")]);
        // A second announcement does not pause twice.
        assert!(levels
            .player
            .play_announcement("/run/b.wav", AnnouncementPriority::Maneuver)
            .unwrap());
        assert_eq!(asked.lock().unwrap().len(), 1);
        levels.finish("/run/b.wav");
        levels.player.follow_announcement();
        assert_eq!(
            *asked.lock().unwrap(),
            [format!("pause {PHONE}"), format!("play {PHONE}")]
        );
        // Only once.
        levels.player.follow_announcement();
        assert_eq!(asked.lock().unwrap().len(), 2);
    }

    #[test]
    fn above_music_level_0_the_phone_is_only_lowered() {
        let levels = Levels::new();
        let asked = remote(&levels);
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        levels.player.set_announcement_levels(AnnouncementLevels {
            volume: 1.0,
            music_under: 0.3,
        });
        assert!(levels
            .player
            .play_announcement("/run/a.wav", AnnouncementPriority::Maneuver)
            .unwrap());
        levels.finish("/run/a.wav");
        levels.player.follow_announcement();
        assert!(asked.lock().unwrap().is_empty());
    }

    #[test]
    fn a_phone_the_driver_paused_is_not_started_by_an_announcement() {
        let levels = Levels::new();
        let asked = remote(&levels);
        // No phone playing: nothing to pause, nothing to play afterwards.
        announce_silent(&levels);
        levels.finish("/run/a.wav");
        levels.player.follow_announcement();
        assert!(asked.lock().unwrap().is_empty());
    }

    #[test]
    fn own_music_during_the_announcement_keeps_the_phone_paused() {
        let levels = Levels::new();
        let asked = remote(&levels);
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        announce_silent(&levels);
        levels.player.execute("play", "").unwrap();
        levels.finish("/run/a.wav");
        levels.player.follow_announcement();
        assert!(
            !asked.lock().unwrap().contains(&format!("play {PHONE}")),
            "{:?}",
            asked.lock().unwrap()
        );
    }

    #[test]
    fn with_rear_speakers_the_phone_plays_on_under_the_announcement() {
        let levels = Levels::with_rear_speakers();
        let asked = remote(&levels);
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        announce_silent(&levels);
        assert!(asked.lock().unwrap().is_empty());
    }

    /// A phone source that starts, or fails to.
    fn phone_start(works: bool) -> crate::audio_engine::StreamStart {
        struct Silent;
        impl crate::audio_engine::StreamSource for Silent {
            fn stop(self: Box<Self>) -> Result<()> {
                Ok(())
            }
        }
        Box::new(move |_rate| {
            if !works {
                anyhow::bail!("PCM gone");
            }
            let (_producer, consumer) =
                ringbuf::traits::Split::split(ringbuf::HeapRb::<f32>::new(4));
            Ok((
                Box::new(Silent) as Box<dyn crate::audio_engine::StreamSource>,
                consumer,
            ))
        })
    }

    #[test]
    fn the_phone_pauses_the_own_music_which_does_not_come_back_on_its_own() {
        let levels = Levels::new();
        levels.take();
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        assert_eq!(levels.take(), [(levels.track.clone(), 0.0)], "paused");
        assert_eq!(levels.player.state(), "paused");
        assert_eq!(levels.player.phone_address().as_deref(), Some(PHONE));

        levels.player.stop_phone();
        assert_eq!(levels.take(), [("phone".to_string(), -1.0)]);
        assert_eq!(
            levels.player.state(),
            "paused",
            "the own music stays paused"
        );
        assert_eq!(levels.player.phone_address(), None);
    }

    #[test]
    fn the_player_state_says_when_the_phone_plays_and_which() {
        use crate::carnine::{PlaybackSource, PlayerEventType};

        let levels = Levels::new();
        let mut events = levels.player.subscribe_events();
        assert_eq!(
            levels.player.player_state().source,
            PlaybackSource::Library as i32
        );
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        let state = levels.player.player_state();
        assert_eq!(state.source, PlaybackSource::Phone as i32);
        assert_eq!(state.phone_name, "Pixel");
        assert_eq!(state.status, "paused", "the own music, paused");

        levels.player.stop_phone();
        let state = levels.player.player_state();
        assert_eq!(state.source, PlaybackSource::Library as i32);
        assert!(state.phone_name.is_empty());

        // Each change is a snapshot with the new source, so the UI needs no
        // new event type.
        let mut sources = Vec::new();
        while let Ok(event) = events.try_recv() {
            if event.event == PlayerEventType::PlayerSnapshot as i32 {
                sources.push(event.state.unwrap().source);
            }
        }
        assert_eq!(
            sources,
            [PlaybackSource::Phone as i32, PlaybackSource::Library as i32]
        );
    }

    #[test]
    fn a_phone_that_fails_to_start_leaves_the_music_playing() {
        let levels = Levels::new();
        levels.take();
        assert!(levels
            .player
            .start_phone(phone_start(false), PHONE, "Pixel")
            .is_err());
        assert!(levels.take().is_empty());
        assert_eq!(levels.player.state(), "playing");
        assert_eq!(levels.player.phone_address(), None);
    }

    // #357: Next, Previous, a queue entry and restart went through
    // start_at_index, which did not quiet the phone: both played mixed.
    #[test]
    fn switching_tracks_in_the_queue_quiets_the_phone_too() {
        let levels = Levels::new();
        let asked = Arc::new(Mutex::new(Vec::<String>::new()));
        let record = Arc::clone(&asked);
        levels
            .player
            .set_phone_remote(Box::new(RecordingRemote(record)));
        levels
            .player
            .play_playlist(
                3,
                vec![
                    (31, "/music/one.mp3".to_string()),
                    (32, "/music/two.mp3".to_string()),
                ],
                Some(31),
                0,
                "auto-play",
            )
            .unwrap();

        for (command, parameters) in [
            ("next", ""),
            ("previous", ""),
            ("queue-entry", "1"),
            ("restart", ""),
        ] {
            levels
                .player
                .start_phone(phone_start(true), PHONE, "Pixel")
                .unwrap();
            asked.lock().unwrap().clear();

            levels.player.execute(command, parameters).unwrap();

            assert_eq!(levels.player.phone_address(), None, "{command}");
            assert_eq!(
                *asked.lock().unwrap(),
                [format!("stop {PHONE}")],
                "{command}"
            );
        }
    }

    #[test]
    fn playing_the_own_music_quiets_the_phone_and_asks_it_to_pause() {
        let levels = Levels::new();
        let asked = Arc::new(Mutex::new(Vec::<String>::new()));
        let record = Arc::clone(&asked);
        levels
            .player
            .set_phone_remote(Box::new(RecordingRemote(record)));
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        levels.take();

        levels.player.execute("play", "").unwrap();
        assert_eq!(
            levels.take(),
            [("phone".to_string(), -1.0), (levels.track.clone(), 1.0)],
            "the phone stops before the music comes back"
        );
        assert_eq!(*asked.lock().unwrap(), [format!("stop {PHONE}")]);
        assert_eq!(levels.player.phone_address(), None);

        // A new track takes over from the phone as well.
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        levels.take();
        levels.player.execute("play", &levels.track).unwrap();
        assert!(levels.take().contains(&("phone".to_string(), -1.0)));
        assert_eq!(asked.lock().unwrap().len(), 2);
    }

    #[test]
    fn a_second_phone_start_replaces_the_first() {
        let levels = Levels::new();
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        levels.take();
        levels
            .player
            .start_phone(phone_start(true), "11:22:33:44:55:66", "Pixel")
            .unwrap();
        assert_eq!(levels.take(), [("phone".to_string(), -1.0)]);
        assert_eq!(
            levels.player.phone_address().as_deref(),
            Some("11:22:33:44:55:66")
        );
    }

    #[test]
    fn announcements_lower_the_phone_like_the_music() {
        let levels = Levels::new();
        levels.player.set_announcement_levels(AnnouncementLevels {
            volume: 1.0,
            music_under: 0.3,
        });
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        levels.take();
        assert!(levels
            .player
            .play_announcement("/run/a.wav", AnnouncementPriority::Maneuver)
            .unwrap());
        assert!(levels.take().contains(&("phone".to_string(), 0.3)));
        levels.finish("/run/a.wav");
        levels.player.follow_announcement();
        assert!(levels.take().contains(&("phone".to_string(), 1.0)));
    }

    #[test]
    fn a_phone_starting_under_an_announcement_starts_lowered() {
        let levels = Levels::new();
        levels.player.set_announcement_levels(AnnouncementLevels {
            volume: 1.0,
            music_under: 0.3,
        });
        assert!(levels
            .player
            .play_announcement("/run/a.wav", AnnouncementPriority::Maneuver)
            .unwrap());
        levels.take();
        levels
            .player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        assert!(levels.take().contains(&("phone".to_string(), 0.3)));
    }

    #[test]
    fn an_announcement_lowers_the_music_and_brings_it_back_when_done() {
        let levels = Levels::new();
        levels.player.set_announcement_levels(AnnouncementLevels {
            volume: 0.8,
            music_under: 0.25,
        });
        levels.take();

        assert!(levels
            .player
            .play_announcement("/run/a.wav", AnnouncementPriority::Maneuver)
            .unwrap());
        assert_eq!(
            levels.take(),
            [
                ("/run/a.wav".to_string(), 0.8),
                (levels.track.clone(), 0.25)
            ]
        );

        levels.player.follow_announcement();
        assert_eq!(
            levels.take(),
            [(levels.track.clone(), 0.25)],
            "still speaking: music stays down"
        );

        levels.finish("/run/a.wav");
        levels.player.follow_announcement();
        assert_eq!(
            levels.take(),
            [
                ("/run/a.wav".to_string(), -1.0),
                (levels.track.clone(), 1.0)
            ]
        );

        levels.player.follow_announcement();
        assert!(levels.take().is_empty(), "nothing left to follow");
    }

    // #358: an announcement file that cannot be decoded no longer counts as
    // finished; it must still end the announcement, or the music would stay
    // down for good.
    #[test]
    fn an_announcement_that_cannot_be_played_brings_the_music_back() {
        let levels = Levels::new();
        levels.player.set_announcement_levels(AnnouncementLevels {
            volume: 0.8,
            music_under: 0.25,
        });
        levels.take();
        assert!(levels
            .player
            .play_announcement("/run/broken.wav", AnnouncementPriority::Maneuver)
            .unwrap());
        levels.take();

        levels.fail("/run/broken.wav");
        levels.player.follow_announcement();

        assert_eq!(
            levels.take(),
            [
                ("/run/broken.wav".to_string(), -1.0),
                (levels.track.clone(), 1.0)
            ]
        );
        assert!(
            levels
                .player
                .play_announcement("/run/next.wav", AnnouncementPriority::Info)
                .unwrap(),
            "a broken announcement does not hold off the next one"
        );
    }

    /// The cpal engine fades a stopped source out for 250 ms. The new
    /// announcement must not wait for that (07.10.2026: ~¼ s late whenever
    /// two overlapped).
    #[test]
    fn a_new_announcement_starts_at_once_while_the_old_one_fades_out() {
        let levels = Levels::with_engine(LevelEngine {
            stop_delay: Duration::from_millis(250),
            ..LevelEngine::default()
        });
        assert!(levels
            .player
            .play_announcement("/run/first.wav", AnnouncementPriority::Maneuver)
            .unwrap());
        levels.take();

        let started = Instant::now();
        assert!(levels
            .player
            .play_announcement("/run/second.wav", AnnouncementPriority::Maneuver)
            .unwrap());
        let took = started.elapsed();
        assert!(
            took < Duration::from_millis(100),
            "waited for the fade: {took:?}"
        );
        let at_once = levels.take();
        assert!(
            at_once.iter().any(|(path, _)| path == "/run/second.wav"),
            "the new one plays at once: {at_once:?}"
        );
        assert!(
            !at_once.contains(&("/run/first.wav".to_string(), -1.0)),
            "the old one is still fading: {at_once:?}"
        );
        levels.take_until_stopped("/run/first.wav");
    }

    #[test]
    fn a_turn_instruction_cuts_an_information_short_but_not_the_other_way() {
        let levels = Levels::new();
        assert!(levels
            .player
            .play_announcement("/run/info.wav", AnnouncementPriority::Info)
            .unwrap());
        assert!(levels
            .player
            .play_announcement("/run/turn.wav", AnnouncementPriority::Maneuver)
            .unwrap());
        levels.take_until_stopped("/run/info.wav");

        assert!(
            !levels
                .player
                .play_announcement("/run/info2.wav", AnnouncementPriority::Info)
                .unwrap(),
            "an information does not interrupt a turn instruction"
        );
        assert!(
            !levels
                .finished
                .lock()
                .unwrap()
                .contains_key("/run/info2.wav"),
            "never started"
        );

        assert!(
            levels
                .player
                .play_announcement("/run/turn2.wav", AnnouncementPriority::Maneuver)
                .unwrap(),
            "a newer turn instruction replaces the older"
        );
        levels.take_until_stopped("/run/turn.wav");

        levels.finish("/run/turn2.wav");
        assert!(
            levels
                .player
                .play_announcement("/run/info3.wav", AnnouncementPriority::Info)
                .unwrap(),
            "once the turn instruction is over, an information plays"
        );
    }

    #[test]
    fn paused_music_stays_silent_under_an_announcement() {
        let levels = Levels::new();
        levels.player.execute("pause", "").unwrap();
        levels.take();
        levels
            .player
            .play_announcement("/run/a.wav", AnnouncementPriority::Maneuver)
            .unwrap();
        levels.player.follow_announcement();
        levels.finish("/run/a.wav");
        levels.player.follow_announcement();
        assert!(
            levels.take().iter().all(|(path, _)| path != &levels.track),
            "the paused track is never touched"
        );
    }

    #[test]
    fn an_announcement_plays_when_the_music_is_paused_or_stopped() {
        for command in ["pause", "stop"] {
            for music_under in [0.0, 0.3] {
                let levels = Levels::new();
                levels.player.execute(command, "").unwrap();
                levels.player.set_announcement_levels(AnnouncementLevels {
                    volume: 0.8,
                    music_under,
                });
                levels.take();
                assert!(
                    levels
                        .player
                        .play_announcement("/run/a.wav", AnnouncementPriority::Maneuver)
                        .unwrap(),
                    "{command}, music level {music_under}: announcement started"
                );
                assert_eq!(
                    levels.take(),
                    [("/run/a.wav".to_string(), 0.8)],
                    "{command}, music level {music_under}: announcement at its volume, track untouched"
                );
            }
        }
    }

    fn announce_at(levels: &Levels, music_under: f32) {
        levels.player.set_announcement_levels(AnnouncementLevels {
            volume: 1.0,
            music_under,
        });
        levels
            .player
            .play_announcement("/run/a.wav", AnnouncementPriority::Maneuver)
            .unwrap();
    }

    fn end_announcement(levels: &Levels) {
        levels.finish("/run/a.wav");
        levels.player.follow_announcement();
    }

    #[test]
    fn at_music_level_0_the_track_stands_still_for_the_announcement() {
        let levels = Levels::new();
        announce_at(&levels, 0.0);
        let held_at = levels.player.position_ms();
        std::thread::sleep(std::time::Duration::from_millis(150));
        levels.player.follow_announcement();
        assert_eq!(levels.player.position_ms(), held_at, "clock held");
        assert_eq!(levels.player.state(), "playing", "no pause shown");

        end_announcement(&levels);
        std::thread::sleep(std::time::Duration::from_millis(100));
        let after = levels.player.position_ms();
        assert!(
            (held_at + 80..held_at + 140).contains(&after),
            "goes on from where it stood: {held_at} -> {after}"
        );
        assert_eq!(
            levels.take().last(),
            Some(&(levels.track.clone(), 1.0)),
            "and is heard again"
        );
    }

    #[test]
    fn with_rear_speakers_an_announcement_is_heard_in_front_and_the_music_stays_full_behind() {
        let levels = Levels::with_rear_speakers();
        levels.player.set_announcement_levels(AnnouncementLevels {
            volume: 0.8,
            music_under: 0.25,
        });
        levels.take_speaker_levels();

        levels
            .player
            .play_announcement("/run/a.wav", AnnouncementPriority::Maneuver)
            .unwrap();
        assert_eq!(
            levels.take_speaker_levels(),
            [
                ("/run/a.wav".to_string(), 0.8, 0.0),
                (levels.track.clone(), 0.25, 1.0)
            ]
        );

        end_announcement(&levels);
        assert_eq!(
            levels.take_speaker_levels(),
            [(levels.track.clone(), 1.0, 1.0)]
        );
    }

    #[test]
    fn with_rear_speakers_the_track_plays_on_at_music_level_0() {
        let levels = Levels::with_rear_speakers();
        announce_at(&levels, 0.0);
        let before = levels.player.position_ms();
        std::thread::sleep(std::time::Duration::from_millis(150));
        assert!(
            levels.player.position_ms() >= before + 140,
            "the rear speakers still play it, so its clock runs"
        );
        end_announcement(&levels);
    }

    #[test]
    fn above_music_level_0_the_track_plays_on_under_the_announcement() {
        let levels = Levels::new();
        announce_at(&levels, 0.3);
        let before = levels.player.position_ms();
        std::thread::sleep(std::time::Duration::from_millis(150));
        assert!(levels.player.position_ms() >= before + 140, "clock runs");
        end_announcement(&levels);
    }

    #[test]
    fn a_track_paused_during_a_held_announcement_stays_paused() {
        let levels = Levels::new();
        announce_at(&levels, 0.0);
        levels.player.execute("pause", "").unwrap();
        let paused_at = levels.player.position_ms();
        end_announcement(&levels);
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert_eq!(levels.player.state(), "paused");
        assert_eq!(levels.player.position_ms(), paused_at, "not started again");
    }

    struct FakePlayback {
        finished: Arc<AtomicBool>,
    }

    impl Playback for FakePlayback {
        fn pause(&self) -> Result<()> {
            Ok(())
        }
        fn resume(&self) -> Result<()> {
            Ok(())
        }
        fn stop(self: Box<Self>) -> Result<()> {
            Ok(())
        }
        fn is_finished(&self) -> bool {
            self.finished.load(Ordering::Acquire)
        }
    }

    struct FakeAudioEngine {
        finished: Arc<AtomicBool>,
        /// Every start as (path, position in ms).
        starts: Arc<Mutex<Vec<(String, i64)>>>,
    }

    impl AudioEngine for FakeAudioEngine {
        fn start(&self, input_path: &str) -> Result<Box<dyn Playback>> {
            self.start_at(input_path, 0)
        }

        fn start_at(&self, input_path: &str, position_ms: i64) -> Result<Box<dyn Playback>> {
            self.starts
                .lock()
                .unwrap()
                .push((input_path.to_string(), position_ms));
            self.finished.store(false, Ordering::Release);
            Ok(Box::new(FakePlayback {
                finished: Arc::clone(&self.finished),
            }))
        }
    }

    /// Plays every path except those in `broken`, whose playbacks report at
    /// once that they could not be decoded (#358). Counts the starts.
    struct BrokenFilesEngine {
        broken: Vec<String>,
        starts: StartLog,
    }

    struct BrokenPlayback;

    impl Playback for BrokenPlayback {
        fn pause(&self) -> Result<()> {
            Ok(())
        }
        fn resume(&self) -> Result<()> {
            Ok(())
        }
        fn stop(self: Box<Self>) -> Result<()> {
            Ok(())
        }
        fn failure(&self) -> Option<String> {
            Some("ffmpeg could not decode the file (exit status: 1)".to_owned())
        }
    }

    impl AudioEngine for BrokenFilesEngine {
        fn start(&self, input_path: &str) -> Result<Box<dyn Playback>> {
            self.starts
                .lock()
                .unwrap()
                .push((input_path.to_string(), 0));
            if self.broken.iter().any(|path| path == input_path) {
                return Ok(Box::new(BrokenPlayback));
            }
            Ok(Box::new(FakePlayback {
                finished: Arc::new(AtomicBool::new(false)),
            }))
        }
    }

    /// A player with `paths` as a playlist under `repeat`, started.
    fn playing_with_broken(
        paths: &[&str],
        broken: &[&str],
        repeat: RepeatMode,
    ) -> (MediaPlayer, StartLog) {
        let starts = StartLog::default();
        let player = MediaPlayer::with_engine(Box::new(BrokenFilesEngine {
            broken: broken.iter().map(|path| path.to_string()).collect(),
            starts: Arc::clone(&starts),
        }));
        player.set_repeat_mode(repeat);
        let entries = paths
            .iter()
            .enumerate()
            .map(|(index, path)| (index as i64 + 1, path.to_string()))
            .collect();
        player
            .play_playlist(9, entries, Some(1), 0, "auto-play")
            .expect("playlist should start");
        (player, starts)
    }

    /// What the completion watcher does, until the player rests; at most
    /// `rounds` times, so a player that never rests fails the test.
    fn run_watcher(player: &MediaPlayer, rounds: usize) -> usize {
        for round in 0..rounds {
            match player.active_track_end() {
                Some(TrackEnd::Finished) => player.handle_track_finished(),
                Some(TrackEnd::Failed(reason)) => player.handle_track_failed(&reason),
                None => return round,
            }
        }
        rounds
    }

    /// Playbacks whose stop takes a while, like the cpal engine's 250 ms
    /// fade; counts those started and not stopped (#356).
    struct SlowStopEngine {
        alive: Arc<std::sync::atomic::AtomicUsize>,
    }

    struct SlowStopPlayback {
        alive: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl Playback for SlowStopPlayback {
        fn pause(&self) -> Result<()> {
            Ok(())
        }
        fn resume(&self) -> Result<()> {
            Ok(())
        }
        fn stop(self: Box<Self>) -> Result<()> {
            std::thread::sleep(Duration::from_millis(150));
            self.alive.fetch_sub(1, Ordering::SeqCst);
            Ok(())
        }
    }

    impl AudioEngine for SlowStopEngine {
        fn start(&self, _input_path: &str) -> Result<Box<dyn Playback>> {
            self.alive.fetch_add(1, Ordering::SeqCst);
            Ok(Box::new(SlowStopPlayback {
                alive: Arc::clone(&self.alive),
            }))
        }

        fn start_stream(
            &self,
            start: crate::audio_engine::StreamStart,
        ) -> Result<Box<dyn Playback>> {
            drop(start);
            self.alive.fetch_add(1, Ordering::SeqCst);
            Ok(Box::new(SlowStopPlayback {
                alive: Arc::clone(&self.alive),
            }))
        }
    }

    // A turn announcement running when the backend stops was dropped
    // without a stop: harmless, but a warning in every such shutdown
    // (carnine-pc 18.12.2026). The shutdown stops it like the music.
    #[test]
    fn the_shutdown_stops_a_running_announcement_too() {
        let alive = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let player = MediaPlayer::with_engine(Box::new(SlowStopEngine {
            alive: Arc::clone(&alive),
        }));
        player
            .play_playlist(5, vec![(1, "/music/1.mp3".into())], Some(1), 0, "auto-play")
            .unwrap();
        assert!(player
            .play_announcement(
                "/run/carnine/voice/speech-0.wav",
                AnnouncementPriority::Maneuver
            )
            .unwrap());
        assert_eq!(alive.load(Ordering::SeqCst), 2);

        player.shutdown().unwrap();
        assert_eq!(
            alive.load(Ordering::SeqCst),
            0,
            "music and announcement stopped"
        );
    }

    // The same for the phone's music playing when the backend stops.
    #[test]
    fn the_shutdown_stops_the_phone_playback_too() {
        let alive = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let player = MediaPlayer::with_engine(Box::new(SlowStopEngine {
            alive: Arc::clone(&alive),
        }));
        player
            .start_phone(phone_start(true), PHONE, "Pixel")
            .unwrap();
        assert_eq!(alive.load(Ordering::SeqCst), 1);

        player.shutdown().unwrap();
        assert_eq!(alive.load(Ordering::SeqCst), 0, "phone playback stopped");
    }

    // #356: a double tap on Next within the fade. Both calls used to start a
    // track, the second overwrote the first playback without stopping it,
    // and its mixer slot was gone for good.
    #[test]
    fn two_overlapping_next_commands_leave_one_playback() {
        let alive = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let player = MediaPlayer::with_engine(Box::new(SlowStopEngine {
            alive: Arc::clone(&alive),
        }));
        player
            .play_playlist(
                5,
                (1..=4)
                    .map(|index| (index, format!("/music/{index}.mp3")))
                    .collect(),
                Some(1),
                0,
                "auto-play",
            )
            .unwrap();

        std::thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| player.execute("next", "").unwrap());
            }
        });

        assert_eq!(alive.load(Ordering::SeqCst), 1, "one playback, none leaked");
        assert_eq!(player.media_path(), "/music/3.mp3", "each tap one track on");
    }

    // #356: the watcher saw the end of a track, then a command started the
    // next one before the end was handled. The old end must not skip the
    // track the command just started.
    #[test]
    fn a_track_end_seen_before_a_command_does_not_skip_its_track() {
        let (player, finished, _) = player_with_start_log();
        player
            .play_playlist(
                6,
                vec![
                    (1, "/music/1.mp3".to_string()),
                    (2, "/music/2.mp3".to_string()),
                    (3, "/music/3.mp3".to_string()),
                ],
                Some(1),
                0,
                "auto-play",
            )
            .unwrap();
        finished.store(true, Ordering::Release);
        let seen = player.active_track_end().expect("the watcher sees the end");

        player.execute("next", "").unwrap();
        player.handle_track_end(seen);

        assert_eq!(player.media_path(), "/music/2.mp3");
        assert_eq!(player.state(), "playing");
    }

    // #358: a file that cannot be decoded "finished" after zero samples and
    // was skipped without a word.
    #[test]
    fn a_track_that_cannot_be_played_is_reported_and_skipped() {
        let (player, _) = playing_with_broken(
            &["/music/gone.mp3", "/music/fine.mp3"],
            &["/music/gone.mp3"],
            RepeatMode::RepeatOff,
        );
        let mut events = player.subscribe_events();

        assert!(matches!(
            player.active_track_end(),
            Some(TrackEnd::Failed(_))
        ));
        run_watcher(&player, 5);

        let error = std::iter::from_fn(|| events.try_recv().ok())
            .find(|event| event.event == PlayerEventType::PlayerError as i32)
            .expect("the failure is reported");
        assert!(
            error.message.contains("/music/gone.mp3"),
            "{}",
            error.message
        );
        assert_eq!(player.media_path(), "/music/fine.mp3");
        assert_eq!(player.state(), "playing");
    }

    // #358: repeat-track on a broken file started ffmpeg again and again.
    #[test]
    fn repeat_track_on_a_broken_file_stops_after_one_try() {
        let (player, starts) = playing_with_broken(
            &["/music/gone.mp3"],
            &["/music/gone.mp3"],
            RepeatMode::RepeatTrack,
        );

        let rounds = run_watcher(&player, 20);

        assert!(rounds < 20, "the player must come to rest");
        assert_eq!(starts.lock().unwrap().len(), 1);
        assert_eq!(player.state(), "stopped");
    }

    // #358: repeat-queue over a playlist of only broken files (auto-play at
    // boot with the folder not mounted) looped for good.
    #[test]
    fn repeat_queue_of_broken_files_stops_after_one_round() {
        let paths = ["/music/a.mp3", "/music/b.mp3", "/music/c.mp3"];
        let (player, starts) = playing_with_broken(&paths, &paths, RepeatMode::RepeatQueue);

        let rounds = run_watcher(&player, 20);

        assert!(rounds < 20, "the player must come to rest");
        assert_eq!(starts.lock().unwrap().len(), 3, "each file tried once");
        assert_eq!(player.state(), "stopped");
        // A command starts counting anew: play tries again.
        player.execute("play", "").expect("play starts again");
        assert_eq!(player.state(), "playing");
    }

    // #358: one good track among broken ones keeps the queue going.
    #[test]
    fn a_track_that_plays_resets_the_count_of_failures() {
        let paths = ["/music/a.mp3", "/music/good.mp3", "/music/c.mp3"];
        let (player, starts) = playing_with_broken(
            &paths,
            &["/music/a.mp3", "/music/c.mp3"],
            RepeatMode::RepeatQueue,
        );

        run_watcher(&player, 5);
        assert_eq!(player.media_path(), "/music/good.mp3");
        // The good track plays to its end; the next round goes on.
        player.handle_track_finished();
        run_watcher(&player, 5);

        assert_eq!(player.media_path(), "/music/good.mp3");
        assert_eq!(player.state(), "playing");
        assert_eq!(starts.lock().unwrap().len(), 5);
    }

    /// A player whose active track's "finished" state can be toggled from
    /// the test, to deterministically simulate a natural track end without
    /// real audio/ffmpeg.
    fn player_with_finish_control() -> (MediaPlayer, Arc<AtomicBool>) {
        let (player, finished, _) = player_with_start_log();
        (player, finished)
    }

    type StartLog = Arc<Mutex<Vec<(String, i64)>>>;

    fn player_with_start_log() -> (MediaPlayer, Arc<AtomicBool>, StartLog) {
        let finished = Arc::new(AtomicBool::new(false));
        let starts = StartLog::default();
        let engine = FakeAudioEngine {
            finished: Arc::clone(&finished),
            starts: Arc::clone(&starts),
        };
        (MediaPlayer::with_engine(Box::new(engine)), finished, starts)
    }

    /// A two-track playlist playing its first track from `position_ms`.
    fn playing_at(position_ms: i64) -> (MediaPlayer, StartLog) {
        let (player, _, starts) = player_with_start_log();
        player
            .play_playlist(
                7,
                vec![
                    (11, "/music/first.mp3".to_string()),
                    (12, "/music/second.mp3".to_string()),
                ],
                Some(11),
                position_ms,
                "auto-play",
            )
            .expect("playlist should start");
        (player, starts)
    }

    fn last_start(starts: &StartLog) -> (String, i64) {
        starts.lock().unwrap().last().cloned().expect("a start")
    }

    /// A seek lands at the target plus the few milliseconds the track
    /// played between the start and the seek; exact on a quiet machine,
    /// some ms later when the tests run side by side.
    fn assert_lands_near(actual: i64, target: i64) {
        assert!(
            (target..target + 50).contains(&actual),
            "landed at {actual} ms, wanted {target} ms"
        );
    }

    /// Plays until `lost` is set; then resume fails and no output is
    /// reported, like a cpal engine whose stream was dropped (#59).
    struct LosingEngine {
        lost: Arc<AtomicBool>,
        starts: StartLog,
    }

    struct LosingPlayback {
        lost: Arc<AtomicBool>,
    }

    impl Playback for LosingPlayback {
        fn pause(&self) -> Result<()> {
            Ok(())
        }
        fn resume(&self) -> Result<()> {
            if self.lost.load(Ordering::SeqCst) {
                anyhow::bail!("cpal mixer thread is not available");
            }
            Ok(())
        }
        fn stop(self: Box<Self>) -> Result<()> {
            Ok(())
        }
    }

    impl AudioEngine for LosingEngine {
        fn start(&self, input_path: &str) -> Result<Box<dyn Playback>> {
            self.start_at(input_path, 0)
        }

        fn start_at(&self, input_path: &str, position_ms: i64) -> Result<Box<dyn Playback>> {
            // A start opens a new output, as the retrying engine does.
            self.lost.store(false, Ordering::SeqCst);
            self.starts
                .lock()
                .unwrap()
                .push((input_path.to_string(), position_ms));
            Ok(Box::new(LosingPlayback {
                lost: Arc::clone(&self.lost),
            }))
        }

        fn output_available(&self) -> bool {
            !self.lost.load(Ordering::SeqCst)
        }
    }

    #[test]
    fn a_lost_output_pauses_the_player_and_play_resumes_on_a_new_one() {
        use crate::carnine::AudioEventType;

        let lost = Arc::new(AtomicBool::new(false));
        let starts = StartLog::default();
        let player = MediaPlayer::with_engine(Box::new(LosingEngine {
            lost: Arc::clone(&lost),
            starts: Arc::clone(&starts),
        }));
        player
            .play_playlist(
                7,
                vec![(11, "/music/first.mp3".to_string())],
                Some(11),
                42_000,
                "auto-play",
            )
            .expect("playlist should start");
        player.execute("pause", "").expect("pause should work");
        player.execute("play", "").expect("resume should work");
        let mut audio_events = player.audio_event_sender().subscribe();
        assert!(!player.handle_output_lost(), "nothing lost yet");

        lost.store(true, Ordering::SeqCst);

        assert!(player.handle_output_lost());
        assert_eq!(player.state(), "paused");
        let frozen = player.position_ms();
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert_eq!(player.position_ms(), frozen, "the position must stop");
        assert_eq!(
            audio_events.try_recv().expect("the lost output").event,
            AudioEventType::AudioOutputUnavailable as i32
        );

        player
            .execute("play", "")
            .expect("play resumes on a new output");

        assert_eq!(player.state(), "playing");
        assert_eq!(
            last_start(&starts),
            ("/music/first.mp3".to_string(), frozen)
        );
        // The new output ends the UI's hint (#56).
        let back: Vec<i32> = std::iter::from_fn(|| audio_events.try_recv().ok())
            .map(|event| event.event)
            .collect();
        assert!(back.contains(&(AudioEventType::AudioOutputAvailable as i32)));
    }

    #[test]
    fn seek_forward_restarts_the_track_further_on() {
        let (player, starts) = playing_at(10_000);
        let mut events = player.subscribe_events();

        player.execute("seek", "30000").expect("seek should work");

        let (path, landed) = last_start(&starts);
        assert_eq!(path, "/music/first.mp3");
        assert_lands_near(landed, 40_000);
        assert_eq!(player.state(), "playing");
        assert_eq!(player.position_ms() / 1000, 40);
        let event = events.try_recv().expect("the new position is published");
        assert_eq!(event.event, PlayerEventType::PlayerPositionChanged as i32);
        assert_eq!(event.state.expect("state").position_ms / 1000, 40);
    }

    #[test]
    fn seek_back_keeps_the_queue_and_stops_at_the_start() {
        let (player, starts) = playing_at(40_000);
        player.execute("seek", "-30000").expect("seek should work");
        assert_lands_near(last_start(&starts).1, 10_000);

        player.execute("seek", "-30000").expect("seek should work");

        assert_eq!(last_start(&starts).1, 0, "below the start it stops at 0");
        assert_eq!(player.playlist_entry_id(), Some(11), "still the same entry");
        assert_eq!(player.playlist_id(), Some(7));
        player.execute("next", "").expect("the queue is intact");
        assert_eq!(last_start(&starts).0, "/music/second.mp3");
    }

    #[test]
    fn seek_past_the_end_stops_at_the_known_duration() {
        let (player, starts) = playing_at(150_000);
        player.set_duration_lookup(Box::new(|_| Some(175_000)));

        player.execute("seek", "30000").expect("seek should work");

        assert_eq!(
            last_start(&starts).1,
            175_000,
            "at the end, so the track finishes and repeat/shuffle decide what follows"
        );
    }

    #[test]
    fn seek_without_a_known_duration_leaves_the_end_to_the_decoder() {
        let (player, starts) = playing_at(150_000);

        player.execute("seek", "30000").expect("seek should work");

        assert_eq!(last_start(&starts).1, 180_000);
    }

    #[test]
    fn seek_while_paused_moves_the_position_and_stays_paused() {
        let (player, starts) = playing_at(10_000);
        player.execute("pause", "").expect("playback should pause");
        let starts_before = starts.lock().unwrap().len();

        player.execute("seek", "30000").expect("seek should work");

        assert_eq!(player.state(), "paused");
        assert_eq!(player.position_ms() / 1000, 40);
        assert_eq!(
            starts.lock().unwrap().len(),
            starts_before,
            "nothing starts"
        );
        player.execute("play", "").expect("play should resume");
        assert_eq!(
            last_start(&starts).1 / 1000,
            40,
            "resumes at the new position"
        );
    }

    #[test]
    fn seek_in_a_playlist_restored_paused_moves_its_resume_position() {
        let (player, _, starts) = player_with_start_log();
        player
            .play_playlist(
                7,
                vec![(11, "/music/first.mp3".to_string())],
                Some(11),
                5_000,
                "restore_paused",
            )
            .expect("playlist should load");

        player.execute("seek", "30000").expect("seek should work");
        player.execute("play", "").expect("play should start");

        assert_eq!(
            last_start(&starts),
            ("/music/first.mp3".to_string(), 35_000)
        );
    }

    #[test]
    fn seek_without_playback_fails_cleanly() {
        let player = player();
        let error = player
            .execute("seek", "30000")
            .expect_err("nothing to seek in");
        assert!(error.to_string().contains("no active playback"));

        let (player, _) = playing_at(0);
        player.execute("stop", "").expect("stop should work");
        assert!(player.execute("seek", "30000").is_err());
        assert!(player.execute("seek", "thirty").is_err());
    }

    #[test]
    fn restores_saved_playlist_entry_and_position_without_starting_audio() {
        let player = player();

        player
            .play_playlist(
                7,
                vec![
                    (11, "/music/first.mp3".to_string()),
                    (12, "/music/last.mp3".to_string()),
                ],
                Some(12),
                12_345,
                "restore_paused",
            )
            .expect("playlist should load");

        assert_eq!(player.playlist_id(), Some(7));
        assert_eq!(player.playlist_entry_id(), Some(12));
        assert_eq!(player.position_ms(), 12_345);
        assert_eq!(player.state(), "paused");
        assert_eq!(player.media_path(), "/music/last.mp3");
    }

    #[test]
    fn start_last_title_resets_saved_position() {
        let player = player();

        player
            .play_playlist(
                7,
                vec![(11, "/music/first.mp3".to_string())],
                Some(11),
                12_345,
                "start-last-title",
            )
            .expect("playlist should load");

        assert_eq!(player.position_ms(), 0);
        assert_eq!(player.state(), "paused");
    }

    #[test]
    fn position_event_uses_the_live_player_state() {
        let player = player();

        let event = player.position_event();

        assert_eq!(event.event, PlayerEventType::PlayerPositionChanged as i32);
        assert_eq!(
            event.state.expect("position state should exist").status,
            "stopped"
        );
        assert_eq!(event.message, "playback position updated");
    }

    #[test]
    fn the_shutdown_stop_preserves_the_resume_position() {
        let player = player();
        *player
            .position_ms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = 12_345;

        player.shutdown().expect("playback should stop");

        assert_eq!(player.position_ms(), 12_345);
    }

    // #251: after Stop the UI's play button sends Play only while it knows a
    // track; Stop used to drop it, and the button did nothing.
    #[test]
    fn play_after_stop_starts_the_same_track_from_the_beginning() {
        let (player, starts) = playing_at(42_000);
        assert_eq!(
            last_start(&starts),
            ("/music/first.mp3".to_string(), 42_000)
        );

        player.execute("stop", "").expect("playback stops");
        assert_eq!(player.state(), "stopped");
        assert_eq!(
            player.media_path(),
            "/music/first.mp3",
            "Stop keeps the track"
        );
        assert_eq!(player.position_ms(), 0, "Stop rewinds");
        assert_eq!(player.playlist_id(), Some(7), "and the queue");

        player.execute("play", "").expect("Play starts it again");
        assert_eq!(player.state(), "playing");
        assert_eq!(last_start(&starts), ("/music/first.mp3".to_string(), 0));
    }

    #[test]
    fn play_without_any_track_says_there_is_nothing_to_play() {
        let player = player();
        let error = player.execute("play", "").expect_err("nothing to play");
        assert!(
            error.to_string().contains("nothing to play"),
            "a message the UI can show: {error}"
        );
        assert_eq!(player.state(), "stopped");
    }

    #[test]
    fn play_with_a_path_replaces_a_paused_playlist_track() {
        let folder = std::env::temp_dir().join(format!("carnine-play-path-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("test folder should be created");
        let loose = folder.join("loose.flac");
        std::fs::write(&loose, b"test").expect("test file should be written");
        let loose = loose.to_string_lossy().to_string();

        let player = player();
        player
            .play_playlist(
                7,
                vec![
                    (11, "/music/first.mp3".to_string()),
                    (12, "/music/second.mp3".to_string()),
                ],
                Some(11),
                5_000,
                "auto-play",
            )
            .expect("playlist should start");
        player.execute("pause", "").expect("playback should pause");

        player
            .execute("play", &loose)
            .expect("a path should start that file");

        assert_eq!(player.media_path(), loose);
        assert_eq!(player.state(), "playing");
        assert_eq!(player.position_ms() / 1000, 0);
        assert_eq!(player.playlist_id(), None);
        assert_eq!(player.playlist_entry_id(), None);
        assert!(
            player.execute("next", "").is_err(),
            "a queue of one has no next"
        );

        // Without a path, play resumes what is loaded.
        player.execute("pause", "").expect("playback should pause");
        player.execute("play", "").expect("resume should work");
        assert_eq!(player.media_path(), loose);
        assert_eq!(player.state(), "playing");

        // A missing file leaves the current track playing.
        assert!(player.execute("play", "/does/not/exist.mp3").is_err());
        assert_eq!(player.media_path(), loose);
        assert_eq!(player.state(), "playing");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn player_state_reports_the_duration_once_looked_up_per_track() {
        use std::sync::atomic::AtomicUsize;

        let player = player();
        assert_eq!(player.player_state().duration_ms, 0, "nothing loaded yet");

        let lookups = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&lookups);
        player.set_duration_lookup(Box::new(move |path| {
            counter.fetch_add(1, Ordering::Relaxed);
            match path {
                "/music/first.mp3" => Some(175_000),
                _ => None,
            }
        }));
        player
            .play_playlist(
                7,
                vec![
                    (11, "/music/first.mp3".to_string()),
                    (12, "/music/second.mp3".to_string()),
                ],
                Some(11),
                0,
                "restore_paused",
            )
            .expect("playlist should load");

        assert_eq!(player.player_state().duration_ms, 175_000);
        assert_eq!(
            player.position_event().state.expect("state").duration_ms,
            175_000
        );
        assert_eq!(lookups.load(Ordering::Relaxed), 1, "one lookup per track");

        player
            .execute("play", "")
            .expect("loaded track should start");
        player
            .execute("queue-entry", "1")
            .expect("second track should start");
        assert_eq!(
            player.player_state().duration_ms,
            0,
            "unknown to the library"
        );
        assert_eq!(lookups.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn auto_advance_moves_to_next_track_when_current_finishes() {
        let (player, finished) = player_with_finish_control();
        player
            .play_playlist(
                1,
                vec![
                    (11, "/music/a.mp3".to_string()),
                    (12, "/music/b.mp3".to_string()),
                ],
                Some(11),
                0,
                "auto-play",
            )
            .expect("playlist should start");
        assert_eq!(player.media_path(), "/music/a.mp3");

        finished.store(true, Ordering::Release);
        player.handle_track_finished();

        assert_eq!(player.media_path(), "/music/b.mp3");
        assert_eq!(player.state(), "playing");
    }

    #[test]
    fn auto_advance_stops_and_publishes_queue_finished_at_end_with_repeat_off() {
        let (player, finished) = player_with_finish_control();
        let mut events = player.subscribe_events();
        player
            .play_playlist(
                1,
                vec![(11, "/music/a.mp3".to_string())],
                Some(11),
                0,
                "auto-play",
            )
            .expect("playlist should start");

        finished.store(true, Ordering::Release);
        player.handle_track_finished();

        assert_eq!(player.state(), "stopped");
        let mut saw_queue_finished = false;
        while let Ok(event) = events.try_recv() {
            saw_queue_finished |= event.event == PlayerEventType::PlayerQueueFinished as i32;
        }
        assert!(saw_queue_finished);
    }

    #[test]
    fn repeat_queue_wraps_to_first_track_when_auto_advancing_past_the_end() {
        let (player, finished) = player_with_finish_control();
        player
            .play_playlist(
                1,
                vec![
                    (11, "/music/a.mp3".to_string()),
                    (12, "/music/b.mp3".to_string()),
                ],
                Some(12),
                0,
                "auto-play",
            )
            .expect("playlist should start");
        player.set_repeat_mode(RepeatMode::RepeatQueue);

        finished.store(true, Ordering::Release);
        player.handle_track_finished();

        assert_eq!(player.media_path(), "/music/a.mp3");
        assert_eq!(player.state(), "playing");
    }

    #[test]
    fn repeat_track_replays_the_same_track_when_it_finishes() {
        let (player, finished) = player_with_finish_control();
        player
            .play_playlist(
                1,
                vec![(11, "/music/a.mp3".to_string())],
                Some(11),
                0,
                "auto-play",
            )
            .expect("playlist should start");
        player.set_repeat_mode(RepeatMode::RepeatTrack);

        finished.store(true, Ordering::Release);
        player.handle_track_finished();

        assert_eq!(player.media_path(), "/music/a.mp3");
        assert_eq!(player.state(), "playing");
    }

    #[test]
    fn shuffle_visits_every_track_exactly_once_before_a_track_repeats() {
        let (player, finished) = player_with_finish_control();
        player
            .play_playlist(
                1,
                vec![
                    (11, "a".to_string()),
                    (12, "b".to_string()),
                    (13, "c".to_string()),
                ],
                Some(11),
                0,
                "auto-play",
            )
            .expect("playlist should start");
        player.set_shuffle_mode(true);
        player.set_repeat_mode(RepeatMode::RepeatQueue);

        let mut visited = vec![player.media_path()];
        for _ in 0..2 {
            finished.store(true, Ordering::Release);
            player.handle_track_finished();
            visited.push(player.media_path());
        }
        let mut sorted = visited.clone();
        sorted.sort();
        assert_eq!(sorted, ["a", "b", "c"]);

        // The bag refills once exhausted instead of erroring out.
        finished.store(true, Ordering::Release);
        player.handle_track_finished();
        assert!(["a", "b", "c"].contains(&player.media_path().as_str()));
    }

    #[test]
    fn manual_next_wraps_with_repeat_queue_but_errors_with_repeat_off() {
        let (player, _finished) = player_with_finish_control();
        player
            .play_playlist(
                1,
                vec![
                    (11, "/music/a.mp3".to_string()),
                    (12, "/music/b.mp3".to_string()),
                ],
                Some(12),
                0,
                "auto-play",
            )
            .expect("playlist should start");

        assert!(player.execute("next", "").is_err());

        player.set_repeat_mode(RepeatMode::RepeatQueue);
        player
            .execute("next", "")
            .expect("next should wrap to the first track");
        assert_eq!(player.media_path(), "/music/a.mp3");

        player
            .execute("previous", "")
            .expect("previous should wrap to the last track with repeat=queue");
        assert_eq!(player.media_path(), "/music/b.mp3");
    }

    /// Playlist 7 with `tracks` entries 11, 12, ... on /music/t0.mp3, ...,
    /// loaded at entry `at` - playing for auto-play, paused for restore_paused.
    fn playlist_at(tracks: i64, at: i64, resume_mode: &str) -> (MediaPlayer, StartLog) {
        let (player, _, starts) = player_with_start_log();
        player
            .play_playlist(
                7,
                (0..tracks)
                    .map(|track| (11 + track, format!("/music/t{track}.mp3")))
                    .collect(),
                Some(at),
                0,
                resume_mode,
            )
            .expect("playlist should load");
        (player, starts)
    }

    #[test]
    fn deleting_the_loaded_playlist_keeps_the_current_track_as_a_loose_one() {
        let (player, starts) = playlist_at(3, 12, "auto-play");
        let mut events = player.subscribe_events();

        player.forget_playlist(8);
        assert_eq!(
            player.playlist_id(),
            Some(7),
            "another playlist was deleted"
        );

        player.forget_playlist(7);
        assert_eq!(player.playlist_id(), None);
        assert_eq!(player.playlist_entry_id(), None);
        assert_eq!(player.loose_track_path().as_deref(), Some("/music/t1.mp3"));
        assert_eq!(player.state(), "playing");
        assert_eq!(starts.lock().unwrap().len(), 1, "the music goes on");
        assert!(
            player.execute("next", "").is_err(),
            "what came after went with the playlist"
        );
        let event = events.try_recv().expect("the change is published");
        assert_eq!(event.state.unwrap().playlist_id, 0);
    }

    #[test]
    fn removing_another_entry_keeps_the_current_track_and_its_neighbours() {
        let (player, starts) = playlist_at(4, 13, "auto-play");

        player.remove_playlist_entry(11).expect("an earlier entry");
        assert_eq!(player.playlist_entry_id(), Some(13));
        assert_eq!(player.media_path(), "/music/t2.mp3");
        player.remove_playlist_entry(99).expect("not in the queue");
        assert_eq!(starts.lock().unwrap().len(), 1, "nothing restarted");

        player
            .execute("queue-entry", "0")
            .expect("indexes follow the playlist");
        assert_eq!(last_start(&starts).0, "/music/t1.mp3");
        player.remove_playlist_entry(13).expect("a later entry");
        player.execute("next", "").expect("t3 follows now");
        assert_eq!(last_start(&starts).0, "/music/t3.mp3");
        assert_eq!(player.playlist_entry_id(), Some(14));
    }

    #[test]
    fn removing_the_playing_track_goes_on_with_the_following_one() {
        let (player, starts) = playlist_at(3, 12, "auto-play");

        player.remove_playlist_entry(12).expect("the current entry");

        assert_eq!(last_start(&starts), ("/music/t2.mp3".to_string(), 0));
        assert_eq!(player.state(), "playing");
        assert_eq!(player.playlist_entry_id(), Some(13));
        assert_eq!(player.playlist_id(), Some(7));
    }

    #[test]
    fn removing_the_paused_track_shows_the_following_one_paused() {
        let (player, starts) = playlist_at(3, 11, "restore_paused");

        player.remove_playlist_entry(11).expect("the current entry");

        assert!(starts.lock().unwrap().is_empty(), "nothing starts to play");
        assert_eq!(player.state(), "paused");
        assert_eq!(player.media_path(), "/music/t1.mp3");
        assert_eq!(player.position_ms(), 0);
        assert_eq!(player.playlist_entry_id(), Some(12));
    }

    #[test]
    fn removing_the_last_playing_track_stops_unless_the_queue_repeats() {
        let (player, _) = playlist_at(3, 13, "auto-play");
        player.remove_playlist_entry(13).expect("the current entry");
        assert_eq!(player.state(), "stopped");
        assert_eq!(player.playlist_entry_id(), None);
        assert_eq!(player.media_path(), "");
        assert_eq!(player.playlist_id(), Some(7), "the playlist stays loaded");

        let (player, starts) = playlist_at(3, 13, "auto-play");
        player.set_repeat_mode(RepeatMode::RepeatQueue);
        player.remove_playlist_entry(13).expect("the current entry");
        assert_eq!(last_start(&starts).0, "/music/t0.mp3");
        assert_eq!(player.state(), "playing");
    }

    #[test]
    fn removing_the_only_track_stops_the_player() {
        let (player, _) = playlist_at(1, 11, "auto-play");
        player.remove_playlist_entry(11).expect("the current entry");
        assert_eq!(player.state(), "stopped");
        assert_eq!(player.playlist_entry_id(), None);
        assert!(player.execute("next", "").is_err());
    }

    #[test]
    fn removing_the_playing_track_while_shuffling_takes_the_shuffled_next() {
        let (player, starts) = playlist_at(5, 11, "auto-play");
        player.set_shuffle_mode(true);
        let order = player.shuffle_order.lock().unwrap().clone();
        assert_eq!(order[0], 0, "the current track leads the order");
        let path = |index: usize| format!("/music/t{index}.mp3");

        player.remove_playlist_entry(11).expect("the current entry");

        assert_eq!(last_start(&starts).0, path(order[1]));
        player.execute("next", "").expect("the round goes on");
        assert_eq!(last_start(&starts).0, path(order[2]));
        player.execute("next", "").expect("the round goes on");
        player.execute("next", "").expect("the round goes on");
        assert_eq!(last_start(&starts).0, path(order[4]));
        assert!(
            player.execute("next", "").is_err(),
            "four tracks left, all played once"
        );
    }

    /// The index of `path` ("/music/t3.mp3" → 3) in a playlist of
    /// [`playlist_at`].
    fn track_of(path: &str) -> usize {
        path.trim_start_matches("/music/t")
            .trim_end_matches(".mp3")
            .parse()
            .expect("a track of playlist_at")
    }

    /// Removing a track the shuffle round already played keeps the round
    /// where it is: the same tracks follow, none twice.
    #[test]
    fn removing_an_already_played_track_while_shuffling_keeps_the_round() {
        let (player, starts) = playlist_at(5, 11, "auto-play");
        player.set_shuffle_mode(true);
        let order = player.shuffle_order.lock().unwrap().clone();
        let path = |index: usize| format!("/music/t{index}.mp3");
        player.execute("next", "").expect("the round goes on");
        player.execute("next", "").expect("the round goes on");
        assert_eq!(last_start(&starts).0, path(order[2]));

        // order[0] is the track the round began with, played before.
        player
            .remove_playlist_entry(11 + order[0] as i64)
            .expect("an earlier entry");

        assert_eq!(player.media_path(), path(order[2]), "the track plays on");
        player.execute("next", "").expect("the round goes on");
        assert_eq!(last_start(&starts).0, path(order[3]));
        player.execute("next", "").expect("the round goes on");
        assert_eq!(last_start(&starts).0, path(order[4]));
        assert!(
            player.execute("next", "").is_err(),
            "every track of the round played once"
        );
    }

    /// The last track of a shuffle round removed while it plays: the player
    /// stops, unless the queue repeats - then a new round starts.
    #[test]
    fn removing_the_last_shuffled_track_stops_unless_the_queue_repeats() {
        for repeat in [false, true] {
            let (player, starts) = playlist_at(3, 11, "auto-play");
            player.set_shuffle_mode(true);
            if repeat {
                player.set_repeat_mode(RepeatMode::RepeatQueue);
            }
            player.execute("next", "").expect("the round goes on");
            player.execute("next", "").expect("the round goes on");
            let last = track_of(&player.media_path());
            let started = starts.lock().unwrap().len();

            player
                .remove_playlist_entry(11 + last as i64)
                .expect("the current entry");

            if repeat {
                assert_eq!(player.state(), "playing");
                assert_eq!(starts.lock().unwrap().len(), started + 1);
                assert_ne!(
                    track_of(&player.media_path()),
                    last,
                    "the removed track is gone"
                );
                assert_eq!(player.shuffle_order.lock().unwrap().len(), 2);
            } else {
                assert_eq!(player.state(), "stopped");
                assert_eq!(player.media_path(), "");
                assert_eq!(starts.lock().unwrap().len(), started);
            }
        }
    }

    #[test]
    fn removing_the_only_track_while_shuffling_stops_the_player() {
        let (player, _) = playlist_at(1, 11, "auto-play");
        player.set_shuffle_mode(true);
        player.set_repeat_mode(RepeatMode::RepeatQueue);

        player.remove_playlist_entry(11).expect("the current entry");

        assert_eq!(player.state(), "stopped");
        assert_eq!(player.playlist_entry_id(), None);
    }

    /// At the first track of a shuffle round there is nothing before it.
    #[test]
    fn previous_at_the_start_of_a_shuffle_round_has_no_track() {
        let (player, starts) = playlist_at(3, 11, "auto-play");
        player.set_shuffle_mode(true);

        let error = player
            .execute("previous", "")
            .expect_err("nothing before the first track of the round");

        assert!(error.to_string().contains("no adjacent track"), "{error}");
        assert_eq!(starts.lock().unwrap().len(), 1, "nothing restarted");
        assert_eq!(player.media_path(), "/music/t0.mp3");
    }

    #[test]
    fn a_queue_entry_that_is_not_a_number_is_refused() {
        let (player, starts) = playlist_at(3, 11, "auto-play");

        let error = player
            .execute("queue-entry", "zwei")
            .expect_err("not an index");

        assert!(error.to_string().contains("invalid queue index: zwei"));
        assert_eq!(starts.lock().unwrap().len(), 1);
    }

    /// A file of its own in the temp directory, removed when dropped.
    struct TempTrack(std::path::PathBuf);

    impl TempTrack {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("carnine-restore-{name}-{}.mp3", std::process::id()));
            std::fs::write(&path, b"not really audio").expect("track should be writable");
            Self(path)
        }

        fn path(&self) -> &str {
            self.0.to_str().expect("temp paths are UTF-8")
        }
    }

    impl Drop for TempTrack {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn restoring_with_an_unknown_resume_mode_is_refused() {
        let track = TempTrack::new("unknown-mode");
        let (player, _, starts) = player_with_start_log();

        let error = player
            .restore_path(track.path(), 5_000, "shuffle")
            .expect_err("an unknown mode");

        assert!(error
            .to_string()
            .contains("unsupported resume mode: shuffle"));
        assert_eq!(player.media_path(), "");
        assert!(starts.lock().unwrap().is_empty());
    }

    /// The last loose track comes back as a queue of one: paused where it
    /// stopped, paused at its start for start-last-title, playing from
    /// where it stopped for auto-play.
    #[test]
    fn a_restored_track_comes_back_as_the_resume_mode_says() {
        let track = TempTrack::new("modes");
        for (mode, position, state, started) in [
            ("restore_paused", 5_000, "paused", None),
            ("start-last-title", 0, "paused", None),
            ("auto-play", 5_000, "playing", Some(5_000)),
        ] {
            let (player, _, starts) = player_with_start_log();

            let message = player
                .restore_path(track.path(), 5_000, mode)
                .expect("the track should load");

            assert_eq!(message, "track loaded");
            assert_eq!(player.media_path(), track.path(), "{mode}");
            assert_eq!(player.position_ms(), position, "{mode}");
            assert_eq!(player.state(), state, "{mode}");
            assert_eq!(player.playlist_id(), None, "{mode}");
            assert_eq!(
                starts.lock().unwrap().last().map(|start| start.1),
                started,
                "{mode}"
            );
        }
    }

    /// With shuffle on, the restored track is the whole new round.
    #[test]
    fn a_track_restored_while_shuffling_is_its_own_round() {
        let track = TempTrack::new("shuffle");
        let (player, starts) = playlist_at(4, 12, "auto-play");
        player.set_shuffle_mode(true);

        player
            .restore_path(track.path(), 0, "restore_paused")
            .expect("the track should load");

        assert_eq!(*player.shuffle_order.lock().unwrap(), vec![0]);
        assert!(player.execute("next", "").is_err(), "nothing follows");
        assert_eq!(starts.lock().unwrap().len(), 1, "nothing new started");
    }

    /// An engine whose starts and stops can be made to fail from the test.
    #[derive(Default)]
    struct FailingEngine {
        fail_start: Arc<AtomicBool>,
        fail_stop: Arc<AtomicBool>,
        finished: Arc<AtomicBool>,
        starts: StartLog,
    }

    struct FailingPlayback {
        fail_stop: Arc<AtomicBool>,
        finished: Arc<AtomicBool>,
    }

    impl Playback for FailingPlayback {
        fn pause(&self) -> Result<()> {
            Ok(())
        }
        fn resume(&self) -> Result<()> {
            Ok(())
        }
        fn stop(self: Box<Self>) -> Result<()> {
            if self.fail_stop.load(Ordering::SeqCst) {
                anyhow::bail!("the output would not stop");
            }
            Ok(())
        }
        fn is_finished(&self) -> bool {
            self.finished.load(Ordering::SeqCst)
        }
    }

    impl AudioEngine for FailingEngine {
        fn start(&self, input_path: &str) -> Result<Box<dyn Playback>> {
            self.start_at(input_path, 0)
        }

        fn start_at(&self, input_path: &str, position_ms: i64) -> Result<Box<dyn Playback>> {
            if self.fail_start.load(Ordering::SeqCst) {
                anyhow::bail!("no output device");
            }
            self.starts
                .lock()
                .unwrap()
                .push((input_path.to_string(), position_ms));
            self.finished.store(false, Ordering::SeqCst);
            Ok(Box::new(FailingPlayback {
                fail_stop: Arc::clone(&self.fail_stop),
                finished: Arc::clone(&self.finished),
            }))
        }
    }

    /// A two-track playlist playing its first track on a [`FailingEngine`];
    /// returns the switches (fail start, fail stop) and the start log.
    fn playing_on_failing_engine() -> (MediaPlayer, Arc<AtomicBool>, Arc<AtomicBool>, StartLog) {
        let engine = FailingEngine::default();
        let (fail_start, fail_stop, starts) = (
            Arc::clone(&engine.fail_start),
            Arc::clone(&engine.fail_stop),
            Arc::clone(&engine.starts),
        );
        let player = MediaPlayer::with_engine(Box::new(engine));
        player
            .play_playlist(
                7,
                vec![
                    (11, "/music/first.mp3".to_string()),
                    (12, "/music/second.mp3".to_string()),
                ],
                Some(11),
                10_000,
                "auto-play",
            )
            .expect("playlist should start");
        (player, fail_start, fail_stop, starts)
    }

    /// A seek that cannot start the track again leaves it paused at the
    /// target, so Play tries again from there.
    #[test]
    fn a_seek_that_cannot_restart_leaves_the_track_paused_at_the_target() {
        let (player, fail_start, _, _) = playing_on_failing_engine();
        fail_start.store(true, Ordering::SeqCst);

        let error = player.seek(5_000).expect_err("the restart fails");

        assert!(error.to_string().contains("no output device"), "{error}");
        assert_eq!(player.state(), "paused");
        assert_lands_near(player.position_ms(), 15_000);
    }

    fn player_errors(events: &mut tokio::sync::broadcast::Receiver<PlayerEvent>) -> Vec<String> {
        std::iter::from_fn(|| events.try_recv().ok())
            .filter(|event| event.event == PlayerEventType::PlayerError as i32)
            .map(|event| event.message)
            .collect()
    }

    /// A finished track whose output does not stop: the error is published
    /// and the next track is not started over it.
    #[test]
    fn a_finished_track_that_does_not_stop_reports_the_error() {
        let (player, _, fail_stop, starts) = playing_on_failing_engine();
        let mut events = player.subscribe_events();
        fail_stop.store(true, Ordering::SeqCst);

        player.handle_track_finished();

        assert_eq!(
            player_errors(&mut events),
            ["the output would not stop".to_string()]
        );
        assert_eq!(starts.lock().unwrap().len(), 1, "the next did not start");
        assert_eq!(player.media_path(), "/music/first.mp3");
    }

    /// A finished track whose follower cannot start: the error is published.
    #[test]
    fn a_follower_that_cannot_start_reports_the_error() {
        let (player, fail_start, _, starts) = playing_on_failing_engine();
        let mut events = player.subscribe_events();
        fail_start.store(true, Ordering::SeqCst);

        player.handle_track_finished();

        assert_eq!(player_errors(&mut events), ["no output device".to_string()]);
        assert_eq!(starts.lock().unwrap().len(), 1);
    }
}
