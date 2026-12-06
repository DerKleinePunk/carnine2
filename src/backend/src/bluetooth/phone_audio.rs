//! Follows bluealsa's phone streams and plays the one that runs (#225).
//! A connected phone has its PCM all the time; only when sound flows
//! (`Running`) does it become a source, so connecting alone never pauses
//! the own music. One phone plays at a time: the last one that started.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::sync::mpsc;
use tracing::{info, warn};

use super::avrcp::DbusRemote;
use super::bluealsa::{alsa_device, PcmEvent, PhonePcm};
use super::capture::{AlsaCapture, PhoneSource};
use super::pacer::PacerSettings;
use crate::audio_engine::{StreamSource, StreamStart};
use crate::config::BluetoothConfig;
use crate::media_player::MediaPlayer;

/// Where a running phone goes: the player, or a test.
pub trait PhoneOutput: Send + Sync + 'static {
    fn start(&self, pcm: &PhonePcm) -> Result<()>;
    fn stop(&self);
}

/// Which phone streams exist and which one plays.
#[derive(Default)]
pub struct Follower {
    pcms: HashMap<String, PhonePcm>,
    /// Path of the PCM playing now.
    playing: Option<String>,
}

impl Follower {
    pub fn handle(&mut self, event: PcmEvent, output: &dyn PhoneOutput) {
        match event {
            PcmEvent::Added(pcm) => {
                let running = pcm.running;
                let path = pcm.path.clone();
                self.pcms.insert(path.clone(), pcm);
                if running {
                    self.play(&path, output);
                }
            }
            PcmEvent::Running { path, running } => {
                if let Some(pcm) = self.pcms.get_mut(&path) {
                    pcm.running = running;
                } else {
                    return;
                }
                if running {
                    if self.playing.as_deref() != Some(path.as_str()) {
                        self.play(&path, output);
                    }
                } else if self.playing.as_deref() == Some(path.as_str()) {
                    self.quiet(output);
                }
            }
            PcmEvent::Removed { path } => {
                self.pcms.remove(&path);
                if self.playing.as_deref() == Some(path.as_str()) {
                    self.quiet(output);
                }
            }
            PcmEvent::AllRemoved => {
                self.pcms.clear();
                if self.playing.is_some() {
                    self.quiet(output);
                }
            }
        }
    }

    /// Path of the PCM playing now.
    pub fn playing(&self) -> Option<&str> {
        self.playing.as_deref()
    }

    fn play(&mut self, path: &str, output: &dyn PhoneOutput) {
        let Some(pcm) = self.pcms.get(path) else {
            return;
        };
        // The player replaces a phone that still plays.
        match output.start(pcm) {
            Ok(()) => self.playing = Some(path.to_owned()),
            Err(error) => {
                warn!(error = %format!("{error:#}"), address = %pcm.address, "phone: not played");
                self.playing = None;
            }
        }
    }

    fn quiet(&mut self, output: &dyn PhoneOutput) {
        self.playing = None;
        output.stop();
    }
}

/// Runs the follower on its own thread: starting and stopping wait for
/// fades and for ALSA, which must not hold up the async runtime.
pub fn spawn(mut events: mpsc::Receiver<PcmEvent>, output: Arc<dyn PhoneOutput>) {
    let started = std::thread::Builder::new()
        .name("phone-audio".into())
        .spawn(move || follow(|| events.blocking_recv(), output.as_ref()));
    if let Err(error) = started {
        warn!(%error, "phone: no thread for the phone's sound");
    }
}

/// Handles events until there are none. A panic while handling one is
/// logged and the next event handled: one panic used to end the thread,
/// and with it the phone's sound until the backend restarted (carnine-pc
/// 04.12.2026).
pub(crate) fn follow(mut next: impl FnMut() -> Option<PcmEvent>, output: &dyn PhoneOutput) {
    let mut follower = Follower::default();
    while let Some(event) = next() {
        let handled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            follower.handle(event.clone(), output)
        }));
        if let Err(panic) = handled {
            let message = panic
                .downcast_ref::<&str>()
                .map(|text| text.to_string())
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            tracing::error!(?event, %message, "phone: handling an event panicked; going on");
        }
    }
    if follower.playing().is_some() {
        output.stop();
    }
}

/// The phone through the player's mixer, captured from bluealsa.
/// The name of the phone with an address, as BlueZ knows it.
pub type NameLookup = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

pub struct PlayerOutput {
    player: Arc<MediaPlayer>,
    names: Option<NameLookup>,
    /// Sets the phone to full volume when it starts playing.
    remote: Option<DbusRemote>,
    buffer: Duration,
    gain_db: f32,
}

impl PlayerOutput {
    pub fn new(
        player: Arc<MediaPlayer>,
        remote: Option<DbusRemote>,
        names: Option<NameLookup>,
        config: &BluetoothConfig,
    ) -> Self {
        Self {
            player,
            names,
            remote,
            buffer: Duration::from_millis(u64::from(config.buffer_ms)),
            gain_db: config.phone_gain_db,
        }
    }

    fn stream_start(&self, pcm: &PhonePcm) -> StreamStart {
        let pcm = pcm.clone();
        let (buffer, gain_db) = (self.buffer, self.gain_db);
        Box::new(move |output_rate| {
            let device = alsa_device(&pcm);
            let capture = AlsaCapture::open(&device, pcm.rate, pcm.channels)?;
            let settings = PacerSettings {
                source_rate: pcm.rate,
                output_rate,
                buffer,
                gain_db,
            };
            let (source, consumer) = PhoneSource::start(
                Box::new(capture),
                usize::from(pcm.channels),
                settings,
                Duration::from_millis(u64::from(crate::cpal_audio_engine::period_milliseconds())),
            )?;
            info!(%device, rate = pcm.rate, output_rate, buffer_ms = buffer.as_millis() as u64, gain_db, "phone: capturing");
            Ok((Box::new(source) as Box<dyn StreamSource>, consumer))
        })
    }
}

impl PhoneOutput for PlayerOutput {
    fn start(&self, pcm: &PhonePcm) -> Result<()> {
        let name = self
            .names
            .as_ref()
            .and_then(|names| names(&pcm.address))
            .unwrap_or_else(|| pcm.address.clone());
        self.player
            .start_phone(self.stream_start(pcm), &pcm.address, &name)?;
        if let Some(remote) = &self.remote {
            remote.full_volume(&pcm.address);
        }
        Ok(())
    }

    fn stop(&self) {
        self.player.stop_phone();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use anyhow::bail;

    use super::*;

    #[derive(Default)]
    struct Recorder {
        calls: Mutex<Vec<String>>,
        fail: Mutex<bool>,
    }

    impl PhoneOutput for Recorder {
        fn start(&self, pcm: &PhonePcm) -> Result<()> {
            self.calls
                .lock()
                .unwrap()
                .push(format!("start {}", pcm.address));
            if *self.fail.lock().unwrap() {
                bail!("ALSA says no");
            }
            Ok(())
        }
        fn stop(&self) {
            self.calls.lock().unwrap().push("stop".into());
        }
    }

    impl Recorder {
        fn take(&self) -> Vec<String> {
            std::mem::take(&mut *self.calls.lock().unwrap())
        }
    }

    fn pcm(n: u8, running: bool) -> PhonePcm {
        PhonePcm {
            path: format!("/org/bluealsa/hci0/dev_AA_BB_CC_DD_EE_0{n}/a2dpsnk/source"),
            address: format!("AA:BB:CC:DD:EE:0{n}"),
            rate: 44_100,
            channels: 2,
            running,
        }
    }

    fn running(n: u8, running: bool) -> PcmEvent {
        PcmEvent::Running {
            path: pcm(n, false).path,
            running,
        }
    }

    /// Panics on the first start, works after.
    #[derive(Default)]
    struct Fragile {
        starts: Mutex<u32>,
        stops: Mutex<u32>,
    }

    impl PhoneOutput for Fragile {
        fn start(&self, _pcm: &PhonePcm) -> Result<()> {
            let mut starts = self.starts.lock().unwrap();
            *starts += 1;
            if *starts == 1 {
                drop(starts);
                panic!("no reactor running");
            }
            Ok(())
        }
        fn stop(&self) {
            *self.stops.lock().unwrap() += 1;
        }
    }

    #[test]
    fn a_panic_does_not_end_the_phones_sound() {
        let output = Fragile::default();
        let mut events = std::collections::VecDeque::from([
            PcmEvent::Added(pcm(1, true)),
            running(1, false),
            running(1, true),
        ]);
        follow(|| events.pop_front(), &output);
        assert_eq!(
            *output.starts.lock().unwrap(),
            2,
            "tried again after the panic"
        );
        // It played when the events ran out, so it is stopped.
        assert_eq!(*output.stops.lock().unwrap(), 1);
    }

    #[test]
    fn a_connected_phone_plays_only_once_its_sound_flows() {
        let (mut follower, output) = (Follower::default(), Recorder::default());
        follower.handle(PcmEvent::Added(pcm(1, false)), &output);
        assert!(output.take().is_empty(), "connecting alone plays nothing");
        follower.handle(running(1, true), &output);
        assert_eq!(output.take(), ["start AA:BB:CC:DD:EE:01"]);
        // A repeated "running" does not start it again.
        follower.handle(running(1, true), &output);
        assert!(output.take().is_empty());
        follower.handle(running(1, false), &output);
        assert_eq!(output.take(), ["stop"]);
        assert_eq!(follower.playing(), None);
    }

    #[test]
    fn a_phone_already_playing_at_start_plays() {
        let (mut follower, output) = (Follower::default(), Recorder::default());
        follower.handle(PcmEvent::Added(pcm(1, true)), &output);
        assert_eq!(output.take(), ["start AA:BB:CC:DD:EE:01"]);
    }

    #[test]
    fn the_phone_that_started_last_plays() {
        let (mut follower, output) = (Follower::default(), Recorder::default());
        follower.handle(PcmEvent::Added(pcm(1, true)), &output);
        follower.handle(PcmEvent::Added(pcm(2, false)), &output);
        output.take();
        follower.handle(running(2, true), &output);
        assert_eq!(output.take(), ["start AA:BB:CC:DD:EE:02"]);
        // The first one stopping no longer stops anything.
        follower.handle(running(1, false), &output);
        assert!(output.take().is_empty());
        assert_eq!(follower.playing(), Some(pcm(2, false).path.as_str()));
    }

    #[test]
    fn a_phone_going_away_stops_and_others_do_not() {
        let (mut follower, output) = (Follower::default(), Recorder::default());
        follower.handle(PcmEvent::Added(pcm(1, true)), &output);
        follower.handle(PcmEvent::Added(pcm(2, false)), &output);
        output.take();
        follower.handle(
            PcmEvent::Removed {
                path: pcm(2, false).path,
            },
            &output,
        );
        assert!(output.take().is_empty());
        follower.handle(
            PcmEvent::Removed {
                path: pcm(1, false).path,
            },
            &output,
        );
        assert_eq!(output.take(), ["stop"]);
        // Unknown paths are ignored.
        follower.handle(running(3, true), &output);
        assert!(output.take().is_empty());
    }

    #[test]
    fn bluealsa_going_away_stops_the_phone() {
        let (mut follower, output) = (Follower::default(), Recorder::default());
        follower.handle(PcmEvent::AllRemoved, &output);
        assert!(output.take().is_empty(), "nothing played, nothing to stop");
        follower.handle(PcmEvent::Added(pcm(1, true)), &output);
        output.take();
        follower.handle(PcmEvent::AllRemoved, &output);
        assert_eq!(output.take(), ["stop"]);
        follower.handle(running(1, true), &output);
        assert!(output.take().is_empty(), "its PCM is gone with bluealsa");
    }

    #[test]
    fn a_phone_that_fails_to_start_is_tried_again_when_it_runs_again() {
        let (mut follower, output) = (Follower::default(), Recorder::default());
        *output.fail.lock().unwrap() = true;
        follower.handle(PcmEvent::Added(pcm(1, true)), &output);
        assert_eq!(follower.playing(), None);
        *output.fail.lock().unwrap() = false;
        follower.handle(running(1, false), &output);
        follower.handle(running(1, true), &output);
        assert_eq!(
            output.take(),
            ["start AA:BB:CC:DD:EE:01", "start AA:BB:CC:DD:EE:01"]
        );
        assert!(follower.playing().is_some());
    }
}
