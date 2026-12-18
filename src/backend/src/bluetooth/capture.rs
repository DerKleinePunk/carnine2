//! The phone as a live source of the mixer (#225): one thread captures
//! bluealsa's PCM into the [`Pacer`], another tops up the mixer's ring from
//! it at the mixer's pace. The mixer never waits; what goes missing is
//! logged once a minute.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use ringbuf::traits::{Observer, Producer, Split};
use ringbuf::{HeapCons, HeapRb};
use tracing::{info, warn};

use super::pacer::{Pacer, PacerSettings};
use crate::audio_engine::StreamSource;
use crate::audio_mixer::CHANNELS;

/// What the mixer's ring is kept filled to beyond two output periods. The
/// output takes a whole period at once (50 ms by default, up to 500 with
/// `CARNINE_AUDIO_PERIOD_MS`); a ring holding less than that left a gap in
/// every period: with 40 ms against 50, a fifth of the phone was silence
/// (carnine-pc 04.12.2026). The pacer is the real buffer.
pub const RING_MARGIN: Duration = Duration::from_millis(20);

/// The ring's fill for an output taking `period` at a time.
pub fn ring_fill(period: Duration) -> Duration {
    2 * period + RING_MARGIN
}
/// How often the feeder looks at the ring.
const FEED_INTERVAL: Duration = Duration::from_millis(5);
/// How long a capture read waits before looking at the stop flag again.
pub const READ_WAIT: Duration = Duration::from_millis(100);
/// How often missing time is logged, when there is any.
const STATS_INTERVAL: Duration = Duration::from_secs(60);

/// Where the phone's samples come from: bluealsa through ALSA, or a test.
pub trait CaptureDevice: Send + 'static {
    /// Interleaved stereo i16 into `buffer`; the number of samples read, 0
    /// when nothing came within [`READ_WAIT`]. An error ends the capture
    /// (the phone disconnected, bluealsa removed the PCM).
    fn read(&mut self, buffer: &mut [i16]) -> Result<usize>;
}

/// bluealsa's PCM, captured at its own rate (the pacer converts).
pub struct AlsaCapture {
    pcm: alsa::PCM,
    channels: usize,
}

impl AlsaCapture {
    pub fn open(device: &str, rate: u32, channels: u8) -> Result<Self> {
        use alsa::pcm::{Access, Format, HwParams};
        use alsa::{Direction, ValueOr};

        let pcm = alsa::PCM::new(device, Direction::Capture, false)
            .with_context(|| format!("opening {device} for capture"))?;
        {
            let params = HwParams::any(&pcm)?;
            params.set_access(Access::RWInterleaved)?;
            params.set_format(Format::S16LE)?;
            params.set_channels(u32::from(channels))?;
            params.set_rate(rate, ValueOr::Nearest)?;
            params.set_buffer_time_near(500_000, ValueOr::Nearest)?;
            params.set_period_time_near(20_000, ValueOr::Nearest)?;
            pcm.hw_params(&params)
                .with_context(|| format!("setting up {device}"))?;
        }
        pcm.start().ok();
        Ok(Self {
            pcm,
            channels: usize::from(channels),
        })
    }
}

impl CaptureDevice for AlsaCapture {
    fn read(&mut self, buffer: &mut [i16]) -> Result<usize> {
        let wait = u32::try_from(READ_WAIT.as_millis()).unwrap_or(100);
        match self.pcm.wait(Some(wait)) {
            Ok(false) => return Ok(0),
            Ok(true) => {}
            Err(error) => {
                self.pcm.try_recover(error, true).context("capture wait")?;
                return Ok(0);
            }
        }
        let frames = buffer.len() / self.channels;
        let io = self.pcm.io_i16()?;
        match io.readi(&mut buffer[..frames * self.channels]) {
            Ok(read) => Ok(read * self.channels),
            Err(error) => {
                // An overrun is recovered; a gone device is not.
                self.pcm.try_recover(error, true).context("capture read")?;
                Ok(0)
            }
        }
    }
}

/// Mono becomes the same sample on both sides; i16 becomes -1.0..1.0.
pub(crate) fn to_stereo_f32(samples: &[i16], channels: usize, out: &mut Vec<f32>) {
    out.clear();
    let scale = 1.0 / 32_768.0;
    if channels == 1 {
        for sample in samples {
            let value = f32::from(*sample) * scale;
            out.extend([value, value]);
        }
    } else {
        // Anything beyond the first two channels is not music from a phone.
        for frame in samples.chunks_exact(channels) {
            out.extend([f32::from(frame[0]) * scale, f32::from(frame[1]) * scale]);
        }
    }
}

/// The running phone source; a [`StreamSource`] of the engine.
pub struct PhoneSource {
    stop: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
    capture: Option<JoinHandle<()>>,
    feeder: Option<JoinHandle<()>>,
}

impl PhoneSource {
    /// Starts capturing from `device` with `channels` channels. `settings`
    /// carry the phone's rate and the mixer's.
    pub fn start(
        device: Box<dyn CaptureDevice>,
        channels: usize,
        settings: PacerSettings,
        output_period: Duration,
    ) -> Result<(Self, HeapCons<f32>)> {
        let pacer = Arc::new(Mutex::new(Pacer::new(settings)));
        let stop = Arc::new(AtomicBool::new(false));
        let finished = Arc::new(AtomicBool::new(false));
        let ended = Arc::new(AtomicBool::new(false));
        let fill_frames =
            (ring_fill(output_period).as_secs_f64() * f64::from(settings.output_rate)) as usize;
        let ring = HeapRb::<f32>::new(2 * fill_frames * CHANNELS);
        let (producer, consumer) = ring.split();

        let capture = {
            let (pacer, stop, ended) = (Arc::clone(&pacer), Arc::clone(&stop), Arc::clone(&ended));
            thread::Builder::new()
                .name("phone-capture".into())
                .spawn(move || capture_loop(device, channels, &pacer, &stop, &ended))
                .context("starting the phone capture")?
        };
        let feeder = {
            let (stop, finished) = (Arc::clone(&stop), Arc::clone(&finished));
            thread::Builder::new()
                .name("phone-feeder".into())
                .spawn(move || feed_loop(producer, fill_frames, &pacer, &stop, &ended, &finished))
                .context("starting the phone feeder")?
        };
        Ok((
            Self {
                stop,
                finished,
                capture: Some(capture),
                feeder: Some(feeder),
            },
            consumer,
        ))
    }

    fn join(&mut self) {
        self.stop.store(true, Ordering::Release);
        for thread in [self.capture.take(), self.feeder.take()]
            .into_iter()
            .flatten()
        {
            let _ = thread.join();
        }
    }
}

impl StreamSource for PhoneSource {
    fn is_finished(&self) -> bool {
        self.finished.load(Ordering::Acquire)
    }

    fn stop(mut self: Box<Self>) -> Result<()> {
        self.join();
        Ok(())
    }
}

impl Drop for PhoneSource {
    fn drop(&mut self) {
        self.join();
    }
}

fn capture_loop(
    mut device: Box<dyn CaptureDevice>,
    channels: usize,
    pacer: &Mutex<Pacer>,
    stop: &AtomicBool,
    ended: &AtomicBool,
) {
    let channels = channels.max(1);
    // 50 ms at 48 kHz per read at most.
    let mut buffer = vec![0i16; 2_400 * channels];
    let mut converted = Vec::new();
    while !stop.load(Ordering::Acquire) {
        match device.read(&mut buffer) {
            Ok(0) => {}
            Ok(samples) => {
                to_stereo_f32(&buffer[..samples], channels, &mut converted);
                pacer
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .push(&converted);
            }
            Err(error) => {
                info!(error = %format!("{error:#}"), "phone: capture ended");
                break;
            }
        }
    }
    ended.store(true, Ordering::Release);
}

fn feed_loop(
    mut producer: ringbuf::HeapProd<f32>,
    fill_frames: usize,
    pacer: &Mutex<Pacer>,
    stop: &AtomicBool,
    ended: &AtomicBool,
    finished: &AtomicBool,
) {
    let mut chunk = Vec::new();
    let mut last_stats = Instant::now();
    while !stop.load(Ordering::Acquire) {
        let occupied = producer.occupied_len() / CHANNELS;
        let wanted = fill_frames.saturating_sub(occupied);
        if wanted > 0 {
            chunk.resize(wanted * CHANNELS, 0.0);
            let mut pacer = pacer
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            pacer.pull(&mut chunk);
            let over = ended.load(Ordering::Acquire) && !pacer.is_playing();
            drop(pacer);
            // The last chunk holds the pacer's rest and its fade-out: it
            // goes into the ring too. Dropping it cut the end off hard, up
            // to a whole ring fill when the feeder woke late (CI 12.12.2026).
            producer.push_slice(&chunk);
            if over {
                // Finished once the ring is played out too.
                while !producer.is_empty() && !stop.load(Ordering::Acquire) {
                    thread::sleep(FEED_INTERVAL);
                }
                finished.store(true, Ordering::Release);
                break;
            }
        }
        if last_stats.elapsed() >= STATS_INTERVAL {
            last_stats = Instant::now();
            let stats = pacer
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .take_stats();
            if stats.dropouts > 0 || stats.overflow > Duration::ZERO {
                warn!(
                    missing_ms = stats.missing.as_millis() as u64,
                    longest_gap_ms = stats.longest_gap.as_millis() as u64,
                    dropouts = stats.dropouts,
                    overflow_ms = stats.overflow.as_millis() as u64,
                    "phone: sound missing in the last minute"
                );
            }
        }
        thread::sleep(FEED_INTERVAL);
    }
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
