use std::collections::VecDeque;
use std::time::{Duration, Instant};

use anyhow::{bail, Result};
use ringbuf::traits::{Consumer, Observer};

use super::*;

/// The output period, as the cpal engine uses by default.
const PERIOD: Duration = Duration::from_millis(50);

/// Hands out scripted reads, then fails like a removed PCM.
struct FakeDevice {
    reads: VecDeque<Vec<i16>>,
    /// Waits like a device with nothing to give, until stopped.
    idle_forever: bool,
    /// Start of the phone's timeline and samples sent since.
    clock: Option<(Instant, u64)>,
}

impl CaptureDevice for FakeDevice {
    fn read(&mut self, buffer: &mut [i16]) -> Result<usize> {
        match self.reads.pop_front() {
            Some(read) => {
                // In real time, as a phone sends it (48 kHz stereo), on a
                // timeline so that late wake-ups do not add up.
                let (start, sent) = self.clock.get_or_insert((Instant::now(), 0));
                *sent += read.len() as u64;
                let due = *start + Duration::from_micros(*sent * 1_000_000 / 96_000);
                std::thread::sleep(due.saturating_duration_since(Instant::now()));
                buffer[..read.len()].copy_from_slice(&read);
                Ok(read.len())
            }
            None if self.idle_forever => {
                std::thread::sleep(READ_WAIT);
                Ok(0)
            }
            None => bail!("PCM removed"),
        }
    }
}

fn settings() -> PacerSettings {
    PacerSettings {
        source_rate: 48_000,
        output_rate: 48_000,
        // As configured by default; it has to be more than the ring.
        buffer: Duration::from_millis(500),
        gain_db: 0.0,
    }
}

/// `frames` stereo frames of left `l`, right `r`, in reads of 2400 samples.
fn reads(frames: usize, l: i16, r: i16) -> VecDeque<Vec<i16>> {
    let mut samples = Vec::with_capacity(frames * 2);
    for _ in 0..frames {
        samples.extend([l, r]);
    }
    samples.chunks(2_400).map(<[i16]>::to_vec).collect()
}

/// Plays the ring like the cpal output does: a whole period (2400 frames
/// at 48 kHz) at once, period after period in real time, until `done` or
/// the time is up. What the ring lacks plays as silence. Taking a little
/// every 2 ms instead hid that a 40 ms ring cannot serve 50 ms periods.
fn drain(consumer: &mut HeapCons<f32>, limit: Duration, done: impl Fn() -> bool) -> Vec<f32> {
    let period_frames = (PERIOD.as_secs_f64() * 48_000.0) as usize;
    let start = Instant::now();
    let mut played = Vec::new();
    let mut periods = 0u32;
    while start.elapsed() < limit && !done() {
        // Whole frames only, as the mixer takes them: popping on after an
        // empty ring can catch half a frame the feeder is pushing and swap
        // left and right from then on (seen under load).
        for _ in 0..period_frames {
            if consumer.occupied_len() >= 2 {
                played.push(consumer.try_pop().unwrap());
                played.push(consumer.try_pop().unwrap());
            } else {
                played.extend([0.0, 0.0]);
            }
        }
        periods += 1;
        let next = start + PERIOD * periods;
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    played
}

#[test]
fn the_phone_reaches_the_mixer_ring_left_and_right_in_place() {
    // 0.5 s of phone sound, then the PCM goes away.
    let device = FakeDevice {
        reads: reads(24_000, 16_384, -8_192),
        idle_forever: false,
        clock: None,
    };
    let (source, mut consumer) =
        PhoneSource::start(Box::new(device), 2, settings(), PERIOD).unwrap();
    let source = Box::new(source);
    let played = drain(&mut consumer, Duration::from_secs(5), || {
        source.is_finished()
    });
    assert!(source.is_finished(), "the source ends after its last sound");
    let full: Vec<&[f32; 2]> = played
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|frame| (frame[0] - 0.5).abs() < 1e-6)
        .collect();
    // 24000 frames were sent: all but the fades play at full level.
    assert!(
        full.len() > 22_000,
        "most of it played at full level: {} (played {} frames, {} not silent, first values {:?})",
        full.len(),
        played.len() / 2,
        played
            .as_chunks::<2>()
            .0
            .iter()
            .filter(|frame| frame[0] != 0.0)
            .count(),
        played
            .as_chunks::<2>()
            .0
            .iter()
            .find(|frame| frame[0] != 0.0)
    );
    assert!(full.iter().all(|frame| (frame[1] + 0.25).abs() < 1e-6));
    assert!(played.len().is_multiple_of(2));
    source.stop().unwrap();
}

#[test]
fn a_phone_that_keeps_sending_plays_without_gaps_in_whole_periods() {
    // 2 s of phone sound in reads of 25 ms, played in 50 ms periods.
    let device = FakeDevice {
        reads: reads(96_000, 16_384, -8_192),
        idle_forever: true,
        clock: None,
    };
    let (source, mut consumer) =
        PhoneSource::start(Box::new(device), 2, settings(), PERIOD).unwrap();
    let played = drain(&mut consumer, Duration::from_millis(1_600), || false);
    Box::new(source).stop().unwrap();
    // From the first full frame on, nothing is missing.
    let lefts: Vec<f32> = played
        .as_chunks::<2>()
        .0
        .iter()
        .map(|frame| frame[0])
        .collect();
    let first = lefts
        .iter()
        .position(|left| (left - 0.5).abs() < 1e-6)
        .expect("the phone was heard");
    let silent = lefts[first..].iter().filter(|left| **left == 0.0).count();
    assert_eq!(silent, 0, "gaps after {} frames heard", lefts.len() - first);
}

#[test]
fn the_ring_holds_more_than_two_output_periods() {
    for period in [5, 50, 100, 500] {
        let period = Duration::from_millis(period);
        assert!(ring_fill(period) > 2 * period, "{period:?}");
    }
}

#[test]
fn stopping_does_not_wait_for_the_phone() {
    let device = FakeDevice {
        reads: VecDeque::new(),
        idle_forever: true,
        clock: None,
    };
    let (source, _consumer) = PhoneSource::start(Box::new(device), 2, settings(), PERIOD).unwrap();
    std::thread::sleep(Duration::from_millis(50));
    let started = Instant::now();
    Box::new(source).stop().unwrap();
    assert!(started.elapsed() < READ_WAIT * 3, "{:?}", started.elapsed());
}

#[test]
fn a_phone_that_never_sent_anything_ends_when_its_pcm_goes() {
    let device = FakeDevice {
        reads: VecDeque::new(),
        idle_forever: false,
        clock: None,
    };
    let (source, mut consumer) =
        PhoneSource::start(Box::new(device), 2, settings(), PERIOD).unwrap();
    let played = drain(&mut consumer, Duration::from_secs(2), || {
        source.is_finished()
    });
    assert!(source.is_finished());
    assert!(played.iter().all(|sample| *sample == 0.0));
}

#[test]
fn mono_plays_on_both_sides_and_extra_channels_are_left_out() {
    let mut out = Vec::new();
    to_stereo_f32(&[16_384, -32_768], 1, &mut out);
    assert_eq!(out, [0.5, 0.5, -1.0, -1.0]);
    to_stereo_f32(&[16_384, -16_384, 1, 2, 8_192, 0, 3, 4], 4, &mut out);
    assert_eq!(out, [0.5, -0.5, 0.25, 0.0]);
}

#[test]
fn the_last_chunk_with_the_fade_out_reaches_the_ring() {
    // The capture is over with 0.3 s still in the pacer, and the feeder
    // takes it all in one go, as it does when it wakes late (CI
    // 12.12.2026): that chunk holds the rest and its fade-out and must not
    // be dropped.
    let mut pacer = Pacer::new(settings());
    let mut samples = Vec::new();
    for _ in 0..14_400 {
        samples.extend([0.5f32, -0.25]);
    }
    pacer.push(&samples);
    let pacer = Mutex::new(pacer);
    let fill_frames = 24_000;
    let (producer, mut consumer) = HeapRb::<f32>::new(2 * fill_frames * CHANNELS).split();
    let (stop, ended, finished) = (
        AtomicBool::new(false),
        AtomicBool::new(true),
        AtomicBool::new(false),
    );
    let mut played = Vec::new();
    thread::scope(|scope| {
        scope.spawn(|| feed_loop(producer, fill_frames, &pacer, &stop, &ended, &finished));
        let start = Instant::now();
        while !(finished.load(Ordering::Acquire) && consumer.is_empty()) {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "the feeder never finished"
            );
            while let Some(sample) = consumer.try_pop() {
                played.push(sample);
            }
            thread::sleep(Duration::from_millis(1));
        }
        stop.store(true, Ordering::Release);
    });
    let frames = played.as_chunks::<2>().0;
    let sounding = frames.iter().filter(|frame| frame[0] != 0.0).count();
    let fading = frames
        .iter()
        .filter(|frame| frame[0] != 0.0 && (frame[0] - 0.5).abs() > 1e-6)
        .count();
    assert!(
        sounding > 14_000,
        "the rest played: {sounding} of 14400 frames"
    );
    // 10 ms in and 10 ms out at 48 kHz; without the last chunk the fade-out
    // was missing and the end cut off hard.
    assert!(fading > 800, "faded in and out: {fading} frames");
    let last = frames.iter().rev().find(|frame| frame[0] != 0.0).unwrap();
    assert!(last[0] < 0.05, "the end fades out: last value {}", last[0]);
}
