//! The phone's sound on the speakers' clock (#225, plan Fassung 4b
//! "Puffer und Takt", "Pegel").
//!
//! A2DP arrives in bursts every 130-145 ms, on the phone's clock and often
//! at 44.1 kHz. The mixer must never wait for it. The pacer keeps a buffer
//! of `buffer` length, hands the mixer exactly what it asks for at the
//! output rate, and slowly speeds up or slows down by at most
//! [`MAX_CORRECTION`] to keep the buffer's average fill at its target. When
//! it runs dry it fades out within [`FADE`] and fades in again once half
//! the buffer is there. Gain above 0 dB goes through a soft limiter.
//! Pure computation: the ALSA capture and the mixer ring are elsewhere.

use std::collections::VecDeque;
use std::time::Duration;

use super::super::audio_mixer::CHANNELS;

/// Fade out on an empty buffer, fade in when playing again.
pub const FADE: Duration = Duration::from_millis(10);
/// Largest speed correction for the clock difference. Phone and car clocks
/// differ by well under 0.1 %; 0.5 % stays inaudible.
pub const MAX_CORRECTION: f64 = 0.005;
/// How quickly the average fill follows the real one. Seconds, so the
/// bursts do not make the speed wobble.
pub const FILL_AVERAGE: Duration = Duration::from_secs(4);
/// The limiter leaves everything below this level alone.
const LIMITER_KNEE: f32 = 0.8;
/// The limiter's output never reaches this; a curve towards 1.0 itself
/// rounds to 1.0 in f32 for loud input.
pub const LIMITER_CEILING: f32 = 0.98;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PacerSettings {
    /// Rate of the phone's stream.
    pub source_rate: u32,
    /// Rate of the mixer.
    pub output_rate: u32,
    /// Target fill of the buffer; it holds up to twice that.
    pub buffer: Duration,
    /// `[bluetooth] phone_gain_db`.
    pub gain_db: f32,
}

/// What went missing since the last [`Pacer::take_stats`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PacerStats {
    /// Output time filled with silence because the buffer was empty.
    pub missing: Duration,
    /// Longest stretch of silence.
    pub longest_gap: Duration,
    /// Times the buffer ran dry.
    pub dropouts: u32,
    /// Source time thrown away because the buffer was full.
    pub overflow: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Collecting until half the buffer is there.
    Waiting,
    Playing,
}

pub struct Pacer {
    settings: PacerSettings,
    /// Interleaved stereo at the source rate, whole frames only.
    buffer: VecDeque<f32>,
    /// Half a frame the last push ended with.
    partial: Option<f32>,
    target_frames: f64,
    capacity_frames: usize,
    fade_frames: usize,
    state: State,
    /// Fade gain, 0 to 1.
    fade: f32,
    /// Position between the first two buffered frames, 0 to 1.
    phase: f64,
    average_fill: f64,
    gain: f32,
    /// Played at least once; silence before that is not missing.
    started: bool,
    gap_frames: u64,
    stats_frames: StatsFrames,
}

#[derive(Debug, Clone, Copy, Default)]
struct StatsFrames {
    missing: u64,
    longest_gap: u64,
    dropouts: u32,
    overflow: u64,
}

impl Pacer {
    pub fn new(settings: PacerSettings) -> Self {
        let target_frames = settings.buffer.as_secs_f64() * f64::from(settings.source_rate);
        let fade_frames = (FADE.as_secs_f64() * f64::from(settings.output_rate)).round() as usize;
        Self {
            settings,
            buffer: VecDeque::new(),
            partial: None,
            target_frames,
            capacity_frames: (2.0 * target_frames).ceil() as usize,
            fade_frames: fade_frames.max(1),
            state: State::Waiting,
            fade: 0.0,
            phase: 0.0,
            average_fill: target_frames,
            gain: 10f32.powf(settings.gain_db / 20.0),
            started: false,
            gap_frames: 0,
            stats_frames: StatsFrames::default(),
        }
    }

    /// Frames waiting at the source rate.
    pub fn buffered_frames(&self) -> usize {
        self.buffer.len() / CHANNELS
    }

    pub fn is_playing(&self) -> bool {
        self.state == State::Playing
    }

    /// Takes interleaved stereo samples from the phone. A trailing half
    /// frame waits for its other half; a full buffer drops its oldest
    /// frames.
    pub fn push(&mut self, samples: &[f32]) {
        let mut samples = samples;
        if let Some(left) = self.partial.take() {
            match samples.split_first() {
                Some((right, rest)) => {
                    self.buffer.push_back(left);
                    self.buffer.push_back(*right);
                    samples = rest;
                }
                None => {
                    self.partial = Some(left);
                    return;
                }
            }
        }
        let whole = samples.len() - samples.len() % CHANNELS;
        self.buffer.extend(&samples[..whole]);
        if whole < samples.len() {
            self.partial = Some(samples[whole]);
        }
        let excess = self.buffered_frames().saturating_sub(self.capacity_frames);
        if excess > 0 {
            self.buffer.drain(..excess * CHANNELS);
            self.stats_frames.overflow += excess as u64;
        }
    }

    /// Fills `output` (interleaved stereo at the output rate) completely,
    /// with silence where the buffer has nothing.
    pub fn pull(&mut self, output: &mut [f32]) {
        let (frames, rest) = output.as_chunks_mut::<CHANNELS>();
        for frame in frames {
            let (left, right) = self.next_frame();
            frame[0] = left;
            frame[1] = right;
        }
        rest.fill(0.0);
    }

    /// What went missing since the last call, for the log once a minute.
    pub fn take_stats(&mut self) -> PacerStats {
        let frames = std::mem::take(&mut self.stats_frames);
        let output = |frames: u64| {
            Duration::from_secs_f64(frames as f64 / f64::from(self.settings.output_rate))
        };
        let source = |frames: u64| {
            Duration::from_secs_f64(frames as f64 / f64::from(self.settings.source_rate))
        };
        PacerStats {
            missing: output(frames.missing),
            longest_gap: output(frames.longest_gap.max(self.gap_frames)),
            dropouts: frames.dropouts,
            overflow: source(frames.overflow),
        }
    }

    /// Source frames one output frame advances by, with the correction.
    pub fn step(&self) -> f64 {
        let nominal = f64::from(self.settings.source_rate) / f64::from(self.settings.output_rate);
        let error = (self.average_fill - self.target_frames) / self.target_frames.max(1.0);
        // Full correction at a quarter of the target off.
        let correction = (error * 4.0 * MAX_CORRECTION).clamp(-MAX_CORRECTION, MAX_CORRECTION);
        nominal * (1.0 + correction)
    }

    fn next_frame(&mut self) -> (f32, f32) {
        self.follow_fill();
        if self.state == State::Waiting {
            if (self.buffered_frames() as f64) < self.target_frames / 2.0 {
                self.count_gap();
                return (0.0, 0.0);
            }
            self.state = State::Playing;
            self.started = true;
            self.end_gap();
        }
        // Two frames to interpolate between, plus the fade-out's length.
        let needed = 2 + self.fade_ahead();
        if self.buffered_frames() < needed {
            if self.fade <= 0.0 || self.buffered_frames() < 2 {
                self.run_dry();
                return (0.0, 0.0);
            }
            self.fade = (self.fade - 1.0 / self.fade_frames as f32).max(0.0);
        } else if self.fade < 1.0 {
            self.fade = (self.fade + 1.0 / self.fade_frames as f32).min(1.0);
        }
        let (left, right) = self.interpolate();
        self.advance();
        let level = self.fade * self.gain;
        (limit(left * level), limit(right * level))
    }

    /// Source frames the rest of a fade-out takes.
    fn fade_ahead(&self) -> usize {
        let output_frames = (self.fade * self.fade_frames as f32).ceil() as f64;
        (output_frames * self.step()).ceil() as usize
    }

    fn interpolate(&self) -> (f32, f32) {
        let t = self.phase as f32;
        let at = |index: usize| self.buffer[index];
        let left = at(0) + (at(2) - at(0)) * t;
        let right = at(1) + (at(3) - at(1)) * t;
        (left, right)
    }

    fn advance(&mut self) {
        self.phase += self.step();
        let whole = self.phase.floor();
        self.phase -= whole;
        let frames = (whole as usize).min(self.buffered_frames());
        self.buffer.drain(..frames * CHANNELS);
    }

    fn run_dry(&mut self) {
        self.state = State::Waiting;
        self.fade = 0.0;
        self.stats_frames.dropouts += 1;
        self.count_gap();
    }

    fn count_gap(&mut self) {
        // Before the first sound there is nothing to miss.
        if !self.started {
            return;
        }
        self.gap_frames += 1;
        self.stats_frames.missing += 1;
    }

    fn end_gap(&mut self) {
        self.stats_frames.longest_gap = self.stats_frames.longest_gap.max(self.gap_frames);
        self.gap_frames = 0;
    }

    fn follow_fill(&mut self) {
        let frames_per_average = FILL_AVERAGE.as_secs_f64() * f64::from(self.settings.output_rate);
        let alpha = 1.0 / frames_per_average;
        // Only while playing: a gap would pull the average down and make
        // the restart too slow.
        if self.state == State::Playing {
            self.average_fill += (self.buffered_frames() as f64 - self.average_fill) * alpha;
        }
    }
}

/// Unchanged below the knee, then bent smoothly towards [`LIMITER_CEILING`].
pub fn limit(sample: f32) -> f32 {
    let magnitude = sample.abs();
    if magnitude <= LIMITER_KNEE {
        return sample;
    }
    let room = LIMITER_CEILING - LIMITER_KNEE;
    let bent = LIMITER_KNEE + room * ((magnitude - LIMITER_KNEE) / room).tanh();
    bent.copysign(sample)
}

#[cfg(test)]
#[path = "pacer_tests.rs"]
mod tests;
