use std::time::Duration;

use super::*;

const OUTPUT_RATE: u32 = 48_000;
const PHONE_RATE: u32 = 44_100;
/// The mixer's ring is topped up in steps of this.
const PULL_FRAMES: usize = 480;

fn settings(buffer_ms: u64, gain_db: f32) -> PacerSettings {
    PacerSettings {
        source_rate: PHONE_RATE,
        output_rate: OUTPUT_RATE,
        buffer: Duration::from_millis(buffer_ms),
        gain_db,
    }
}

/// A phone sending a constant left/right level in bursts, on its own clock.
struct Phone {
    /// 1.001 is a phone clock 0.1 % fast.
    clock: f64,
    burst: Duration,
    /// Bursts sent so far, one every `burst` of wall time.
    bursts: u64,
    /// Frames sent so far.
    frames: u64,
    /// (from, to) in seconds of wall time with nothing arriving.
    gap: Option<(f64, f64)>,
    level: (f32, f32),
}

impl Phone {
    fn new() -> Self {
        Self {
            clock: 1.0,
            burst: Duration::from_millis(140),
            bursts: 0,
            frames: 0,
            gap: None,
            level: (0.25, -0.25),
        }
    }

    /// Everything the phone has sent by `now` (wall seconds).
    fn deliver(&mut self, now: f64, pacer: &mut Pacer) {
        let burst = self.burst.as_secs_f64();
        loop {
            let due = (self.bursts + 1) as f64 * burst;
            if due > now {
                return;
            }
            let in_gap = self.gap.is_some_and(|(from, to)| due >= from && due < to);
            // A fast clock makes more frames in the same wall time.
            let total = (due * f64::from(PHONE_RATE) * self.clock).round() as u64;
            let frames = (total - self.frames) as usize;
            self.frames = total;
            self.bursts += 1;
            if !in_gap {
                let mut samples = Vec::with_capacity(frames * 2);
                for _ in 0..frames {
                    samples.push(self.level.0);
                    samples.push(self.level.1);
                }
                // During a gap the phone's sound is lost, not late.
                pacer.push(&samples);
            }
        }
    }
}

/// Runs the output for `seconds`, returning every output sample.
fn run(pacer: &mut Pacer, phone: &mut Phone, from: f64, seconds: f64) -> Vec<f32> {
    let pulls = (seconds * f64::from(OUTPUT_RATE) / PULL_FRAMES as f64).round() as usize;
    let mut output = Vec::with_capacity(pulls * PULL_FRAMES * 2);
    let mut chunk = vec![0.0; PULL_FRAMES * 2];
    for pull in 0..pulls {
        let now = from + (pull * PULL_FRAMES) as f64 / f64::from(OUTPUT_RATE);
        phone.deliver(now, pacer);
        pacer.pull(&mut chunk);
        output.extend_from_slice(&chunk);
    }
    output
}

fn largest_jump(samples: &[f32]) -> f32 {
    samples
        .as_chunks::<2>()
        .0
        .iter()
        .map(|frame| frame[0])
        .collect::<Vec<_>>()
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn bursts_shorter_than_the_buffer_play_without_a_pause() {
    let mut pacer = Pacer::new(settings(500, 0.0));
    let mut phone = Phone::new();
    run(&mut pacer, &mut phone, 0.0, 5.0);
    pacer.take_stats();
    let output = run(&mut pacer, &mut phone, 5.0, 60.0);
    let stats = pacer.take_stats();
    assert_eq!(stats.dropouts, 0, "{stats:?}");
    assert_eq!(stats.missing, Duration::ZERO);
    assert_eq!(stats.overflow, Duration::ZERO);
    assert!(output
        .as_chunks::<2>()
        .0
        .iter()
        .all(|frame| (frame[0] - 0.25).abs() < 1e-6 && (frame[1] + 0.25).abs() < 1e-6));
}

#[test]
fn a_gap_longer_than_the_buffer_is_one_pause_with_fades() {
    let mut pacer = Pacer::new(settings(500, 0.0));
    let mut phone = Phone::new();
    phone.gap = Some((10.0, 10.6));
    run(&mut pacer, &mut phone, 0.0, 5.0);
    pacer.take_stats();
    let output = run(&mut pacer, &mut phone, 5.0, 15.0);
    let stats = pacer.take_stats();
    assert_eq!(stats.dropouts, 1, "{stats:?}");
    assert!(stats.missing > Duration::ZERO);
    assert!(stats.longest_gap > Duration::from_millis(100), "{stats:?}");
    assert!(stats.longest_gap <= stats.missing);
    // Down and up within FADE: no step larger than 0.25 over the fade.
    let fade_frames = (FADE.as_secs_f64() * f64::from(OUTPUT_RATE)) as f32;
    assert!(
        largest_jump(&output) <= 0.25 / fade_frames * 1.5,
        "{}",
        largest_jump(&output)
    );
    // Silence somewhere, full level again at the end.
    assert!(output
        .as_chunks::<2>()
        .0
        .iter()
        .any(|frame| frame[0] == 0.0));
    let last = &output[output.len() - 2..];
    assert!((last[0] - 0.25).abs() < 1e-6);
}

#[test]
fn playing_starts_again_only_at_half_the_buffer() {
    let mut pacer = Pacer::new(settings(500, 0.0));
    // 200 ms is below half of 500 ms: nothing plays.
    pacer.push(&vec![0.5; (PHONE_RATE as usize / 5) * 2]);
    let mut chunk = vec![1.0; PULL_FRAMES * 2];
    pacer.pull(&mut chunk);
    assert!(chunk.iter().all(|sample| *sample == 0.0));
    assert!(!pacer.is_playing());
    // Before the first sound nothing counts as missing.
    assert_eq!(pacer.take_stats(), PacerStats::default());
    pacer.push(&vec![0.5; (PHONE_RATE as usize / 10) * 2]);
    pacer.pull(&mut chunk);
    assert!(pacer.is_playing());
    // It fades in from silence.
    assert!(chunk[0].abs() < 0.01);
    assert!((chunk[chunk.len() - 2] - 0.5).abs() < 1e-6);
}

#[test]
fn from_the_start_on_there_is_no_dropout() {
    let mut pacer = Pacer::new(settings(500, 0.0));
    let mut phone = Phone::new();
    // Until it plays, then the feeder's 120 ms ring in one go, then real
    // time, as on carnine-pc.
    let mut now = 0.0;
    let mut chunk = vec![0.0; PULL_FRAMES * 2];
    while !pacer.is_playing() {
        phone.deliver(now, &mut pacer);
        pacer.pull(&mut chunk);
        now += PULL_FRAMES as f64 / f64::from(OUTPUT_RATE);
    }
    let mut ring = vec![0.0; 5_760 * 2];
    pacer.pull(&mut ring);
    run(&mut pacer, &mut phone, now, 60.0);
    let stats = pacer.take_stats();
    assert_eq!(stats.dropouts, 0, "{stats:?}");
}

#[test]
fn a_phone_clock_off_by_a_tenth_percent_is_followed() {
    for clock in [1.001, 0.999] {
        let mut pacer = Pacer::new(settings(500, 0.0));
        let mut phone = Phone::new();
        phone.clock = clock;
        run(&mut pacer, &mut phone, 0.0, 30.0);
        pacer.take_stats();
        run(&mut pacer, &mut phone, 30.0, 600.0);
        let stats = pacer.take_stats();
        assert_eq!(stats.dropouts, 0, "clock {clock}: {stats:?}");
        assert_eq!(stats.overflow, Duration::ZERO, "clock {clock}: {stats:?}");
        let fill = pacer.buffered_frames() as f64 / f64::from(PHONE_RATE);
        assert!((0.2..=0.9).contains(&fill), "clock {clock}: fill {fill}");
    }
}

#[test]
fn the_correction_is_small_and_bounded() {
    let pacer = Pacer::new(settings(500, 0.0));
    let nominal = f64::from(PHONE_RATE) / f64::from(OUTPUT_RATE);
    assert!(
        (pacer.step() - nominal).abs() < 1e-12,
        "on target: no correction"
    );
    let mut full = Pacer::new(settings(500, 0.0));
    full.average_fill = full.target_frames * 10.0;
    assert!((full.step() / nominal - 1.0 - MAX_CORRECTION).abs() < 1e-12);
    let mut empty = Pacer::new(settings(500, 0.0));
    empty.average_fill = 0.0;
    assert!((empty.step() / nominal - 1.0 + MAX_CORRECTION).abs() < 1e-12);
}

#[test]
fn half_frames_wait_and_left_stays_left() {
    let mut pacer = Pacer::new(settings(100, 0.0));
    let frames = PHONE_RATE as usize / 10;
    let mut samples = Vec::new();
    for _ in 0..frames {
        samples.extend([0.25, -0.25]);
    }
    // Split mid-frame, as a capture read can.
    let (first, second) = samples.split_at(samples.len() / 2 + 1);
    pacer.push(first);
    pacer.push(&[]);
    pacer.push(second);
    assert_eq!(pacer.buffered_frames(), frames);
    let mut chunk = vec![0.0; PULL_FRAMES * 2];
    // The first chunk fades in.
    pacer.pull(&mut chunk);
    pacer.pull(&mut chunk);
    for frame in chunk.as_chunks::<2>().0.iter() {
        assert!(
            (frame[0] - 0.25).abs() < 1e-6 && (frame[1] + 0.25).abs() < 1e-6,
            "{frame:?}"
        );
    }
}

#[test]
fn a_full_buffer_drops_the_oldest_and_says_so() {
    let mut pacer = Pacer::new(settings(100, 0.0));
    let second = PHONE_RATE as usize;
    pacer.push(&vec![0.1; second * 2]);
    // Twice the target is kept: 200 ms of the second.
    assert_eq!(pacer.buffered_frames(), second / 5);
    let stats = pacer.take_stats();
    assert!(
        (stats.overflow.as_secs_f64() - 0.8).abs() < 0.001,
        "{stats:?}"
    );
}

#[test]
fn an_odd_output_slice_ends_in_silence() {
    let mut pacer = Pacer::new(settings(100, 0.0));
    pacer.push(&vec![0.5; PHONE_RATE as usize / 5 * 2]);
    let mut output = vec![1.0; 5];
    pacer.pull(&mut output);
    assert_eq!(output[4], 0.0);
}

#[test]
fn gain_is_applied_and_full_scale_stays_below_one() {
    let mut pacer = Pacer::new(settings(100, 10.0));
    let mut phone = Phone::new();
    phone.level = (0.1, -1.0);
    run(&mut pacer, &mut phone, 0.0, 1.0);
    let output = run(&mut pacer, &mut phone, 1.0, 1.0);
    let frame = &output[output.len() - 2..];
    // +10 dB is 3.16 times; 0.316 is below the knee and stays exact.
    assert!((frame[0] - 0.1 * 10f32.powf(0.5)).abs() < 1e-5, "{frame:?}");
    assert!(
        frame[1] < -0.95 && frame[1] >= -LIMITER_CEILING,
        "{frame:?}"
    );
}

#[test]
fn the_limiter_bends_only_above_the_knee() {
    for sample in [0.0, 0.3, -0.5, 0.8, -0.8] {
        assert_eq!(limit(sample), sample);
    }
    let mut previous = limit(0.8);
    for step in 1..=400 {
        let sample = 0.8 + step as f32 * 0.01;
        let limited = limit(sample);
        assert!(
            limited <= LIMITER_CEILING && limited >= previous,
            "{sample} → {limited}"
        );
        assert_eq!(limit(-sample), -limited);
        previous = limited;
    }
}
