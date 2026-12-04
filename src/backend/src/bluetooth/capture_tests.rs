use std::collections::VecDeque;
use std::time::{Duration, Instant};

use anyhow::{bail, Result};
use ringbuf::traits::Consumer;

use super::*;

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
        buffer: Duration::from_millis(100),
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

/// Plays the ring like the mixer would, 48000 frames a second, until
/// `done` or the time is up. An empty ring plays silence.
fn drain(consumer: &mut HeapCons<f32>, limit: Duration, done: impl Fn() -> bool) -> Vec<f32> {
    let start = Instant::now();
    let mut played = Vec::new();
    while start.elapsed() < limit && !done() {
        let due = (start.elapsed().as_secs_f64() * 48_000.0) as usize * 2;
        while played.len() < due {
            match consumer.try_pop() {
                Some(sample) => played.push(sample),
                None => played.push(0.0),
            }
        }
        std::thread::sleep(Duration::from_millis(2));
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
    let (source, mut consumer) = PhoneSource::start(Box::new(device), 2, settings()).unwrap();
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
    assert!(
        full.len() > 20_000,
        "most of it played at full level: {}",
        full.len()
    );
    assert!(full.iter().all(|frame| (frame[1] + 0.25).abs() < 1e-6));
    assert!(played.len().is_multiple_of(2));
    source.stop().unwrap();
}

#[test]
fn stopping_does_not_wait_for_the_phone() {
    let device = FakeDevice {
        reads: VecDeque::new(),
        idle_forever: true,
        clock: None,
    };
    let (source, _consumer) = PhoneSource::start(Box::new(device), 2, settings()).unwrap();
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
    let (source, mut consumer) = PhoneSource::start(Box::new(device), 2, settings()).unwrap();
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
