//! The backend's own position: one hub holding the latest state, fed either by
//! a GPS mouse (NMEA over a serial device) or by replaying a recorded tour.

use std::io::{BufRead, BufReader};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime, TimeDelta};
use tokio::sync::watch;
use tracing::{error, info, warn};

use super::clock::ClockSetter;
use super::nmea::{self, Rmc, Sentence};
use super::track::TrackRecorder;
use crate::serial_line::{configure_line, set_blocking};

/// Pause between two replayed fixes when the recording gives no usable time.
const DEFAULT_REPLAY_INTERVAL: Duration = Duration::from_secs(1);
/// Gaps in a recording longer than this are shortened, so a receiver that
/// dropped out for minutes does not stall the demo.
const MAX_REPLAY_INTERVAL: Duration = Duration::from_secs(5);
/// Wait before reopening a serial device that vanished or failed.
const SERIAL_RETRY_INTERVAL: Duration = Duration::from_secs(3);
/// Receivers send an RMC once a second. This long without one, a fix that
/// was valid is given up (#363): a hung receiver blocks the read with its
/// device still there, and routes must not start from where it stopped.
const RMC_SILENCE: Duration = Duration::from_secs(5);
/// GPS week numbers wrap every 1024 weeks. A receiver whose firmware predates
/// a wrap reports a date 19.6 years too early, the time of day stays right.
const GPS_WEEK_ROLLOVER_WEEKS: i64 = 1024;
/// No receiver can report a date before this code was written; the system
/// clock may be further back on a device without RTC and network.
const EARLIEST_GPS_DATE: NaiveDate = match NaiveDate::from_ymd_opt(2026, 1, 1) {
    Some(date) => date,
    None => panic!("valid date"),
};

/// Where fixes come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    None,
    Serial,
    Replay,
}

/// One position report.
#[derive(Debug, Clone, PartialEq)]
pub struct Fix {
    /// `false` while the receiver has no valid position; the coordinates are
    /// then the last ones it reported and must not be shown.
    pub valid: bool,
    pub latitude: f64,
    pub longitude: f64,
    pub heading_degrees: Option<f64>,
    pub speed_mps: Option<f64>,
    pub accuracy_meters: Option<f64>,
    pub timestamp_utc_ms: Option<i64>,
}

/// What the hub currently knows.
#[derive(Debug, Clone, PartialEq)]
pub struct PositionState {
    pub source: SourceKind,
    /// `None` until the source delivered its first sentence.
    pub fix: Option<Fix>,
    /// Round of the replay tour now driving, from 1; 0 for the other sources
    /// and before the replay began. A map that dropped the tour's route
    /// takes it up again with the next round (trade fair mode).
    pub replay_lap: u32,
}

/// Latest position, shared with every stream. A `watch` channel fits: a slow
/// client only ever needs the newest fix, never a backlog.
#[derive(Debug, Clone)]
pub struct PositionHub {
    sender: watch::Sender<PositionState>,
    /// When the last fix was published, for [`Self::give_up_silent_fix`].
    last_report: Arc<Mutex<Option<Instant>>>,
}

impl PositionHub {
    pub fn new(source: SourceKind) -> Self {
        let (sender, _) = watch::channel(PositionState {
            source,
            fix: None,
            replay_lap: 0,
        });
        Self {
            sender,
            last_report: Arc::new(Mutex::new(None)),
        }
    }

    pub fn current(&self) -> PositionState {
        self.sender.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<PositionState> {
        self.sender.subscribe()
    }

    pub fn publish(&self, fix: Fix) {
        *self
            .last_report
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Instant::now());
        self.sender.send_modify(|state| state.fix = Some(fix));
    }

    /// The position is gone (#363): a valid fix becomes invalid. Its
    /// coordinates stay, unused, like after an RMC with status `V`. True if
    /// a valid fix was given up.
    pub fn lose_fix(&self) -> bool {
        self.sender
            .send_if_modified(|state| match state.fix.as_mut() {
                Some(fix) if fix.valid => {
                    fix.valid = false;
                    true
                }
                _ => false,
            })
    }

    /// Gives up a valid fix when no report came for `silence` up to `now`
    /// (#363). True if it did.
    pub fn give_up_silent_fix(&self, now: Instant, silence: Duration) -> bool {
        let silent = self
            .last_report
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .is_some_and(|last| now.saturating_duration_since(last) >= silence);
        silent && self.lose_fix()
    }

    pub(crate) fn start_replay_lap(&self) {
        self.sender
            .send_modify(|state| state.replay_lap = state.replay_lap.saturating_add(1));
    }
}

/// One replayed fix and how long to wait before it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplayStep {
    pub delay: Duration,
    pub fix: Fix,
}

/// Turns a recorded NMEA log into replay steps, one per `RMC` sentence, paced
/// by the recorded times. The HDOP of the preceding `GGA` goes into the fix.
pub fn replay_steps(log: &str) -> Vec<ReplayStep> {
    let mut steps = Vec::new();
    let mut hdop: Option<f64> = None;
    let mut previous_time: Option<NaiveTime> = None;
    for line in log.lines() {
        match nmea::parse_sentence(line) {
            Some(Sentence::Gga { hdop: value }) => hdop = value,
            Some(Sentence::Rmc(rmc)) => {
                let delay = match (previous_time, rmc.time) {
                    (Some(previous), Some(current)) => replay_delay(previous, current),
                    _ => DEFAULT_REPLAY_INTERVAL,
                };
                previous_time = rmc.time.or(previous_time);
                // Replayed fixes are stamped when sent (see run_replay).
                steps.push(ReplayStep {
                    delay: if steps.is_empty() {
                        Duration::ZERO
                    } else {
                        delay
                    },
                    fix: fix_from_rmc(&rmc, hdop, None),
                });
            }
            // A recorded loss of the fix carries no time to pace the tour by.
            Some(Sentence::NoFix) | None => {}
        }
    }
    steps
}

fn replay_delay(previous: NaiveTime, current: NaiveTime) -> Duration {
    let mut millis = (current - previous).num_milliseconds();
    if millis < 0 {
        // Crossed midnight.
        millis += 24 * 60 * 60 * 1000;
    }
    match u64::try_from(millis) {
        Ok(0) | Err(_) => DEFAULT_REPLAY_INTERVAL,
        Ok(millis) => Duration::from_millis(millis).min(MAX_REPLAY_INTERVAL),
    }
}

fn fix_from_rmc(rmc: &Rmc, hdop: Option<f64>, timestamp_utc_ms: Option<i64>) -> Fix {
    Fix {
        valid: rmc.valid,
        latitude: rmc.latitude,
        longitude: rmc.longitude,
        heading_degrees: rmc.course_degrees,
        speed_mps: rmc.speed_mps,
        accuracy_meters: hdop.map(nmea::accuracy_from_hdop),
        timestamp_utc_ms,
    }
}

/// GPS time of an `RMC` sentence, when it has both date and time.
fn gps_datetime(rmc: &Rmc) -> Option<NaiveDateTime> {
    Some(NaiveDateTime::new(rmc.date?, rmc.time?))
}

/// Moves a date forward by the whole number of week-number rollovers that
/// brings it closest to `reference`, never backwards. A receiver that missed
/// a rollover is off by almost exactly 1024 weeks; a date that is merely old,
/// such as a recording from years ago read back in a test, is nearer to where
/// it is than to the next rollover and stays. The reference is the later of
/// the system clock (at worst the time it was last saved) and
/// [`EARLIEST_GPS_DATE`]; it may lag the real time by up to half a rollover
/// (9.8 years) and the result is still right.
fn correct_week_rollover(reported: NaiveDateTime, reference: NaiveDateTime) -> NaiveDateTime {
    let rollover_ms = TimeDelta::weeks(GPS_WEEK_ROLLOVER_WEEKS).num_milliseconds();
    let behind_ms = (reference - reported).num_milliseconds();
    if behind_ms <= 0 {
        return reported;
    }
    // Nearest whole number of rollovers, rounding half up.
    let rollovers = (behind_ms + rollover_ms / 2) / rollover_ms;
    reported + TimeDelta::weeks(GPS_WEEK_ROLLOVER_WEEKS * rollovers)
}

fn rollover_reference() -> NaiveDateTime {
    let earliest = EARLIEST_GPS_DATE.and_time(NaiveTime::MIN);
    let now = chrono::Utc::now().naive_utc();
    now.max(earliest)
}

fn now_unix_ms() -> Option<i64> {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    i64::try_from(elapsed.as_millis()).ok()
}

/// Reads and parses a recorded tour. Done once at startup: the same steps
/// feed the replay and the map-matched replay route.
pub fn load_replay(path: &Path) -> Result<Vec<ReplayStep>> {
    let log = std::fs::read_to_string(path)
        .with_context(|| format!("reading position replay {}", path.display()))?;
    let steps = replay_steps(&log);
    if steps.is_empty() {
        anyhow::bail!("position replay {} has no RMC sentences", path.display());
    }
    Ok(steps)
}

/// The tour's valid positions with standstill collapsed, as map-matching
/// wants them: the same point repeated only weighs the match towards it.
pub fn trace_points(steps: &[ReplayStep]) -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> = Vec::new();
    for step in steps.iter().filter(|step| step.fix.valid) {
        let point = (step.fix.latitude, step.fix.longitude);
        if points.last() != Some(&point) {
            points.push(point);
        }
    }
    points
}

/// How long a trade fair replay stands at its first fix waiting for the
/// tour's route before it drives off anyway.
pub const REPLAY_ROUTE_WAIT: Duration = Duration::from_secs(30);

/// Holds a replay at its first fix until the tour's route is computed. After
/// a cold start the frontend asks for the route seconds after the backend
/// began driving, and the start announcement came after the car had passed
/// its spot (2026-10-23, trade fair mode on carnine-pc).
pub struct ReplayStart {
    /// Turns `true` once the replay route is there.
    pub route_ready: watch::Receiver<bool>,
    pub max_wait: Duration,
}

/// Replays `steps` into `hub`, forever if `looped`. With `start`, the first
/// round stands at its first fix until the route is ready (later rounds and
/// a replay without `start` drive at once).
pub async fn run_replay(
    hub: PositionHub,
    steps: Vec<ReplayStep>,
    name: String,
    looped: bool,
    mut start: Option<ReplayStart>,
) {
    info!(replay = %name, fixes = steps.len(), looped, "position replay started");
    loop {
        let mut rest: &[ReplayStep] = &steps;
        if let (Some(gate), Some((first, later))) = (start.take(), steps.split_first()) {
            // The round counts only once the tour drives: while it stands the
            // lap is 0, below what a running frontend saw before a backend
            // restart, so it fetches the route again (it does on a falling
            // lap) and lets the tour go - otherwise it waited the full 30 s.
            tokio::time::sleep(first.delay).await;
            publish_step(&hub, first);
            wait_for_route(gate, &name).await;
            hub.start_replay_lap();
            rest = later;
        } else {
            hub.start_replay_lap();
        }
        for step in rest {
            tokio::time::sleep(step.delay).await;
            publish_step(&hub, step);
        }
        if !looped {
            info!(replay = %name, "position replay finished");
            return;
        }
        info!(replay = %name, "position replay restarting from the beginning");
        tokio::time::sleep(DEFAULT_REPLAY_INTERVAL).await;
    }
}

fn publish_step(hub: &PositionHub, step: &ReplayStep) {
    let mut fix = step.fix.clone();
    // A recording's own timestamps are years old.
    fix.timestamp_utc_ms = now_unix_ms();
    hub.publish(fix);
}

async fn wait_for_route(mut gate: ReplayStart, name: &str) {
    info!(replay = %name, max_wait_s = gate.max_wait.as_secs(), "replay waits at its start for the route");
    let waiting = std::time::Instant::now();
    match tokio::time::timeout(gate.max_wait, gate.route_ready.wait_for(|ready| *ready)).await {
        Ok(Ok(_)) => info!(
            replay = %name,
            waited_ms = waiting.elapsed().as_millis() as u64,
            "replay route ready, the tour drives off"
        ),
        // The service is gone; nobody will say so.
        Ok(Err(_)) => warn!(replay = %name, "replay route never coming, the tour drives off"),
        Err(_) => warn!(
            replay = %name,
            waited_s = gate.max_wait.as_secs(),
            "no replay route in time, the tour drives off anyway"
        ),
    }
}

/// Reads NMEA from a serial device into `hub`, reopening it whenever it
/// vanishes (a USB GPS mouse unplugged and replugged) or is not there yet.
/// Runs on a blocking thread. Any NMEA 0183 receiver works; `baud` is its line
/// speed; `clock` may set the system clock from the first valid fix, and
/// `tracks` writes the raw lines when recording is on.
pub fn spawn_serial(
    hub: PositionHub,
    device: PathBuf,
    baud: u32,
    mut clock: ClockSetter,
    tracks: TrackRecorder,
) {
    std::thread::Builder::new()
        .name("gps-watch".to_string())
        .spawn({
            let hub = hub.clone();
            move || loop {
                std::thread::sleep(Duration::from_secs(1));
                if hub.give_up_silent_fix(Instant::now(), RMC_SILENCE) {
                    warn!(
                        silence_s = RMC_SILENCE.as_secs(),
                        "no RMC from the GPS receiver for a while, the fix is given up"
                    );
                }
            }
        })
        .map(|_| ())
        .unwrap_or_else(|err| error!(error = %err, "could not start the GPS watch thread"));
    std::thread::Builder::new()
        .name("gps-serial".to_string())
        .spawn(move || loop {
            info!(device = %device.display(), baud, "opening GPS serial device");
            match serial_session(&hub, &device, baud, &mut clock, &tracks) {
                Ok(()) => warn!(device = %device.display(), "GPS serial device closed"),
                Err(err) => {
                    warn!(device = %device.display(), error = %format!("{err:#}"), "GPS serial device failed")
                }
            }
            std::thread::sleep(SERIAL_RETRY_INTERVAL);
        })
        .map(|_| ())
        .unwrap_or_else(|err| error!(error = %err, "could not start the GPS serial thread"));
}

/// One opening of the receiver: read until it ends, then the fix it left
/// is no longer valid (#363) - unplugged, or a failing line.
fn serial_session(
    hub: &PositionHub,
    device: &Path,
    baud: u32,
    clock: &mut ClockSetter,
    tracks: &TrackRecorder,
) -> Result<()> {
    let result = read_serial(hub, device, baud, clock, tracks);
    if hub.lose_fix() {
        info!(device = %device.display(), "GPS receiver gone, the fix is given up");
    }
    result
}

fn read_serial(
    hub: &PositionHub,
    device: &Path,
    baud: u32,
    clock: &mut ClockSetter,
    tracks: &TrackRecorder,
) -> Result<()> {
    // Non-blocking so the open does not wait for a carrier the receiver never
    // raises, and no controlling terminal for the service. Reads block again
    // once the line is set up.
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
        .open(device)
        .with_context(|| format!("opening {}", device.display()))?;
    let terminal =
        configure_line(&file, baud).with_context(|| format!("setting up {}", device.display()))?;
    set_blocking(&file).with_context(|| format!("setting up {}", device.display()))?;
    if terminal {
        info!(device = %device.display(), baud, "GPS serial device opened");
    } else {
        // A pipe or file standing in for a receiver, e.g. when testing in WSL.
        info!(device = %device.display(), "GPS source is not a terminal, reading it as is");
    }
    // Each connection is its own track file.
    tracks.new_segment();
    let mut rollover_logged = false;
    // Lines are recorded from the first RMC on, so the file is named after
    // GPS time and a replay of it starts with a timed sentence.
    let mut gps_time: Option<NaiveDateTime> = None;
    let mut hdop: Option<f64> = None;
    let mut reader = BufReader::new(file);
    let mut raw = Vec::new();
    loop {
        raw.clear();
        let read = reader.read_until(b'\n', &mut raw).context("reading NMEA")?;
        if read == 0 {
            return Ok(());
        }
        // Receivers emit ASCII; a torn or noisy line is simply skipped.
        let Ok(line) = std::str::from_utf8(&raw) else {
            continue;
        };
        match nmea::parse_sentence(line) {
            Some(Sentence::Gga { hdop: value }) => hdop = value,
            Some(Sentence::Rmc(rmc)) => {
                let corrected = gps_datetime(&rmc).map(|reported| {
                    let corrected = correct_week_rollover(reported, rollover_reference());
                    if corrected != reported && !rollover_logged {
                        rollover_logged = true;
                        info!(
                            reported = %reported.date(),
                            corrected = %corrected.date(),
                            "GPS receiver reports a date before a week-number rollover, correcting it"
                        );
                    }
                    corrected
                });
                let timestamp = corrected.map(|time| time.and_utc().timestamp_millis());
                if let (true, Some(gps_ms)) = (rmc.valid, timestamp) {
                    clock.offer(gps_ms);
                }
                // An RMC without date and time still starts the recording.
                gps_time = corrected
                    .or(gps_time)
                    .or_else(|| Some(chrono::Utc::now().naive_utc()));
                hub.publish(fix_from_rmc(&rmc, hdop, timestamp));
            }
            Some(Sentence::NoFix) => {
                let given_up = hub.lose_fix();
                if given_up {
                    info!("GPS receiver reports no fix");
                }
            }
            None => {}
        }
        if gps_time.is_some() {
            tracks.record_line(line, gps_time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
$GPGGA,140906.149,5024.5978,N,00921.8766,E,0,00,,372.6,M,48.0,M,,0000*7C
$GPRMC,140906.149,V,5024.5978,N,00921.8766,E,,,010518,,,N*78
$GPGSA,A,1,,,,,,,,,,,,,,,*1E
$GNGGA,141502.000,5024.5968,N,00921.8742,E,1,08,1.2,372.6,M,48.0,M,,*44
$GPRMC,141502.000,A,5024.5968,N,00921.8742,E,22.35,184.27,010518,,,A*5C
";

    #[test]
    fn replay_builds_one_step_per_rmc_with_the_preceding_hdop() {
        let steps = replay_steps(LOG);
        assert_eq!(steps.len(), 2);
        assert!(!steps[0].fix.valid);
        assert_eq!(steps[0].fix.accuracy_meters, None);
        assert!(steps[1].fix.valid);
        assert_eq!(steps[1].fix.accuracy_meters, Some(6.0));
        assert_eq!(steps[1].fix.heading_degrees, Some(184.27));
    }

    #[tokio::test(start_paused = true)]
    async fn each_round_of_a_looped_replay_counts_up_the_lap() {
        let hub = PositionHub::new(SourceKind::Replay);
        assert_eq!(hub.current().replay_lap, 0, "nothing driven yet");
        // Two fixes a second apart: a round is 1 s, then the 1 s pause.
        let steps = replay_steps(LOG)
            .into_iter()
            .map(|step| ReplayStep {
                delay: if step.delay.is_zero() {
                    step.delay
                } else {
                    Duration::from_secs(1)
                },
                ..step
            })
            .collect();
        tokio::spawn(run_replay(hub.clone(), steps, "test".into(), true, None));
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert_eq!(hub.current().replay_lap, 1);
        // 1 s round + 1 s pause later the second round has begun.
        tokio::time::sleep(Duration::from_secs(2)).await;
        assert_eq!(hub.current().replay_lap, 2);
        tokio::time::sleep(Duration::from_secs(2)).await;
        assert_eq!(hub.current().replay_lap, 3);
    }

    /// Three fixes a second apart, told apart by latitude.
    fn three_steps() -> Vec<ReplayStep> {
        let template = replay_steps(LOG).remove(0);
        (0..3)
            .map(|n| ReplayStep {
                delay: if n == 0 {
                    Duration::ZERO
                } else {
                    Duration::from_secs(1)
                },
                fix: Fix {
                    latitude: 50.0 + f64::from(n),
                    ..template.fix.clone()
                },
            })
            .collect()
    }

    fn latitude(hub: &PositionHub) -> Option<f64> {
        hub.current().fix.map(|fix| fix.latitude)
    }

    #[tokio::test(start_paused = true)]
    async fn a_trade_fair_replay_stands_at_its_start_until_the_route_is_ready() {
        let hub = PositionHub::new(SourceKind::Replay);
        let (ready, route_ready) = watch::channel(false);
        let start = ReplayStart {
            route_ready,
            max_wait: Duration::from_secs(30),
        };
        tokio::spawn(run_replay(
            hub.clone(),
            three_steps(),
            "test".into(),
            true,
            Some(start),
        ));
        tokio::time::sleep(Duration::from_secs(10)).await;
        assert_eq!(latitude(&hub), Some(50.0), "stands at the first fix");
        // Lap 0 while standing: a frontend that saw lap 1 before a backend
        // restart sees it fall and fetches the route again.
        assert_eq!(hub.current().replay_lap, 0, "the round has not begun");

        ready.send_replace(true);
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert_eq!(
            latitude(&hub),
            Some(51.0),
            "drives off once the route is there"
        );
        assert_eq!(hub.current().replay_lap, 1);
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(latitude(&hub), Some(52.0));
        // End of round, 1 s pause: the second round drives without waiting.
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert_eq!(hub.current().replay_lap, 2);
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(latitude(&hub), Some(51.0), "no wait in later rounds");
    }

    #[tokio::test(start_paused = true)]
    async fn a_trade_fair_replay_drives_off_after_its_wait_without_a_route() {
        let hub = PositionHub::new(SourceKind::Replay);
        let (_ready, route_ready) = watch::channel(false);
        let start = ReplayStart {
            route_ready,
            max_wait: Duration::from_secs(30),
        };
        tokio::spawn(run_replay(
            hub.clone(),
            three_steps(),
            "test".into(),
            false,
            Some(start),
        ));
        tokio::time::sleep(Duration::from_secs(29)).await;
        assert_eq!(latitude(&hub), Some(50.0), "still waiting");
        // 30 s wait, then the second fix's own 1 s.
        tokio::time::sleep(Duration::from_millis(2500)).await;
        assert_eq!(latitude(&hub), Some(51.0), "drove off after 30 s");
    }

    #[tokio::test(start_paused = true)]
    async fn a_replay_without_a_start_gate_drives_at_once() {
        let hub = PositionHub::new(SourceKind::Replay);
        tokio::spawn(run_replay(
            hub.clone(),
            three_steps(),
            "test".into(),
            false,
            None,
        ));
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert_eq!(latitude(&hub), Some(51.0));
    }

    #[tokio::test(start_paused = true)]
    async fn a_replay_without_loop_stays_in_its_first_round() {
        let hub = PositionHub::new(SourceKind::Replay);
        run_replay(hub.clone(), replay_steps(LOG), "test".into(), false, None).await;
        assert_eq!(hub.current().replay_lap, 1);
    }

    #[test]
    fn the_trade_fair_tour_drives_from_the_main_station_to_the_kunsthalle_once_a_second() {
        // resources/config/messe/messe-tour.nmea, made by demo_gps.py nmea.
        let tour = include_str!("../../../../resources/config/messe/messe-tour.nmea");
        let steps = replay_steps(tour);
        assert_eq!(steps.len(), 533);
        assert!(steps.iter().all(|step| step.fix.valid));
        assert!(steps[1..]
            .iter()
            .all(|step| step.delay == Duration::from_secs(1)));
        let near = |fix: &Fix, latitude: f64, longitude: f64| {
            (fix.latitude - latitude).abs() < 0.0005 && (fix.longitude - longitude).abs() < 0.0005
        };
        // Frankfurt Hauptbahnhof, south side, and the Honsellbrücke above
        // the Kunsthalle Montez.
        assert!(near(&steps[0].fix, 50.10572, 8.66410));
        assert!(near(&steps[steps.len() - 1].fix, 50.10818, 8.71014));
        assert_eq!(steps[steps.len() - 1].fix.speed_mps, Some(0.0));
    }

    #[test]
    fn replay_starts_at_once_and_caps_long_gaps() {
        let steps = replay_steps(LOG);
        assert_eq!(steps[0].delay, Duration::ZERO);
        // 14:09:06 -> 14:15:02 is a gap of almost six minutes.
        assert_eq!(steps[1].delay, MAX_REPLAY_INTERVAL);
    }

    #[test]
    fn replay_delay_follows_the_recorded_interval_and_midnight() {
        let t = |h, m, s, ms| NaiveTime::from_hms_milli_opt(h, m, s, ms).unwrap();
        assert_eq!(
            replay_delay(t(14, 9, 6, 149), t(14, 9, 7, 129)),
            Duration::from_millis(980)
        );
        assert_eq!(
            replay_delay(t(23, 59, 59, 500), t(0, 0, 0, 500)),
            Duration::from_secs(1)
        );
        assert_eq!(
            replay_delay(t(12, 0, 0, 0), t(12, 0, 0, 0)),
            DEFAULT_REPLAY_INTERVAL
        );
    }

    #[test]
    fn serial_fixes_carry_the_gps_time() {
        let Some(Sentence::Rmc(rmc)) = nmea::parse_sentence(
            "$GPRMC,141502.000,A,5024.5968,N,00921.8742,E,22.35,184.27,010518,,,A*5C",
        ) else {
            panic!("expected RMC");
        };
        // 2018-05-01T14:15:02Z
        let reported = gps_datetime(&rmc).expect("RMC has date and time");
        assert_eq!(reported.and_utc().timestamp_millis(), 1_525_184_102_000);
    }

    fn at(year: i32, month: u32, day: u32, hour: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(year, month, day)
            .unwrap()
            .and_hms_opt(hour, 0, 0)
            .unwrap()
    }

    #[test]
    fn week_rollover_moves_an_old_date_forward_by_1024_weeks() {
        // Seen on a real receiver on 2026-09-25: it reported 2007-02-09.
        let corrected = correct_week_rollover(at(2007, 2, 9, 14), at(2026, 9, 25, 10));
        assert_eq!(corrected, at(2026, 9, 25, 14));
        // Two rollovers back is corrected twice.
        let corrected = correct_week_rollover(at(1987, 6, 26, 14), at(2026, 9, 25, 10));
        assert_eq!(corrected, at(2026, 9, 25, 14));
    }

    #[test]
    fn week_rollover_works_with_a_clock_that_lags_the_real_time() {
        // Device off for two years, clock restored from the last shutdown.
        let corrected = correct_week_rollover(at(2007, 2, 9, 14), at(2024, 9, 25, 10));
        assert_eq!(corrected, at(2026, 9, 25, 14));
    }

    #[test]
    fn week_rollover_leaves_an_old_recording_alone() {
        // A 2018 tour replayed through the serial source in WSL: 8 years back
        // is nearer to no rollover than to one.
        assert_eq!(
            correct_week_rollover(at(2018, 5, 1, 14), at(2026, 9, 25, 10)),
            at(2018, 5, 1, 14)
        );
    }

    #[test]
    fn week_rollover_leaves_a_current_date_alone() {
        let reference = at(2026, 9, 25, 10);
        assert_eq!(
            correct_week_rollover(at(2026, 9, 25, 14), reference),
            at(2026, 9, 25, 14)
        );
        // A system clock last saved yesterday is still no reason to move it.
        assert_eq!(
            correct_week_rollover(at(2026, 9, 24, 12), reference),
            at(2026, 9, 24, 12)
        );
        // Years after the last saved clock (device off for a long time).
        assert_eq!(
            correct_week_rollover(at(2030, 1, 1, 0), reference),
            at(2030, 1, 1, 0)
        );
    }

    #[test]
    fn rollover_reference_is_never_before_the_earliest_date() {
        assert!(rollover_reference() >= EARLIEST_GPS_DATE.and_time(NaiveTime::MIN));
    }

    const NO_FIX_RMC: &str = "$GPRMC,123519.00,V,,,,,,,010526,,,N*70\n";

    // #363: an RMC with status V and empty coordinates drops the fix; the
    // old coordinates stay, but invalid, so nothing shows or uses them.
    #[test]
    fn an_rmc_without_coordinates_drops_the_fix() {
        let path =
            std::env::temp_dir().join(format!("carnine-nmea-nofix-{}.txt", std::process::id()));
        std::fs::write(&path, format!("{LOG}{NO_FIX_RMC}")).unwrap();
        let hub = PositionHub::new(SourceKind::Serial);
        read_serial(
            &hub,
            &path,
            4800,
            &mut ClockSetter::new(false),
            &TrackRecorder::new(None, false),
        )
        .unwrap();
        std::fs::remove_file(&path).unwrap();
        let fix = hub.current().fix.expect("a fix was there");
        assert!(!fix.valid, "the empty RMC drops the fix");
        assert!(fix.latitude > 50.0, "the last coordinates stay, unused");
    }

    // #363: a GPS mouse unplugged ends the serial source; the fix it left
    // stayed valid and routes started from there.
    #[test]
    fn the_end_of_the_serial_source_drops_the_fix() {
        let path =
            std::env::temp_dir().join(format!("carnine-nmea-end-{}.txt", std::process::id()));
        std::fs::write(&path, LOG).unwrap();
        let hub = PositionHub::new(SourceKind::Serial);
        let _ = serial_session(
            &hub,
            &path,
            4800,
            &mut ClockSetter::new(false),
            &TrackRecorder::new(None, false),
        );
        std::fs::remove_file(&path).unwrap();
        assert!(!hub.current().fix.expect("a fix was there").valid);
    }

    // #363: a receiver that hangs while its device stays keeps the read
    // blocked; without an RMC for a while the fix is given up.
    #[test]
    fn a_fix_without_a_new_rmc_for_a_while_is_given_up() {
        let hub = PositionHub::new(SourceKind::Serial);
        let fixes = replay_steps(LOG);
        hub.publish(fixes.last().unwrap().fix.clone());
        let now = std::time::Instant::now();

        assert!(!hub.give_up_silent_fix(now + Duration::from_secs(2), RMC_SILENCE));
        assert!(
            hub.current().fix.unwrap().valid,
            "2 s without RMC: still a fix"
        );
        assert!(hub.give_up_silent_fix(now + Duration::from_secs(6), RMC_SILENCE));
        assert!(!hub.current().fix.unwrap().valid, "6 s without RMC: no fix");
        assert!(
            !hub.give_up_silent_fix(now + Duration::from_secs(9), RMC_SILENCE),
            "given up once, not again"
        );
    }

    #[test]
    fn serial_source_reads_a_plain_file_without_a_terminal() {
        // What a developer uses in WSL without a receiver: a file (or pipe)
        // of NMEA lines. Reading ends at EOF, the spawn loop would reopen it.
        let path = std::env::temp_dir().join(format!("carnine-nmea-{}.txt", std::process::id()));
        std::fs::write(&path, LOG).unwrap();
        let hub = PositionHub::new(SourceKind::Serial);
        read_serial(
            &hub,
            &path,
            4800,
            &mut ClockSetter::new(false),
            &TrackRecorder::new(None, false),
        )
        .expect("a plain file is read as is");
        std::fs::remove_file(&path).unwrap();
        let fix = hub.current().fix.expect("the last RMC became the fix");
        assert!(fix.valid);
        assert_eq!(fix.accuracy_meters, Some(nmea::accuracy_from_hdop(1.2)));
        // 010518 is 2018: an old recording, not a rollover - kept as it is.
        assert_eq!(fix.timestamp_utc_ms, Some(1_525_184_102_000));
    }

    #[test]
    fn serial_source_records_the_raw_lines_from_the_first_rmc() {
        let base = std::env::temp_dir().join(format!("carnine-record-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let input = base.join("in.nmea");
        std::fs::write(&input, LOG).unwrap();
        let tracks = TrackRecorder::new(Some(base.join("tracks")), true);
        let hub = PositionHub::new(SourceKind::Serial);
        read_serial(&hub, &input, 4800, &mut ClockSetter::new(false), &tracks).unwrap();

        let file = tracks.status().file.expect("recording wrote a file");
        let recorded = std::fs::read_to_string(&file).unwrap();
        let first_rmc = LOG.find("$GPRMC").unwrap();
        assert_eq!(
            recorded,
            LOG[first_rmc..],
            "everything from the first RMC on"
        );
        // The recording works as a replay file again.
        assert_eq!(replay_steps(&recorded).len(), 2);
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn a_missing_device_is_an_error_not_a_panic() {
        let hub = PositionHub::new(SourceKind::Serial);
        assert!(read_serial(
            &hub,
            Path::new("/nonexistent/gps"),
            4800,
            &mut ClockSetter::new(false),
            &TrackRecorder::new(None, false)
        )
        .is_err());
        assert_eq!(hub.current().fix, None);
    }

    #[test]
    fn trace_points_skip_no_fix_and_standstill() {
        let mut steps = replay_steps(LOG);
        let standing = steps[1].clone();
        steps.push(standing.clone());
        let mut moved = standing;
        moved.fix.latitude += 0.001;
        steps.push(moved);
        let points = trace_points(&steps);
        assert_eq!(points.len(), 2, "no-fix dropped, repeated point collapsed");
        assert!(points[1].0 > points[0].0);
    }

    #[test]
    fn hub_hands_the_latest_fix_to_new_subscribers() {
        let hub = PositionHub::new(SourceKind::Replay);
        assert_eq!(hub.current().fix, None);
        let step = replay_steps(LOG).pop().unwrap();
        hub.publish(step.fix.clone());
        let receiver = hub.subscribe();
        assert_eq!(receiver.borrow().fix, Some(step.fix));
        assert_eq!(receiver.borrow().source, SourceKind::Replay);
    }

    /// A tour without a single RMC sentence (only GGA, or the wrong file)
    /// cannot drive, and a missing file says which one.
    #[test]
    fn a_replay_without_rmc_sentences_is_refused() {
        let path = std::env::temp_dir().join(format!(
            "carnine-replay-without-rmc-{}.nmea",
            std::process::id()
        ));
        std::fs::write(
            &path,
            "$GPGGA,141502.00,5041.0000,N,00922.0000,E,1,08,1.0,250.0,M,47.0,M,,*00\n",
        )
        .expect("write");

        let error = load_replay(&path).expect_err("no RMC, no tour");
        let missing = load_replay(&path.with_extension("missing"));

        let _ = std::fs::remove_file(&path);
        assert!(
            error.to_string().contains("has no RMC sentences"),
            "{error}"
        );
        let missing = missing.expect_err("no file, no tour");
        assert!(
            format!("{missing:#}").contains("reading position replay"),
            "{missing:#}"
        );
    }
}
