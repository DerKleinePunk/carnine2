//! Reverse gear from a CAN message (#137, `[reverse_gear] source = "can"`).
//!
//! One message carries the gear in a bit field: `data[can_byte] & can_mask ==
//! can_value` means in, anything else out. Which message, byte and bits
//! depends on the car, so all of it comes from the configuration. The kernel
//! filters on the identifier, so the backend only ever sees that message.
//!
//! A message that stops coming makes the gear unknown after `timeout_ms`,
//! never out: a pulled plug must not look like a car going forward. A change
//! counts once it has stood for `debounce_ms`. SocketCAN is used through
//! `libc` directly (classic CAN, 11- or 29-bit identifiers), so testing needs
//! only a `vcan` interface, which works without root in a user namespace
//! (`resources/tools/can/vcan-test.sh`).

use std::ffi::CString;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::time::{Duration, Instant};

use tracing::{info, warn};

use crate::config::{ReverseGearConfig, ReverseGearSource};
use crate::reverse_gear::{Gear, ReverseGearHub, RETRY_INTERVAL};

/// Longest single wait for a message; bounds how late a stop is noticed.
const READ_WAIT: Duration = Duration::from_secs(1);

/// What the CAN source listens for, from `[reverse_gear]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanSettings {
    pub interface: String,
    pub id: u32,
    pub extended: bool,
    pub byte: usize,
    pub mask: u8,
    pub value: u8,
    pub timeout: Duration,
    pub debounce: Duration,
}

impl CanSettings {
    /// `None` unless `source = "can"` with everything it needs (which
    /// `validate` makes sure of).
    pub fn from_config(config: &ReverseGearConfig) -> Option<Self> {
        if config.source != ReverseGearSource::Can {
            return None;
        }
        Some(Self {
            interface: config.can_interface.clone(),
            id: config.can_id?,
            extended: config.can_extended,
            byte: usize::from(config.can_byte?),
            mask: config.can_mask?,
            value: config.can_value?,
            timeout: Duration::from_millis(u64::from(config.timeout_ms)),
            debounce: Duration::from_millis(u64::from(config.debounce_ms)),
        })
    }
}

/// One classic CAN frame as read from the bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanFrame {
    pub id: u32,
    pub extended: bool,
    pub data: Vec<u8>,
}

/// An open CAN socket.
pub trait CanReader: Send {
    /// Waits up to `timeout` for the next frame.
    fn read(&mut self, timeout: Duration) -> io::Result<Option<CanFrame>>;
}

pub type CanOpener = Box<dyn Fn(&CanSettings) -> io::Result<Box<dyn CanReader>> + Send + Sync>;

/// What one frame meant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decoded {
    /// The gear the source reports changed to this.
    Changed(Gear),
    /// Read, but nothing to report (same gear, or a change still debouncing).
    Nothing,
    /// Another message; the kernel filter normally keeps these away.
    OtherMessage,
    /// The message is too short to hold `can_byte`.
    TooShort { len: usize },
}

/// Turns frames and the passing of time into the gear. Pure: the caller
/// passes the time, so the tests need no clock.
#[derive(Debug)]
pub struct CanDecoder {
    settings: CanSettings,
    reported: Gear,
    /// When the last matching message came; `None` while none has.
    last_seen: Option<Instant>,
    /// A level that differs from `reported`, and since when it stands.
    pending: Option<(bool, Instant)>,
}

impl CanDecoder {
    pub fn new(settings: CanSettings) -> Self {
        Self {
            settings,
            reported: Gear::Unknown,
            last_seen: None,
            pending: None,
        }
    }

    #[cfg(test)]
    pub fn gear(&self) -> Gear {
        self.reported
    }

    pub fn frame(&mut self, frame: &CanFrame, now: Instant) -> Decoded {
        if frame.id != self.settings.id || frame.extended != self.settings.extended {
            return Decoded::OtherMessage;
        }
        let Some(&byte) = frame.data.get(self.settings.byte) else {
            return Decoded::TooShort {
                len: frame.data.len(),
            };
        };
        self.last_seen = Some(now);
        let active = byte & self.settings.mask == self.settings.value;
        let gear = Gear::from_active(active);
        if gear == self.reported {
            self.pending = None;
            return Decoded::Nothing;
        }
        // From unknown the first message counts at once: there is nothing a
        // bounce could flip back to.
        if self.reported == Gear::Unknown || self.settings.debounce.is_zero() {
            return self.report(gear);
        }
        let since = match self.pending {
            Some((level, since)) if level == active => since,
            _ => {
                self.pending = Some((active, now));
                now
            }
        };
        if now.duration_since(since) >= self.settings.debounce {
            return self.report(gear);
        }
        Decoded::Nothing
    }

    /// Lets time pass: a message that stayed away makes the gear unknown, a
    /// change that stood long enough counts.
    pub fn tick(&mut self, now: Instant) -> Option<Gear> {
        if let Some(seen) = self.last_seen {
            if now.duration_since(seen) >= self.settings.timeout {
                self.last_seen = None;
                return match self.report(Gear::Unknown) {
                    Decoded::Changed(gear) => Some(gear),
                    _ => None,
                };
            }
        }
        if let Some((active, since)) = self.pending {
            if now.duration_since(since) >= self.settings.debounce {
                if let Decoded::Changed(gear) = self.report(Gear::from_active(active)) {
                    return Some(gear);
                }
            }
        }
        None
    }

    /// How long the caller may wait for a frame before `tick` has something
    /// to do.
    pub fn wait(&self, now: Instant) -> Duration {
        let mut wait = READ_WAIT;
        if let Some(seen) = self.last_seen {
            let due = (seen + self.settings.timeout).saturating_duration_since(now);
            wait = wait.min(due);
        }
        if let Some((_, since)) = self.pending {
            let due = (since + self.settings.debounce).saturating_duration_since(now);
            wait = wait.min(due);
        }
        wait
    }

    fn report(&mut self, gear: Gear) -> Decoded {
        self.pending = None;
        if gear == self.reported {
            return Decoded::Nothing;
        }
        self.reported = gear;
        Decoded::Changed(gear)
    }
}

/// Starts the CAN source in a thread of its own.
pub fn spawn(hub: ReverseGearHub, settings: CanSettings) {
    info!(
        interface = %settings.interface,
        id = format!("{:#X}", settings.id),
        extended = settings.extended,
        byte = settings.byte,
        mask = format!("{:#04X}", settings.mask),
        value = format!("{:#04X}", settings.value),
        timeout_ms = settings.timeout.as_millis() as u64,
        debounce_ms = settings.debounce.as_millis() as u64,
        "reverse gear: reading the CAN message"
    );
    let spawned = std::thread::Builder::new()
        .name("reverse-gear-can".to_string())
        .spawn(move || {
            run_can(
                &hub,
                &settings,
                &linux_can_opener(),
                RETRY_INTERVAL,
                &|| true,
            )
        });
    if let Err(error) = spawned {
        warn!(%error, "reverse gear: cannot start the CAN thread");
    }
}

/// Reads the bus until `keep_going` says stop. An interface that cannot be
/// opened or read makes the gear unknown and is opened again after `retry`.
/// Each new error is logged once, a too short message once per opening.
pub fn run_can(
    hub: &ReverseGearHub,
    settings: &CanSettings,
    opener: &CanOpener,
    retry: Duration,
    keep_going: &dyn Fn() -> bool,
) {
    let mut last_error: Option<String> = None;
    let report = |what: &str, error: io::Error, last_error: &mut Option<String>| {
        hub.set_gear(Gear::Unknown);
        let message = format!("{what}: {error}");
        if last_error.as_deref() != Some(message.as_str()) {
            warn!(
                interface = %settings.interface,
                error = %message,
                retry_s = retry.as_secs(),
                "reverse gear: CAN interface not usable, gear unknown"
            );
            *last_error = Some(message);
        }
    };
    while keep_going() {
        let mut reader = match opener(settings) {
            Ok(reader) => reader,
            Err(error) => {
                report("open", error, &mut last_error);
                std::thread::sleep(retry);
                continue;
            }
        };
        if last_error.take().is_some() {
            info!(interface = %settings.interface, "reverse gear: CAN interface usable again");
        }
        // A new socket knows nothing yet: unknown until the message comes.
        hub.set_gear(Gear::Unknown);
        let mut decoder = CanDecoder::new(settings.clone());
        let mut warned_short = false;
        while keep_going() {
            if let Some(gear) = decoder.tick(Instant::now()) {
                hub.set_gear(gear);
            }
            match reader.read(decoder.wait(Instant::now())) {
                Ok(Some(frame)) => match decoder.frame(&frame, Instant::now()) {
                    Decoded::Changed(gear) => hub.set_gear(gear),
                    Decoded::TooShort { len } if !warned_short => {
                        warned_short = true;
                        warn!(
                            id = format!("{:#X}", frame.id),
                            len,
                            byte = settings.byte,
                            "reverse gear: the CAN message is too short for can_byte; ignored"
                        );
                    }
                    _ => {}
                },
                Ok(None) => {}
                Err(error) => {
                    report("read", error, &mut last_error);
                    std::thread::sleep(retry);
                    break;
                }
            }
        }
    }
}

/// The kernel filter for `settings`: only data frames with exactly this
/// identifier and frame format.
fn kernel_filter(settings: &CanSettings) -> libc::can_filter {
    let (id, id_mask) = if settings.extended {
        (settings.id | libc::CAN_EFF_FLAG, libc::CAN_EFF_MASK)
    } else {
        (settings.id, libc::CAN_SFF_MASK)
    };
    libc::can_filter {
        can_id: id,
        can_mask: id_mask | libc::CAN_EFF_FLAG | libc::CAN_RTR_FLAG,
    }
}

/// The frame a raw `can_frame` holds.
fn frame_from_raw(raw: &libc::can_frame) -> CanFrame {
    let extended = raw.can_id & libc::CAN_EFF_FLAG != 0;
    let id_mask = if extended {
        libc::CAN_EFF_MASK
    } else {
        libc::CAN_SFF_MASK
    };
    let len = usize::from(raw.can_dlc).min(libc::CAN_MAX_DLEN);
    CanFrame {
        id: raw.can_id & id_mask,
        extended,
        data: raw.data[..len].to_vec(),
    }
}

struct LinuxCanReader {
    socket: OwnedFd,
}

impl LinuxCanReader {
    fn open(settings: &CanSettings) -> io::Result<Self> {
        let name = CString::new(settings.interface.as_str())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "interface name has a NUL"))?;
        // SAFETY: `name` is a valid NUL-terminated string for the call.
        let index = unsafe { libc::if_nametoindex(name.as_ptr()) };
        if index == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: plain socket(2); the descriptor is owned right after.
        let fd = unsafe {
            libc::socket(
                libc::AF_CAN,
                libc::SOCK_RAW | libc::SOCK_CLOEXEC,
                libc::CAN_RAW,
            )
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `fd` is a fresh descriptor nothing else owns.
        let socket = unsafe { OwnedFd::from_raw_fd(fd) };
        let filter = kernel_filter(settings);
        // SAFETY: the option value points at one can_filter of the given size.
        let result = unsafe {
            libc::setsockopt(
                socket.as_raw_fd(),
                libc::SOL_CAN_RAW,
                libc::CAN_RAW_FILTER,
                std::ptr::from_ref(&filter).cast(),
                std::mem::size_of::<libc::can_filter>() as libc::socklen_t,
            )
        };
        if result != 0 {
            return Err(io::Error::last_os_error());
        }
        let address = libc::sockaddr_can {
            can_family: libc::AF_CAN as libc::sa_family_t,
            can_ifindex: index as libc::c_int,
            ..Default::default()
        };
        // SAFETY: the address points at one sockaddr_can of the given size.
        let result = unsafe {
            libc::bind(
                socket.as_raw_fd(),
                std::ptr::from_ref(&address).cast(),
                std::mem::size_of::<libc::sockaddr_can>() as libc::socklen_t,
            )
        };
        if result != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { socket })
    }
}

impl CanReader for LinuxCanReader {
    fn read(&mut self, timeout: Duration) -> io::Result<Option<CanFrame>> {
        let mut poll = libc::pollfd {
            fd: self.socket.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let millis = libc::c_int::try_from(timeout.as_millis()).unwrap_or(libc::c_int::MAX);
        // SAFETY: one valid pollfd.
        let ready = unsafe { libc::poll(&mut poll, 1, millis) };
        if ready < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                return Ok(None);
            }
            return Err(error);
        }
        if ready == 0 {
            return Ok(None);
        }
        // SAFETY: can_frame is plain data; all zero is a valid value.
        let mut raw: libc::can_frame = unsafe { std::mem::zeroed() };
        // SAFETY: reads at most size_of::<can_frame>() bytes into `raw`.
        let read = unsafe {
            libc::read(
                self.socket.as_raw_fd(),
                std::ptr::from_mut(&mut raw).cast(),
                libc::CAN_MTU,
            )
        };
        if read < 0 {
            return Err(io::Error::last_os_error());
        }
        if read as usize != libc::CAN_MTU {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("short CAN read of {read} bytes"),
            ));
        }
        Ok(Some(frame_from_raw(&raw)))
    }
}

pub fn linux_can_opener() -> CanOpener {
    Box::new(|settings| {
        LinuxCanReader::open(settings).map(|reader| Box::new(reader) as Box<dyn CanReader>)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    /// Made up: id 0x123, bit 0 of byte 2 set means in.
    fn settings() -> CanSettings {
        CanSettings {
            interface: "vcan0".to_string(),
            id: 0x123,
            extended: false,
            byte: 2,
            mask: 0x01,
            value: 0x01,
            timeout: Duration::from_millis(500),
            debounce: Duration::ZERO,
        }
    }

    fn frame(byte2: u8) -> CanFrame {
        CanFrame {
            id: 0x123,
            extended: false,
            data: vec![0xAA, 0x55, byte2, 0x00],
        }
    }

    fn ms(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn the_bit_field_tells_in_and_out() {
        let start = Instant::now();
        let mut decoder = CanDecoder::new(settings());
        assert_eq!(decoder.gear(), Gear::Unknown);
        assert_eq!(
            decoder.frame(&frame(0x01), start),
            Decoded::Changed(Gear::In)
        );
        assert_eq!(decoder.frame(&frame(0xFF), ms(start, 10)), Decoded::Nothing);
        assert_eq!(
            decoder.frame(&frame(0xFE), ms(start, 20)),
            Decoded::Changed(Gear::Out)
        );

        // Value 0 under a two-bit mask: "both bits clear" is in.
        let mut decoder = CanDecoder::new(CanSettings {
            mask: 0x0C,
            value: 0x00,
            ..settings()
        });
        assert_eq!(
            decoder.frame(&frame(0xF3), start),
            Decoded::Changed(Gear::In)
        );
        assert_eq!(
            decoder.frame(&frame(0x04), start),
            Decoded::Changed(Gear::Out)
        );
        assert_eq!(decoder.frame(&frame(0x08), start), Decoded::Nothing);
    }

    #[test]
    fn other_messages_and_short_ones_change_nothing() {
        let start = Instant::now();
        let mut decoder = CanDecoder::new(settings());
        let other = CanFrame {
            id: 0x124,
            ..frame(0x01)
        };
        assert_eq!(decoder.frame(&other, start), Decoded::OtherMessage);
        // Same number, but 29-bit: a different message.
        let extended = CanFrame {
            extended: true,
            ..frame(0x01)
        };
        assert_eq!(decoder.frame(&extended, start), Decoded::OtherMessage);
        let short = CanFrame {
            data: vec![0x01, 0x01],
            ..frame(0x01)
        };
        assert_eq!(decoder.frame(&short, start), Decoded::TooShort { len: 2 });
        assert_eq!(decoder.gear(), Gear::Unknown);
        // A short message does not keep the gear alive either.
        assert_eq!(
            decoder.frame(&frame(0x01), start),
            Decoded::Changed(Gear::In)
        );
        decoder.frame(&short, ms(start, 400));
        assert_eq!(decoder.tick(ms(start, 500)), Some(Gear::Unknown));
    }

    #[test]
    fn a_message_that_stays_away_makes_the_gear_unknown_not_out() {
        let start = Instant::now();
        let mut decoder = CanDecoder::new(settings());
        decoder.frame(&frame(0x00), start);
        assert_eq!(decoder.gear(), Gear::Out);
        assert_eq!(decoder.tick(ms(start, 499)), None);
        assert_eq!(decoder.wait(ms(start, 499)), Duration::from_millis(1));
        assert_eq!(decoder.tick(ms(start, 500)), Some(Gear::Unknown));
        assert_eq!(decoder.tick(ms(start, 5000)), None);
        // Back with the next message, at once.
        assert_eq!(
            decoder.frame(&frame(0x01), ms(start, 6000)),
            Decoded::Changed(Gear::In)
        );
    }

    #[test]
    fn a_change_counts_once_it_stood_for_the_debounce() {
        let start = Instant::now();
        let mut decoder = CanDecoder::new(CanSettings {
            debounce: Duration::from_millis(50),
            ..settings()
        });
        // The first message after unknown counts at once.
        assert_eq!(
            decoder.frame(&frame(0x00), start),
            Decoded::Changed(Gear::Out)
        );
        // A blip shorter than the debounce is dropped.
        assert_eq!(decoder.frame(&frame(0x01), ms(start, 10)), Decoded::Nothing);
        assert_eq!(decoder.wait(ms(start, 10)), Duration::from_millis(50));
        assert_eq!(decoder.frame(&frame(0x00), ms(start, 30)), Decoded::Nothing);
        assert_eq!(decoder.tick(ms(start, 100)), None);
        assert_eq!(decoder.gear(), Gear::Out);
        // A change that stands: by the next message or by the clock.
        assert_eq!(
            decoder.frame(&frame(0x01), ms(start, 200)),
            Decoded::Nothing
        );
        assert_eq!(
            decoder.frame(&frame(0x01), ms(start, 250)),
            Decoded::Changed(Gear::In)
        );
        assert_eq!(
            decoder.frame(&frame(0x00), ms(start, 300)),
            Decoded::Nothing
        );
        assert_eq!(decoder.tick(ms(start, 349)), None);
        assert_eq!(decoder.tick(ms(start, 350)), Some(Gear::Out));
    }

    #[test]
    fn the_settings_come_from_the_configuration() {
        let config = ReverseGearConfig {
            source: ReverseGearSource::Can,
            can_interface: "can1".to_string(),
            can_id: Some(0x18FF_1234),
            can_extended: true,
            can_byte: Some(7),
            can_mask: Some(0x30),
            can_value: Some(0x10),
            timeout_ms: 800,
            debounce_ms: 20,
            ..ReverseGearConfig::default()
        };
        assert_eq!(
            CanSettings::from_config(&config),
            Some(CanSettings {
                interface: "can1".to_string(),
                id: 0x18FF_1234,
                extended: true,
                byte: 7,
                mask: 0x30,
                value: 0x10,
                timeout: Duration::from_millis(800),
                debounce: Duration::from_millis(20),
            })
        );
        let gpio = ReverseGearConfig {
            source: ReverseGearSource::Gpio,
            ..config
        };
        assert_eq!(CanSettings::from_config(&gpio), None);
    }

    #[test]
    fn the_kernel_filter_takes_only_this_identifier_and_format() {
        let standard = kernel_filter(&settings());
        assert_eq!(standard.can_id, 0x123);
        assert_eq!(
            standard.can_mask,
            0x7FF | libc::CAN_EFF_FLAG | libc::CAN_RTR_FLAG
        );
        let extended = kernel_filter(&CanSettings {
            id: 0x18FF_1234,
            extended: true,
            ..settings()
        });
        assert_eq!(extended.can_id, 0x18FF_1234 | libc::CAN_EFF_FLAG);
        assert_eq!(
            extended.can_mask,
            0x1FFF_FFFF | libc::CAN_EFF_FLAG | libc::CAN_RTR_FLAG
        );
    }

    #[test]
    fn a_raw_frame_is_read_with_its_length_and_format() {
        // SAFETY: plain data, all zero is valid.
        let mut raw: libc::can_frame = unsafe { std::mem::zeroed() };
        raw.can_id = 0x123;
        raw.can_dlc = 3;
        raw.data = [1, 2, 3, 4, 5, 6, 7, 8];
        assert_eq!(
            frame_from_raw(&raw),
            CanFrame {
                id: 0x123,
                extended: false,
                data: vec![1, 2, 3],
            }
        );
        raw.can_id = 0x18FF_1234 | libc::CAN_EFF_FLAG;
        raw.can_dlc = 15; // never more than 8 bytes
        let frame = frame_from_raw(&raw);
        assert_eq!(frame.id, 0x18FF_1234);
        assert!(frame.extended);
        assert_eq!(frame.data.len(), 8);
    }

    type Script = Arc<Mutex<VecDeque<io::Result<Option<CanFrame>>>>>;

    struct ScriptedReader {
        script: Script,
    }

    impl CanReader for ScriptedReader {
        fn read(&mut self, _timeout: Duration) -> io::Result<Option<CanFrame>> {
            self.script.lock().unwrap().pop_front().unwrap_or(Ok(None))
        }
    }

    /// Each opening fails while `failures` is above zero, then reads from
    /// `script`.
    fn opener(failures: Arc<AtomicUsize>, script: Script) -> CanOpener {
        Box::new(move |_| {
            let left = failures.load(Ordering::SeqCst);
            if left > 0 {
                failures.store(left - 1, Ordering::SeqCst);
                return Err(io::Error::from_raw_os_error(libc::ENODEV));
            }
            Ok(Box::new(ScriptedReader {
                script: Arc::clone(&script),
            }) as Box<dyn CanReader>)
        })
    }

    /// Runs `rounds` turns of the loops and records every gear the hub took.
    fn run(opener: &CanOpener, settings: &CanSettings, rounds: usize) -> Vec<Gear> {
        let hub = ReverseGearHub::new(ReverseGearSource::Can);
        let changes = Mutex::new(hub.subscribe());
        let seen = Mutex::new(Vec::new());
        let count = AtomicUsize::new(0);
        run_can(&hub, settings, opener, Duration::ZERO, &|| {
            let mut changes = changes.lock().unwrap();
            if changes.has_changed().unwrap_or(false) {
                seen.lock().unwrap().push(changes.borrow_and_update().gear);
            }
            count.fetch_add(1, Ordering::SeqCst) < rounds
        });
        // The last change may come after the last check.
        let mut changes = changes.into_inner().unwrap();
        if changes.has_changed().unwrap_or(false) {
            seen.lock().unwrap().push(changes.borrow_and_update().gear);
        }
        seen.into_inner().unwrap()
    }

    #[test]
    fn the_loop_reports_each_change_and_reopens_after_an_error() {
        let script: Script = Arc::new(Mutex::new(VecDeque::from([
            Ok(Some(frame(0x01))),
            Ok(None),
            Ok(Some(frame(0x00))),
            Err(io::Error::from_raw_os_error(libc::ENETDOWN)),
            Ok(Some(frame(0x01))),
        ])));
        let gears = run(
            &opener(Arc::new(AtomicUsize::new(0)), script),
            &settings(),
            20,
        );
        assert_eq!(gears, vec![Gear::In, Gear::Out, Gear::Unknown, Gear::In]);
    }

    #[test]
    fn an_interface_that_does_not_open_is_unknown_until_it_does() {
        let script: Script = Arc::new(Mutex::new(VecDeque::from([Ok(Some(frame(0x00)))])));
        let failures = Arc::new(AtomicUsize::new(3));
        let gears = run(&opener(Arc::clone(&failures), script), &settings(), 20);
        assert_eq!(failures.load(Ordering::SeqCst), 0);
        // Unknown is where the hub starts, so the first change seen is Out.
        assert_eq!(gears, vec![Gear::Out]);
    }

    #[test]
    fn a_silent_bus_turns_the_gear_unknown_in_the_loop() {
        let script: Script = Arc::new(Mutex::new(VecDeque::from([Ok(Some(frame(0x01)))])));
        let settings = CanSettings {
            timeout: Duration::from_millis(50),
            ..settings()
        };
        // The scripted reader does not wait, so give the clock time to pass.
        let opener = opener(Arc::new(AtomicUsize::new(0)), script);
        let slow: CanOpener = Box::new(move |settings| {
            let mut inner = opener(settings)?;
            Ok(Box::new(SlowReader(move |timeout: Duration| {
                std::thread::sleep(timeout.min(Duration::from_millis(20)));
                inner.read(timeout)
            })) as Box<dyn CanReader>)
        });
        let gears = run(&slow, &settings, 10);
        assert_eq!(gears, vec![Gear::In, Gear::Unknown]);
    }

    struct SlowReader<F>(F);

    impl<F> CanReader for SlowReader<F>
    where
        F: FnMut(Duration) -> io::Result<Option<CanFrame>> + Send,
    {
        fn read(&mut self, timeout: Duration) -> io::Result<Option<CanFrame>> {
            (self.0)(timeout)
        }
    }

    #[test]
    fn a_missing_interface_does_not_open() {
        let error = LinuxCanReader::open(&CanSettings {
            interface: "nocan9".to_string(),
            ..settings()
        })
        .err()
        .expect("no such interface");
        assert_eq!(error.raw_os_error(), Some(libc::ENODEV), "{error}");
    }

    /// Against a real vcan interface; needs `CARNINE_VCAN` naming one that
    /// is up. `resources/tools/can/vcan-test.sh` sets that up without root.
    #[test]
    #[ignore = "needs a vcan interface: resources/tools/can/vcan-test.sh"]
    fn reads_the_gear_from_a_vcan_interface() {
        let interface = std::env::var("CARNINE_VCAN").expect("CARNINE_VCAN names the interface");
        let settings = CanSettings {
            interface: interface.clone(),
            ..settings()
        };
        let mut reader = LinuxCanReader::open(&settings).expect("vcan opens");
        let sender = RawSender::open(&interface);
        // Another identifier, an RTR frame and the 29-bit twin are filtered
        // out by the kernel; only the real message comes through.
        sender.send(0x124, &[0, 0, 1]);
        sender.send(0x123 | libc::CAN_RTR_FLAG, &[]);
        sender.send(0x123 | libc::CAN_EFF_FLAG, &[0, 0, 1]);
        sender.send(0x123, &[0xAA, 0x55, 0x01]);
        let frame = reader
            .read(Duration::from_secs(2))
            .expect("reads")
            .expect("a frame");
        assert_eq!(
            frame,
            CanFrame {
                id: 0x123,
                extended: false,
                data: vec![0xAA, 0x55, 0x01]
            }
        );
        assert_eq!(
            reader.read(Duration::from_millis(100)).expect("reads"),
            None
        );

        // The whole source: in, out, then unknown when the bus goes quiet.
        let hub = ReverseGearHub::new(ReverseGearSource::Can);
        let loop_hub = hub.clone();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let loop_stop = Arc::clone(&stop);
        let quick = CanSettings {
            timeout: Duration::from_millis(300),
            ..settings
        };
        let thread = std::thread::spawn(move || {
            run_can(
                &loop_hub,
                &quick,
                &linux_can_opener(),
                Duration::from_millis(100),
                &|| !loop_stop.load(Ordering::SeqCst),
            )
        });
        let wait_for = |gear: Gear| {
            let deadline = Instant::now() + Duration::from_secs(3);
            while hub.current().gear != gear {
                assert!(Instant::now() < deadline, "gear never became {gear:?}");
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        std::thread::sleep(Duration::from_millis(200));
        sender.send(0x123, &[0, 0, 0x01]);
        wait_for(Gear::In);
        sender.send(0x123, &[0, 0, 0x00]);
        wait_for(Gear::Out);
        wait_for(Gear::Unknown);
        stop.store(true, Ordering::SeqCst);
        thread.join().expect("the loop ends");
    }

    /// Sends test frames on a vcan interface.
    struct RawSender {
        socket: OwnedFd,
    }

    impl RawSender {
        fn open(interface: &str) -> Self {
            let name = CString::new(interface).unwrap();
            // SAFETY: as in LinuxCanReader::open.
            unsafe {
                let index = libc::if_nametoindex(name.as_ptr());
                assert_ne!(index, 0, "{interface} exists");
                let fd = libc::socket(
                    libc::AF_CAN,
                    libc::SOCK_RAW | libc::SOCK_CLOEXEC,
                    libc::CAN_RAW,
                );
                assert!(fd >= 0);
                let socket = OwnedFd::from_raw_fd(fd);
                let address = libc::sockaddr_can {
                    can_family: libc::AF_CAN as libc::sa_family_t,
                    can_ifindex: index as libc::c_int,
                    ..Default::default()
                };
                let bound = libc::bind(
                    socket.as_raw_fd(),
                    std::ptr::from_ref(&address).cast(),
                    std::mem::size_of::<libc::sockaddr_can>() as libc::socklen_t,
                );
                assert_eq!(bound, 0, "{}", io::Error::last_os_error());
                Self { socket }
            }
        }

        fn send(&self, can_id: u32, data: &[u8]) {
            // SAFETY: plain data; writes one whole can_frame.
            unsafe {
                let mut raw: libc::can_frame = std::mem::zeroed();
                raw.can_id = can_id;
                raw.can_dlc = data.len() as u8;
                raw.data[..data.len()].copy_from_slice(data);
                let written = libc::write(
                    self.socket.as_raw_fd(),
                    std::ptr::from_ref(&raw).cast(),
                    libc::CAN_MTU,
                );
                assert_eq!(
                    written as usize,
                    libc::CAN_MTU,
                    "{}",
                    io::Error::last_os_error()
                );
            }
        }
    }
}
