use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use tracing::{debug, error, info, warn};

use crate::audio_engine::{AudioEngine, Playback, StreamSource, StreamStart};
use crate::audio_mixer::{AudioMixer, SourceId, CHANNELS, SURROUND_CHANNELS};
use crate::audio_source::ExternalPcmSource;

const FADE_MILLISECONDS: u32 = 250;
const SOURCE_BUFFER_FRAMES: usize = 44_100 * 2;
const SOURCE_START_TIMEOUT: Duration = Duration::from_secs(2);

enum MixerCommand {
    Add {
        consumer: ringbuf::HeapCons<f32>,
        reply: mpsc::SyncSender<Result<SourceId>>,
        cancelled: Arc<AtomicBool>,
    },
    SetLevels {
        source_id: SourceId,
        front: f32,
        rear: f32,
    },
    Remove {
        source_id: SourceId,
    },
}

/// The output stream, taken out and dropped once it failed (#59).
type StreamSlot = Arc<Mutex<Option<cpal::Stream>>>;

/// Remembers that the output stream failed.
///
/// After an xrun (e.g. the process was stopped, HDMI dropped out) cpal's ALSA
/// worker reports `POLLERR` to the error callback in a tight loop. Logging
/// each call filled 12-15 GB of log within the hour and kept a core busy,
/// and the stream never played again (#59). Only the first error is logged;
/// the stream is then dropped and the engine reports no output, so the
/// retrying engine opens a new one on the next start.
#[derive(Debug, Default)]
pub(crate) struct StreamFault {
    broken: AtomicBool,
    errors: AtomicU64,
}

impl StreamFault {
    /// Counts an error; true only for the first one.
    pub(crate) fn record(&self) -> bool {
        self.errors.fetch_add(1, Ordering::Relaxed);
        !self.broken.swap(true, Ordering::AcqRel)
    }

    pub(crate) fn is_broken(&self) -> bool {
        self.broken.load(Ordering::Acquire)
    }

    pub(crate) fn errors(&self) -> u64 {
        self.errors.load(Ordering::Relaxed)
    }
}

#[derive(Clone)]
pub struct CpalAudioEngine {
    command_sender: Sender<MixerCommand>,
    stream: StreamSlot,
    fault: Arc<StreamFault>,
    sample_rate: u32,
    rear_speakers: bool,
}

impl CpalAudioEngine {
    /// Opens the output device with `channels`, or with its own default
    /// configuration when none is given: the card of `[audio] output_card`
    /// (#48, in `ALSA_PCM_CARD` since `main`) by its own name, else ALSA's
    /// `default`.
    pub fn new(channels: Option<u16>, rear_level: f32) -> Result<Self> {
        let host = cpal::default_host();
        let device = output_device(&host)?;
        let supported = match channels {
            None => default_output_config(&device)?,
            Some(wanted) => output_config_with_channels(&device, wanted)?,
        };
        let sample_rate = supported.sample_rate();
        let channels = supported.channels() as usize;
        let mut config = supported.config();
        config.buffer_size =
            buffer_size_for(sample_rate, period_milliseconds(), supported.buffer_size());
        let buffer_size = config.buffer_size;
        let (command_sender, command_receiver) = mpsc::channel();
        let mixer = AudioMixer::new(sample_rate, FADE_MILLISECONDS);
        let slot: StreamSlot = Arc::new(Mutex::new(None));
        let fault = Arc::new(StreamFault::default());
        let stream = build_stream(
            &device,
            config,
            supported.sample_format(),
            OutputLayout {
                channels,
                rear_level: rear_level.clamp(0.0, 1.0),
            },
            mixer,
            command_receiver,
            stream_error_handler(Arc::clone(&fault), Arc::clone(&slot)),
        )?;
        stream
            .play()
            .context("failed to start cpal output stream")?;
        info!(
            sample_rate,
            channels,
            sample_format = ?supported.sample_format(),
            ?buffer_size,
            "cpal audio output stream started"
        );
        *slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(stream);
        Ok(Self {
            command_sender,
            stream: slot,
            fault,
            sample_rate,
            rear_speakers: channels >= SURROUND_CHANNELS,
        })
    }
}

/// `audio_output::ALSA_PCM_CARD`, spelled out because the spikes in
/// `examples/` build this file without the rest of the crate.
const ALSA_PCM_CARD: &str = "ALSA_PCM_CARD";

/// The device to play on. With a configured card (`ALSA_PCM_CARD`, set in
/// `main` from `[audio] output_card` only when the card is there) it is
/// opened by its own ALSA name: `ALSA_PCM_CARD` alone only reaches alsa-lib's
/// card-dependent `default`, and an image that defines `pcm.!default`
/// itself - the AC-3 chain's `/etc/asound.conf` into the Loopback - kept the
/// sound there while the volume went to the chosen card (#250, jeep-pi
/// 2026-11-27). Without a card, or when none of its names is listed, ALSA's
/// `default` as before.
fn output_device(host: &cpal::Host) -> Result<cpal::Device> {
    if let Ok(card) = std::env::var(ALSA_PCM_CARD) {
        let devices: Vec<(String, cpal::Device)> = host
            .output_devices()
            .map(|devices| {
                devices
                    .filter_map(|device| Some((device.id().ok()?.id().to_string(), device)))
                    .collect()
            })
            .unwrap_or_default();
        let names: Vec<&str> = devices.iter().map(|(name, _)| name.as_str()).collect();
        match card_device_index(&names, &card) {
            Some(index) => {
                let (name, device) = devices.into_iter().nth(index).expect("index from the list");
                info!(card, device = %name, "cpal opens the configured card by name");
                return Ok(device);
            }
            None => warn!(
                card,
                devices = ?names,
                "no ALSA device of the configured card to open by name, playing on default"
            ),
        }
    }
    host.default_output_device()
        .context("no default cpal output device")
}

/// Which of the ALSA device `names` belongs to `card`, best first: the
/// card's `default` (its own configuration, e.g. the softvol `PCM` of the
/// Pi's HDMI), `sysdefault`, then `plughw` (only format conversion).
fn card_device_index(names: &[&str], card: &str) -> Option<usize> {
    const PREFERRED: [&str; 3] = ["default", "sysdefault", "plughw"];
    let wanted = format!("CARD={card}");
    PREFERRED.iter().find_map(|prefix| {
        names.iter().position(|name| {
            name.split_once(':').is_some_and(|(kind, rest)| {
                kind == *prefix && rest.split(',').any(|part| part == wanted)
            })
        })
    })
}

/// Whether a failed `pause` only means the device cannot pause. cpal 0.16
/// ignored that; 0.18 reports it (`UnsupportedOperation`), e.g. for the Pi's
/// headphone jack (bcm2835), where the shutdown pause then has nothing to do.
fn pause_unsupported(error: &cpal::Error) -> bool {
    error.kind() == cpal::ErrorKind::UnsupportedOperation
}

/// Length of one ALSA period. cpal rings two periods, so 50 ms gives the
/// 100 ms buffer cpal 0.16 asked ALSA for (25 ms periods, 100 ms buffer).
/// cpal 0.18 keeps the device's period with only two periods by default,
/// and on carnine-pc that underran whenever the callback came late, e.g.
/// when an announcement source was dropped or speech was being synthesized
/// (#240, listening test 2026-11-27).
const PERIOD_MILLISECONDS: u32 = 50;

/// The period length, overridable for listening tests through
/// `CARNINE_AUDIO_PERIOD_MS` (5 to 500 ms; anything else is ignored).
pub(crate) fn period_milliseconds() -> u32 {
    period_from(std::env::var("CARNINE_AUDIO_PERIOD_MS").ok().as_deref())
}

/// [`period_milliseconds`] from the variable's value, if set.
fn period_from(value: Option<&str>) -> u32 {
    value
        .and_then(|value| value.trim().parse::<u32>().ok())
        .filter(|ms| (5..=500).contains(ms))
        .unwrap_or(PERIOD_MILLISECONDS)
}

/// A fixed period of `period_ms` at `sample_rate`, kept within the range
/// the device reports; the device's own choice when it reports none.
fn buffer_size_for(
    sample_rate: u32,
    period_ms: u32,
    supported: &cpal::SupportedBufferSize,
) -> cpal::BufferSize {
    let frames = (u64::from(sample_rate) * u64::from(period_ms) / 1000) as u32;
    match supported {
        cpal::SupportedBufferSize::Range { min, max } => {
            cpal::BufferSize::Fixed(frames.clamp(*min, (*max).max(*min)))
        }
        cpal::SupportedBufferSize::Unknown => cpal::BufferSize::Default,
    }
}

/// The device's default configuration when the stream can write its sample
/// format. Since cpal 0.18 the default may be I32 or I24 on precise
/// hardware; then the same channels and rate in a format of ours.
fn default_output_config(device: &cpal::Device) -> Result<cpal::SupportedStreamConfig> {
    let default = device
        .default_output_config()
        .context("failed to read cpal output configuration")?;
    if WRITABLE_FORMATS.contains(&default.sample_format()) {
        return Ok(default);
    }
    let ranges: Vec<_> = device
        .supported_output_configs()
        .context("failed to list cpal output configurations")?
        .collect();
    choose_output_config(&ranges, default.channels(), default.sample_rate())
}

/// The sample formats the stream writes, best first.
const WRITABLE_FORMATS: [cpal::SampleFormat; 3] = [
    cpal::SampleFormat::F32,
    cpal::SampleFormat::I16,
    cpal::SampleFormat::U16,
];

/// A configuration of `device` with exactly `channels`, at 48 kHz when the
/// device takes it; see [`choose_output_config`]. 48 kHz is what the AC-3
/// chain behind the multichannel output runs at: opened at the device's
/// default 44.1 kHz instead, ALSA's plug converts the rate, reports the
/// device ready before a whole period fits, and cpal's audio thread spins
/// on it (about 40 % of a core on carnine-pc, 13.10.2026).
fn output_config_with_channels(
    device: &cpal::Device,
    channels: u16,
) -> Result<cpal::SupportedStreamConfig> {
    let ranges: Vec<_> = device
        .supported_output_configs()
        .context("failed to list cpal output configurations")?
        .collect();
    choose_output_config(&ranges, channels, 48_000)
}

/// Picks from `ranges` one with exactly `channels` in a sample format the
/// stream can write (f32, then i16, then u16 - ALSA's plug offers I8 and
/// more first), at `preferred_rate` when the range holds it, else at 48 kHz
/// or its highest rate.
fn choose_output_config(
    ranges: &[cpal::SupportedStreamConfigRange],
    channels: u16,
    preferred_rate: u32,
) -> Result<cpal::SupportedStreamConfig> {
    let holds = |range: &cpal::SupportedStreamConfigRange, rate: u32| {
        (range.min_sample_rate()..=range.max_sample_rate()).contains(&rate)
    };
    for format in WRITABLE_FORMATS {
        let usable: Vec<_> = ranges
            .iter()
            .filter(|range| range.channels() == channels && range.sample_format() == format)
            .collect();
        for rate in [preferred_rate, 48_000] {
            if let Some(range) = usable.iter().find(|range| holds(range, rate)) {
                return Ok(range.with_sample_rate(rate));
            }
        }
        if let Some(range) = usable.first() {
            return Ok(range.with_max_sample_rate());
        }
    }
    anyhow::bail!("the output device offers no usable configuration with {channels} channels")
}

/// The cpal error callback: logs the first error, then drops the stream on
/// a thread of its own - dropping it joins cpal's worker, which is the
/// thread running this callback - so the error loop stops.
///
/// An underrun (xrun) is no fault: since cpal 0.18 ALSA reports each one
/// here and recovers by itself. Dropping the stream then would silence the
/// output after every hiccup under load. Only the first is logged at warn,
/// every further [`XRUN_LOG_EVERY`]th at debug.
/// How often further underruns are noted (at debug).
const XRUN_LOG_EVERY: u64 = 100;

fn stream_error_handler(
    fault: Arc<StreamFault>,
    slot: StreamSlot,
) -> impl FnMut(cpal::Error) + Send + 'static {
    let mut xruns: u64 = 0;
    move |stream_error| {
        if stream_error.kind() == cpal::ErrorKind::Xrun {
            xruns += 1;
            if xruns == 1 {
                warn!(error = %stream_error, "cpal audio output underrun (xrun), recovered by cpal");
            } else if xruns.is_multiple_of(XRUN_LOG_EVERY) {
                info!(xruns, "cpal audio output underruns so far");
            } else {
                debug!(xruns, "cpal audio output underrun (xrun)");
            }
            return;
        }
        if !fault.record() {
            return;
        }
        error!(
            error = %stream_error,
            "cpal audio output stream failed; dropping it, the next start opens a new one"
        );
        let slot = Arc::clone(&slot);
        let fault = Arc::clone(&fault);
        let _ = thread::Builder::new()
            .name("cpal-stream-drop".to_string())
            .spawn(move || {
                let stream = slot
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .take();
                drop(stream);
                warn!(errors = fault.errors(), "cpal audio output stream dropped");
            });
    }
}

impl AudioEngine for CpalAudioEngine {
    fn start(&self, input_path: &str) -> Result<Box<dyn Playback>> {
        self.start_at(input_path, 0)
    }

    fn start_at(&self, input_path: &str, position_ms: i64) -> Result<Box<dyn Playback>> {
        if self.fault.is_broken() {
            anyhow::bail!("cpal audio output stream failed and was dropped");
        }
        let (source, consumer) = ExternalPcmSource::start_at(
            input_path,
            self.sample_rate,
            SOURCE_BUFFER_FRAMES,
            position_ms,
        )?;
        let playback = self.add_source(Box::new(source), consumer)?;
        info!(source_id = ?playback.source_id, input_path, position_ms, "cpal audio source started");
        Ok(Box::new(playback))
    }

    fn start_stream(&self, start: StreamStart) -> Result<Box<dyn Playback>> {
        if self.fault.is_broken() {
            anyhow::bail!("cpal audio output stream failed and was dropped");
        }
        let (source, consumer) = start(self.sample_rate)?;
        let playback = self.add_source(source, consumer)?;
        info!(source_id = ?playback.source_id, "cpal live audio source started");
        Ok(Box::new(playback))
    }

    fn shutdown(&self) -> Result<()> {
        self.shutdown_stream()
    }

    fn output_available(&self) -> bool {
        !self.fault.is_broken()
    }

    fn has_rear_speakers(&self) -> bool {
        self.rear_speakers
    }
}

impl CpalAudioEngine {
    /// Hands `consumer` to the mixer; `source` is stopped when that fails.
    fn add_source(
        &self,
        source: Box<dyn StreamSource>,
        consumer: ringbuf::HeapCons<f32>,
    ) -> Result<CpalPlayback> {
        let (reply_sender, reply_receiver) = mpsc::sync_channel(1);
        let cancelled = Arc::new(AtomicBool::new(false));
        self.command_sender
            .send(MixerCommand::Add {
                consumer,
                reply: reply_sender,
                cancelled: Arc::clone(&cancelled),
            })
            .map_err(|_| anyhow::anyhow!("cpal mixer thread is not available"))?;
        let source_id = match reply_receiver.recv_timeout(SOURCE_START_TIMEOUT) {
            Ok(Ok(source_id)) => source_id,
            Ok(Err(error)) => {
                let _ = source.stop();
                return Err(error);
            }
            Err(error) => {
                cancelled.store(true, Ordering::Release);
                let _ = source.stop();
                return Err(anyhow::anyhow!(
                    "timed out waiting for cpal mixer to accept audio source: {error}"
                ));
            }
        };
        Ok(CpalPlayback {
            command_sender: self.command_sender.clone(),
            source_id,
            source: Some(source),
            removed: false,
        })
    }

    fn shutdown_stream(&self) -> Result<()> {
        let stream = self
            .stream
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(stream) = stream.as_ref() else {
            return Ok(());
        };
        match stream.pause() {
            Ok(()) => info!("cpal audio output stream paused for shutdown"),
            Err(error) if pause_unsupported(&error) => {
                debug!(%error, "the output device cannot pause; left running for shutdown");
            }
            Err(error) => return Err(error).context("failed to pause cpal output stream"),
        }
        Ok(())
    }
}

/// The file decoder as one of the mixer's sources.
impl StreamSource for ExternalPcmSource {
    fn is_finished(&self) -> bool {
        ExternalPcmSource::is_finished(self)
    }

    fn failure(&self) -> Option<String> {
        ExternalPcmSource::failure(self)
    }

    fn stop(self: Box<Self>) -> Result<()> {
        let decoded_samples = ExternalPcmSource::stop(*self)?;
        info!(decoded_samples, "audio decoder stopped");
        Ok(())
    }
}

struct CpalPlayback {
    command_sender: Sender<MixerCommand>,
    source_id: SourceId,
    source: Option<Box<dyn StreamSource>>,
    /// Set once `stop` took the source out of the mixer; a playback dropped
    /// without that frees its mixer slot in `Drop` (#356).
    removed: bool,
}

impl Drop for CpalPlayback {
    fn drop(&mut self) {
        if self.removed {
            return;
        }
        // Dropped without a stop - e.g. overwritten in a race: give the slot
        // back, or after enough of them every start fails on the mixer's
        // source limit. The source's own Drop ends the decoder.
        warn!(source_id = ?self.source_id, "cpal audio source dropped without a stop, removed now");
        let _ = self.command_sender.send(MixerCommand::Remove {
            source_id: self.source_id,
        });
    }
}

impl Playback for CpalPlayback {
    fn pause(&self) -> Result<()> {
        info!(source_id = ?self.source_id, "cpal audio source pause requested");
        self.command_sender
            .send(MixerCommand::SetLevels {
                source_id: self.source_id,
                front: 0.0,
                rear: 0.0,
            })
            .map_err(|_| anyhow::anyhow!("cpal mixer thread is not available"))?;
        Ok(())
    }

    fn resume(&self) -> Result<()> {
        info!(source_id = ?self.source_id, "cpal audio source resume requested");
        self.command_sender
            .send(MixerCommand::SetLevels {
                source_id: self.source_id,
                front: 1.0,
                rear: 1.0,
            })
            .map_err(|_| anyhow::anyhow!("cpal mixer thread is not available"))?;
        Ok(())
    }

    fn set_gain(&self, gain: f32) -> Result<()> {
        self.set_levels(gain, gain)
    }

    fn set_levels(&self, front: f32, rear: f32) -> Result<()> {
        self.command_sender
            .send(MixerCommand::SetLevels {
                source_id: self.source_id,
                front: front.clamp(0.0, 1.0),
                rear: rear.clamp(0.0, 1.0),
            })
            .map_err(|_| anyhow::anyhow!("cpal mixer thread is not available"))?;
        Ok(())
    }

    fn stop(mut self: Box<Self>) -> Result<()> {
        info!(source_id = ?self.source_id, "cpal audio source stop requested");
        // Without a mixer - the stream failed and was dropped (#59) - there
        // is nothing to fade or remove, but the decoder must still stop, or
        // every later start would fail on stopping this playback first.
        let mixer_alive = self
            .command_sender
            .send(MixerCommand::SetLevels {
                source_id: self.source_id,
                front: 0.0,
                rear: 0.0,
            })
            .is_ok();
        if mixer_alive {
            thread::sleep(Duration::from_millis(FADE_MILLISECONDS as u64));
            let _ = self.command_sender.send(MixerCommand::Remove {
                source_id: self.source_id,
            });
        } else {
            warn!(source_id = ?self.source_id, "cpal mixer is gone, stopping the decoder only");
        }
        self.removed = true;
        if let Some(source) = self.source.take() {
            source.stop()?;
            info!(source_id = ?self.source_id, "cpal audio source stopped");
        }
        info!(source_id = ?self.source_id, "cpal audio source removed");
        Ok(())
    }

    fn is_finished(&self) -> bool {
        self.source
            .as_ref()
            .map(|source| source.is_finished())
            .unwrap_or(false)
    }

    fn failure(&self) -> Option<String> {
        self.source.as_ref().and_then(|source| source.failure())
    }
}

/// How the mixed frames go out: the device's channel count, and the level of
/// the rear speakers relative to the front (`[audio] rear_percent`).
#[derive(Debug, Clone, Copy)]
struct OutputLayout {
    channels: usize,
    rear_level: f32,
}

impl OutputLayout {
    #[cfg(test)]
    fn stereo() -> Self {
        Self {
            channels: CHANNELS,
            rear_level: 1.0,
        }
    }
}

fn build_stream(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    sample_format: cpal::SampleFormat,
    layout: OutputLayout,
    mixer: AudioMixer,
    command_receiver: Receiver<MixerCommand>,
    on_error: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<cpal::Stream> {
    match sample_format {
        cpal::SampleFormat::F32 => {
            build_typed_stream::<f32>(device, config, layout, mixer, command_receiver, on_error)
        }
        cpal::SampleFormat::I16 => {
            build_typed_stream::<i16>(device, config, layout, mixer, command_receiver, on_error)
        }
        cpal::SampleFormat::U16 => {
            build_typed_stream::<u16>(device, config, layout, mixer, command_receiver, on_error)
        }
        format => anyhow::bail!("unsupported output sample format: {format:?}"),
    }
}

fn build_typed_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    layout: OutputLayout,
    mut mixer: AudioMixer,
    command_receiver: Receiver<MixerCommand>,
    on_error: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<cpal::Stream>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    Ok(device.build_output_stream(
        config,
        move |output: &mut [T], _info| {
            fill_output(output, layout, &mut mixer, &command_receiver);
        },
        on_error,
        None,
    )?)
}

/// One output callback: applies the pending mixer commands, then renders
/// `output`. Kept apart from the device so the tests can drive the real
/// engine without a sound card (#2).
fn fill_output<T>(
    output: &mut [T],
    layout: OutputLayout,
    mixer: &mut AudioMixer,
    command_receiver: &Receiver<MixerCommand>,
) where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    for command in command_receiver.try_iter() {
        apply_command(mixer, command);
    }
    let channels = layout.channels;
    if channels >= SURROUND_CHANNELS {
        // ALSA's order: front left/right, rear left/right, then centre and
        // LFE for 5.1, which stay silent.
        let mut mixed_frame = [0.0_f32; SURROUND_CHANNELS];
        for frame in output.chunks_mut(channels) {
            let _ = mixer.render_surround(&mut mixed_frame);
            mixed_frame[2] *= layout.rear_level;
            mixed_frame[3] *= layout.rear_level;
            for (index, channel) in frame.iter_mut().enumerate() {
                *channel = T::from_sample(mixed_frame.get(index).copied().unwrap_or(0.0));
            }
        }
        return;
    }
    let mut mixed_frame = [0.0_f32; CHANNELS];
    for frame in output.chunks_mut(channels) {
        let _ = mixer.render(&mut mixed_frame);
        match frame {
            [] => {}
            [mono] => *mono = T::from_sample((mixed_frame[0] + mixed_frame[1]) * 0.5),
            [left, right, rest @ ..] => {
                *left = T::from_sample(mixed_frame[0]);
                *right = T::from_sample(mixed_frame[1]);
                for channel in rest {
                    *channel = T::from_sample(0.0);
                }
            }
        }
    }
}

fn apply_command(mixer: &mut AudioMixer, command: MixerCommand) {
    match command {
        MixerCommand::Add {
            consumer,
            reply,
            cancelled,
        } => {
            let result = if cancelled.load(Ordering::Acquire) {
                Err(anyhow::anyhow!("cpal audio source start was cancelled"))
            } else {
                mixer.add_stream_source(consumer, 1.0)
            };
            let _ = reply.send(result);
        }
        MixerCommand::SetLevels {
            source_id,
            front,
            rear,
        } => {
            let _ = mixer.set_levels(source_id, front, rear);
        }
        MixerCommand::Remove { source_id } => {
            let _ = mixer.remove_source(source_id);
        }
    }
}

/// The real engine - decoder, ring buffers, mixer and its commands - with an
/// output thread in place of the sound card (#2). The thread renders
/// `period_frames` at a time, sleeps `pace` in between, and hands each
/// rendered stereo block to `sink`, which is how a test hears what played.
/// It ends once the engine and all its playbacks are dropped.
#[cfg(test)]
pub(crate) fn engine_with_null_output(
    sample_rate: u32,
    period_frames: usize,
    pace: Duration,
    mut sink: impl FnMut(&[f32]) + Send + 'static,
) -> CpalAudioEngine {
    let (command_sender, command_receiver) = mpsc::channel();
    let mut mixer = AudioMixer::new(sample_rate, FADE_MILLISECONDS);
    thread::Builder::new()
        .name("null-audio-output".to_string())
        .spawn(move || {
            let mut output = vec![0.0_f32; period_frames * CHANNELS];
            loop {
                match command_receiver.try_recv() {
                    Ok(command) => apply_command(&mut mixer, command),
                    Err(mpsc::TryRecvError::Empty) => {}
                    Err(mpsc::TryRecvError::Disconnected) => return,
                }
                fill_output(
                    &mut output,
                    OutputLayout::stereo(),
                    &mut mixer,
                    &command_receiver,
                );
                sink(&output);
                thread::sleep(pace);
            }
        })
        .expect("null output thread should start");
    CpalAudioEngine {
        command_sender,
        stream: Arc::new(Mutex::new(None)),
        fault: Arc::new(StreamFault::default()),
        sample_rate,
        rear_speakers: false,
    }
}

#[cfg(test)]
mod tests {
    /// `CARNINE_AUDIO_PERIOD_MS` takes 5 to 500 ms; unset, out of range or
    /// not a number keeps the fixed 50 ms.
    #[test]
    fn the_period_override_takes_only_sensible_values() {
        use super::{period_from, PERIOD_MILLISECONDS};
        assert_eq!(period_from(None), PERIOD_MILLISECONDS);
        assert_eq!(period_from(Some("20")), 20);
        assert_eq!(period_from(Some(" 100\n")), 100);
        assert_eq!(period_from(Some("5")), 5);
        assert_eq!(period_from(Some("500")), 500);
        for ignored in ["4", "501", "0", "-20", "20ms", "", "abc"] {
            assert_eq!(
                period_from(Some(ignored)),
                PERIOD_MILLISECONDS,
                "{ignored:?}"
            );
        }
    }

    /// A live source (the phone, #225) plays through the same mixer as the
    /// files and is stopped with its playback.
    #[test]
    fn a_live_source_plays_and_stops_with_its_playback() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};
        use std::time::{Duration, Instant};

        use ringbuf::traits::{Producer, Split};

        use crate::audio_engine::{AudioEngine, StreamSource};

        struct Live(Arc<AtomicBool>);
        impl StreamSource for Live {
            fn stop(self: Box<Self>) -> anyhow::Result<()> {
                self.0.store(true, Ordering::Release);
                Ok(())
            }
        }

        let heard = Arc::new(Mutex::new(Vec::<f32>::new()));
        let sink = Arc::clone(&heard);
        let engine =
            super::engine_with_null_output(48_000, 480, Duration::from_millis(10), move |block| {
                sink.lock().unwrap().extend_from_slice(block);
            });
        let stopped = Arc::new(AtomicBool::new(false));
        let rate = Arc::new(Mutex::new(0));
        let (source_stopped, source_rate) = (Arc::clone(&stopped), Arc::clone(&rate));
        let playback = engine
            .start_stream(Box::new(move |sample_rate| {
                *source_rate.lock().unwrap() = sample_rate;
                let (mut producer, consumer) = ringbuf::HeapRb::<f32>::new(9_600).split();
                for _ in 0..4_800 {
                    producer.try_push(0.5).unwrap();
                    producer.try_push(-0.25).unwrap();
                }
                Ok((
                    Box::new(Live(source_stopped)) as Box<dyn StreamSource>,
                    consumer,
                ))
            }))
            .unwrap();
        assert_eq!(*rate.lock().unwrap(), 48_000, "started at the mixer's rate");
        let deadline = Instant::now() + Duration::from_secs(5);
        while !heard
            .lock()
            .unwrap()
            .as_chunks::<2>()
            .0
            .iter()
            .any(|frame| *frame == [0.5, -0.25])
        {
            assert!(Instant::now() < deadline, "the live source was never heard");
            std::thread::sleep(Duration::from_millis(10));
        }
        playback.stop().unwrap();
        assert!(stopped.load(Ordering::Acquire), "the source was stopped");
    }

    #[test]
    fn a_failing_live_start_plays_nothing() {
        use std::time::Duration;

        use crate::audio_engine::AudioEngine;

        let engine = super::engine_with_null_output(48_000, 480, Duration::from_millis(10), |_| {});
        let result = engine.start_stream(Box::new(|_| anyhow::bail!("no phone")));
        assert!(result.err().unwrap().to_string().contains("no phone"));
    }

    #[test]
    fn the_card_variable_is_the_one_main_sets() {
        assert_eq!(super::ALSA_PCM_CARD, crate::audio_output::ALSA_PCM_CARD);
    }

    #[test]
    fn the_configured_card_is_opened_by_its_own_name() {
        // As cpal 0.18 lists them on a Pi with the AC-3 chain (#250).
        let names = [
            "default",
            "plughw:CARD=Headphones,DEV=0",
            "sysdefault:CARD=Headphones,DEV=0",
            "default:CARD=vc4hdmi0,DEV=0",
            "default:CARD=Headphones,DEV=0",
            "hw:CARD=Headphones,DEV=0",
        ];
        assert_eq!(super::card_device_index(&names, "Headphones"), Some(4));
        assert_eq!(super::card_device_index(&names, "vc4hdmi0"), Some(3));
        assert_eq!(
            super::card_device_index(&names[..3], "Headphones"),
            Some(2),
            "sysdefault before plughw"
        );
        assert_eq!(
            super::card_device_index(&names[..2], "Headphones"),
            Some(1),
            "plughw as the last resort, never hw"
        );
        assert_eq!(super::card_device_index(&names, "Loopback"), None);
        assert_eq!(
            super::card_device_index(&["default:CARD=Headphones2,DEV=0"], "Headphones"),
            None,
            "the whole card name"
        );
    }

    #[test]
    fn a_device_that_cannot_pause_is_no_shutdown_error() {
        let unsupported =
            cpal::Error::with_message(cpal::ErrorKind::UnsupportedOperation, "no pause");
        assert!(super::pause_unsupported(&unsupported));
        let lost = cpal::Error::new(cpal::ErrorKind::DeviceNotAvailable);
        assert!(!super::pause_unsupported(&lost));
    }

    #[test]
    fn the_period_is_fifty_milliseconds_within_the_device_range() {
        let range = cpal::SupportedBufferSize::Range {
            min: 64,
            max: 65_536,
        };
        assert_eq!(
            super::buffer_size_for(48_000, 50, &range),
            cpal::BufferSize::Fixed(2_400)
        );
        assert_eq!(
            super::buffer_size_for(44_100, 50, &range),
            cpal::BufferSize::Fixed(2_205)
        );
        let small = cpal::SupportedBufferSize::Range {
            min: 64,
            max: 1_024,
        };
        assert_eq!(
            super::buffer_size_for(48_000, 50, &small),
            cpal::BufferSize::Fixed(1_024)
        );
        assert_eq!(
            super::buffer_size_for(48_000, 50, &cpal::SupportedBufferSize::Unknown),
            cpal::BufferSize::Default
        );
    }
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};

    use super::{
        fill_output, stream_error_handler, CpalPlayback, MixerCommand, OutputLayout, StreamFault,
    };
    use crate::audio_engine::Playback;
    use crate::audio_mixer::{AudioMixer, SourceId};

    /// One stereo frame (0.5, 0.25) of music at 0.3 in front and full at the
    /// back, plus one of an announcement (0.2, 0.2) only in front, put out
    /// with `channels`.
    fn fill_one_frame(channels: usize) -> Vec<f32> {
        fill_one_frame_with_rear(channels, 1.0)
    }

    fn fill_one_frame_with_rear(channels: usize, rear_level: f32) -> Vec<f32> {
        let mut mixer = AudioMixer::new(1, 1);
        let music = mixer.add_source(vec![0.5, 0.25], 1.0).unwrap();
        let announcement = mixer.add_source(vec![0.2, 0.2], 1.0).unwrap();
        mixer.set_levels(music, 0.3, 1.0).unwrap();
        mixer.set_levels(announcement, 1.0, 0.0).unwrap();
        let (_sender, receiver) = mpsc::channel::<MixerCommand>();
        let mut output = vec![9.0_f32; channels];
        fill_output(
            &mut output,
            OutputLayout {
                channels,
                rear_level,
            },
            &mut mixer,
            &receiver,
        );
        output
    }

    fn assert_close(actual: &[f32], expected: &[f32]) {
        assert_eq!(actual.len(), expected.len(), "{actual:?}");
        assert!(
            actual
                .iter()
                .zip(expected)
                .all(|(a, e)| (a - e).abs() < 0.0001),
            "{actual:?} != {expected:?}"
        );
    }

    fn range(
        channels: u16,
        min: u32,
        max: u32,
        format: cpal::SampleFormat,
    ) -> cpal::SupportedStreamConfigRange {
        cpal::SupportedStreamConfigRange::new(
            channels,
            min,
            max,
            cpal::SupportedBufferSize::Unknown,
            format,
        )
    }

    #[test]
    fn the_output_config_has_the_channels_in_a_format_the_stream_writes() {
        use cpal::SampleFormat::{F32, I16, I8, U16};
        // What ALSA's plug offers: every format, I8 first.
        let ranges = [
            range(2, 4_000, 192_000, I8),
            range(4, 4_000, 192_000, I8),
            range(2, 4_000, 192_000, I16),
            range(4, 4_000, 192_000, U16),
            range(4, 4_000, 192_000, I16),
        ];

        let chosen = super::choose_output_config(&ranges, 4, 44_100).unwrap();

        assert_eq!(chosen.channels(), 4);
        assert_eq!(chosen.sample_format(), I16, "i16 before u16, I8 never");
        assert_eq!(chosen.sample_rate(), 44_100, "the device's default rate");

        let with_f32 = [range(4, 4_000, 192_000, I16), range(4, 4_000, 192_000, F32)];
        assert_eq!(
            super::choose_output_config(&with_f32, 4, 48_000)
                .unwrap()
                .sample_format(),
            F32
        );
    }

    #[test]
    fn the_output_config_falls_back_to_48_khz_then_the_highest_rate() {
        use cpal::SampleFormat::I16;
        let only_48k = [range(4, 48_000, 48_000, I16)];
        assert_eq!(
            super::choose_output_config(&only_48k, 4, 44_100)
                .unwrap()
                .sample_rate(),
            48_000
        );
        let only_96k = [range(4, 96_000, 96_000, I16)];
        assert_eq!(
            super::choose_output_config(&only_96k, 4, 44_100)
                .unwrap()
                .sample_rate(),
            96_000
        );
    }

    #[test]
    fn without_the_channels_in_a_usable_format_there_is_no_output_config() {
        use cpal::SampleFormat::{I16, I8};
        let ranges = [range(2, 4_000, 192_000, I16), range(4, 4_000, 192_000, I8)];
        assert!(super::choose_output_config(&ranges, 4, 48_000).is_err());
    }

    #[test]
    fn stereo_output_carries_the_front_mix() {
        assert_close(&fill_one_frame(2), &[0.15 + 0.2, 0.075 + 0.2]);
    }

    #[test]
    fn four_channels_carry_front_and_rear_in_alsa_order() {
        assert_close(&fill_one_frame(4), &[0.35, 0.275, 0.5, 0.25]);
    }

    #[test]
    fn the_rear_level_lowers_only_the_rear_speakers() {
        assert_close(
            &fill_one_frame_with_rear(4, 0.3),
            &[0.35, 0.275, 0.5 * 0.3, 0.25 * 0.3],
        );
        assert_close(&fill_one_frame_with_rear(2, 0.3), &[0.35, 0.275]);
    }

    #[test]
    fn five_one_leaves_centre_and_lfe_silent() {
        assert_close(&fill_one_frame(6), &[0.35, 0.275, 0.5, 0.25, 0.0, 0.0]);
    }

    #[test]
    fn only_the_first_stream_error_counts_as_new() {
        let fault = StreamFault::default();

        assert!(!fault.is_broken());
        assert!(fault.record());
        assert!(!fault.record());
        assert!(!fault.record());

        assert!(fault.is_broken());
        assert_eq!(fault.errors(), 3);
    }

    #[test]
    fn the_error_handler_marks_the_output_broken_on_a_burst_of_errors() {
        let fault = Arc::new(StreamFault::default());
        let mut handler = stream_error_handler(Arc::clone(&fault), Arc::new(Mutex::new(None)));

        for _ in 0..10_000 {
            handler(cpal::ErrorKind::DeviceNotAvailable.into());
        }

        assert!(fault.is_broken());
        assert_eq!(fault.errors(), 10_000);
    }

    /// cpal 0.18 reports every ALSA underrun to the error callback and
    /// recovers by itself; the output must stay up.
    #[test]
    fn underruns_leave_the_output_up() {
        let fault = Arc::new(StreamFault::default());
        let mut handler = stream_error_handler(Arc::clone(&fault), Arc::new(Mutex::new(None)));

        for _ in 0..1_000 {
            handler(cpal::ErrorKind::Xrun.into());
        }
        assert!(!fault.is_broken());
        assert_eq!(fault.errors(), 0);

        handler(cpal::ErrorKind::DeviceNotAvailable.into());
        assert!(fault.is_broken(), "a lost device still counts");
    }

    #[test]
    fn a_playback_stops_even_when_the_mixer_is_gone() {
        let (command_sender, command_receiver) = mpsc::channel();
        drop(command_receiver);
        let playback = Box::new(CpalPlayback {
            command_sender,
            source_id: SourceId::for_test(0),
            source: None,
            removed: false,
        });

        assert!(playback.stop().is_ok());
    }

    // #356: a playback dropped without a stop kept its mixer slot for good.
    #[test]
    fn a_playback_dropped_without_a_stop_gives_its_mixer_slot_back() {
        let (command_sender, command_receiver) = mpsc::channel();
        let removes = |receiver: &mpsc::Receiver<MixerCommand>| {
            receiver
                .try_iter()
                .filter(|command| matches!(command, MixerCommand::Remove { .. }))
                .count()
        };

        drop(CpalPlayback {
            command_sender: command_sender.clone(),
            source_id: SourceId::for_test(1),
            source: None,
            removed: false,
        });
        assert_eq!(removes(&command_receiver), 1, "dropped: the slot is freed");

        Box::new(CpalPlayback {
            command_sender,
            source_id: SourceId::for_test(2),
            source: None,
            removed: false,
        })
        .stop()
        .unwrap();
        assert_eq!(
            removes(&command_receiver),
            1,
            "stopped: removed once, not twice"
        );
    }
}
