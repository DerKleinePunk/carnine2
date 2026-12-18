//! Switches and sliders of the "Technik" page (ControlService). What an id
//! means in hardware comes from `[[controls]]` in the configuration; the UI
//! only sees id, name, type and state.
//!
//! Chips: the MCP23017 port expander (switches on its 16 pins), "pwm" (a
//! sysfs PWM channel of the Pi: sliders as duty cycle, e.g. the case fan),
//! "mqtt" (a topic at the broker of `[mqtt]`, #134) and "demo", which only
//! keeps what is set - for WSL and for trying sliders without hardware.
//! Another chip type adds a [`Binding`] variant and its driver.
//!
//! An "mqtt" control is available while the broker is connected. It sends
//! only when set: not at start-up or on a reconnect (unless `restore`), and
//! not when the backend exits, so a restart never switches off what someone
//! else switched on. With a `state_topic` the device's report is the state.
//!
//! The display backlight is a "pwm" control too, built from
//! `[display.backlight]` with the id [`BACKLIGHT_ID`]: hidden from the
//! "Technik" page, set through SystemService for the options.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tokio::sync::broadcast;
use tracing::{debug, error, info, warn};

use crate::carnine as proto;
use crate::config::ControlConfig;
use crate::mqtt_foreign::{Device, Last};

pub const LEVEL_MIN: u32 = 0;
pub const LEVEL_MAX: u32 = 100;

const DEFAULT_BUS: &str = "/dev/i2c-1";
const DEFAULT_GPIO_CHIP: &str = "/dev/gpiochip0";
/// /RESET low this long restarts the MCP23017 (datasheet: 1 µs), and the
/// same again before it is talked to.
const RESET_SETTLE: std::time::Duration = std::time::Duration::from_millis(1);
const DEFAULT_MCP23017_ADDRESS: u16 = 0x20;
const DEFAULT_PWM_CHIP: &str = "/sys/class/pwm/pwmchip0";
const DEFAULT_PWM_FREQUENCY_HZ: u32 = 100;
/// Above this the period would be under a microsecond.
const MAX_PWM_FREQUENCY_HZ: u32 = 1_000_000;
const MAX_KICK: std::time::Duration = std::time::Duration::from_secs(5);
/// How long an exported channel may take until udev has handed its files to
/// the gpio group (61-carnine-pwm.rules).
const PWM_EXPORT_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

pub use crate::config::BACKLIGHT_ID;

// MCP23017 registers with IOCON.BANK = 0 (the reset state): A and B side by
// side, so one write sets both halves.
const MCP23017_IODIRA: u8 = 0x00;
const MCP23017_OLATA: u8 = 0x14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Switch,
    Slider,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Binding {
    Demo,
    Mcp23017 {
        bus: PathBuf,
        address: u16,
        pin: u8,
        /// GPIO chip and line that hold /RESET high, if the board needs it.
        reset: Option<(PathBuf, u32)>,
    },
    Pwm {
        chip: PathBuf,
        channel: u32,
        period_ns: u64,
        /// Duty cycle in percent at the lowest level above off.
        min_level: u32,
        /// Full duty for this long when switching on from off.
        kick: std::time::Duration,
        /// Level 0 stops the output (fan); without it 0 is `min_level`
        /// (backlight, never dark).
        off_at_zero: bool,
        /// Stop the output when the backend exits, like the MCP23017 reset.
        off_on_exit: bool,
    },
    Mqtt {
        topic: String,
        state_topic: Option<String>,
        /// What a switch sends for on and off; a slider sends its level.
        payload_on: String,
        payload_off: String,
    },
    /// chip "mqtt" with `discovery_id`: someone else's device whose topics
    /// come from its Home Assistant discovery config (#134 A).
    Discovered {
        discovery_id: String,
        state_path: Option<String>,
    },
}

impl Binding {
    /// Whether the control talks to an MQTT broker (topics by hand or from
    /// discovery).
    pub fn is_mqtt(&self) -> bool {
        matches!(self, Binding::Mqtt { .. } | Binding::Discovered { .. })
    }
}

const DEFAULT_MQTT_ON: &str = "ON";
const DEFAULT_MQTT_OFF: &str = "OFF";

/// What controls with chip "mqtt" send through: the broker connection
/// (`crate::mqtt`) or a test's stand-in.
pub trait MqttLink: Send + Sync {
    /// Hands `payload` for `topic` to the connection without waiting.
    fn publish(&self, topic: &str, payload: &str) -> io::Result<()>;
}

/// A topic a control sends to or reads from: no wildcards (`+`, `#`), no
/// NUL, at most 1024 bytes.
fn check_topic(id: &str, key: &str, topic: &str) -> Result<String, String> {
    let topic = topic.trim();
    if topic.is_empty() {
        return Err(format!("control {id}: {key} is empty"));
    }
    if topic.len() > 1024 || topic.contains(['+', '#', '\0']) {
        return Err(format!(
            "control {id}: {key} {topic:?} is not a plain topic (no + or #)"
        ));
    }
    Ok(topic.to_owned())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Control {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub restore: bool,
    pub binding: Binding,
    /// Not listed for the "Technik" page (the backlight).
    pub hidden: bool,
    /// Goes to full while the CPU is overheated (`boost_on_overheat`).
    pub boost: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    On(bool),
    Level(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlState {
    pub id: String,
    pub value: Value,
    pub available: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SetError {
    NotFound,
    InvalidValue(String),
    Unavailable(String),
}

impl Control {
    /// Checks one `[[controls]]` entry; the error says what is wrong.
    pub fn from_config(entry: &ControlConfig) -> Result<Self, String> {
        let id = entry.id.trim();
        if id.is_empty() {
            return Err("a control without id".to_owned());
        }
        if entry.name.trim().is_empty() {
            return Err(format!("control {id}: no name"));
        }
        let kind = match entry.kind.trim().to_ascii_lowercase().as_str() {
            "switch" => Kind::Switch,
            "slider" => Kind::Slider,
            other => return Err(format!("control {id}: unknown type {other:?}")),
        };
        let binding = match entry.chip.trim().to_ascii_lowercase().as_str() {
            "demo" => Binding::Demo,
            "mcp23017" => {
                if kind != Kind::Switch {
                    return Err(format!(
                        "control {id}: the MCP23017 only switches on and off"
                    ));
                }
                let pin = entry
                    .pin
                    .ok_or_else(|| format!("control {id}: an MCP23017 control needs a pin"))?;
                if pin > 15 {
                    return Err(format!("control {id}: MCP23017 pin {pin} is not 0-15"));
                }
                let address = entry.address.unwrap_or(DEFAULT_MCP23017_ADDRESS);
                if !(0x20..=0x27).contains(&address) {
                    return Err(format!(
                        "control {id}: MCP23017 address {address:#04x} is not 0x20-0x27"
                    ));
                }
                Binding::Mcp23017 {
                    bus: entry
                        .bus
                        .clone()
                        .unwrap_or_else(|| PathBuf::from(DEFAULT_BUS)),
                    address,
                    pin,
                    reset: entry.reset_gpio.map(|line| {
                        (
                            entry
                                .gpio_chip
                                .clone()
                                .unwrap_or_else(|| PathBuf::from(DEFAULT_GPIO_CHIP)),
                            line,
                        )
                    }),
                }
            }
            "pwm" => {
                let channel = entry
                    .channel
                    .ok_or_else(|| format!("control {id}: a PWM control needs a channel"))?;
                let frequency = entry.frequency.unwrap_or(DEFAULT_PWM_FREQUENCY_HZ);
                if !(1..=MAX_PWM_FREQUENCY_HZ).contains(&frequency) {
                    return Err(format!(
                        "control {id}: PWM frequency {frequency} Hz is not 1-{MAX_PWM_FREQUENCY_HZ}"
                    ));
                }
                let min_level = entry.min_level.unwrap_or(0);
                if min_level > LEVEL_MAX {
                    return Err(format!(
                        "control {id}: min_level {min_level} is not 0-{LEVEL_MAX}"
                    ));
                }
                let kick = std::time::Duration::from_millis(entry.kick_ms.unwrap_or(0));
                if kick > MAX_KICK {
                    return Err(format!(
                        "control {id}: kick_ms {} is more than {}",
                        kick.as_millis(),
                        MAX_KICK.as_millis()
                    ));
                }
                Binding::Pwm {
                    chip: entry
                        .pwm_chip
                        .clone()
                        .unwrap_or_else(|| PathBuf::from(DEFAULT_PWM_CHIP)),
                    channel,
                    period_ns: 1_000_000_000 / u64::from(frequency),
                    min_level,
                    kick,
                    off_at_zero: !entry.backlight,
                    off_on_exit: !entry.backlight,
                }
            }
            "mqtt" if entry.discovery_id.is_some() => {
                let discovery_id = entry.discovery_id.as_deref().unwrap_or_default().trim();
                if discovery_id.is_empty() || discovery_id.contains(['/', '+', '#']) {
                    return Err(format!(
                        "control {id}: discovery_id {discovery_id:?} is not a discovery id"
                    ));
                }
                if entry.topic.is_some()
                    || entry.state_topic.is_some()
                    || entry.payload_on.is_some()
                    || entry.payload_off.is_some()
                {
                    return Err(format!(
                        "control {id}: with discovery_id the topics and payloads come from the device"
                    ));
                }
                if entry.restore == Some(true) {
                    return Err(format!(
                        "control {id}: restore is not for discovered devices, they keep their own state"
                    ));
                }
                let state_path = entry
                    .state_path
                    .as_deref()
                    .map(str::trim)
                    .filter(|path| !path.is_empty())
                    .map(str::to_owned);
                Binding::Discovered {
                    discovery_id: discovery_id.to_owned(),
                    state_path,
                }
            }
            "mqtt" => {
                if entry.state_path.is_some() {
                    return Err(format!(
                        "control {id}: state_path is only for controls with discovery_id"
                    ));
                }
                let topic = check_topic(
                    id,
                    "topic",
                    entry
                        .topic
                        .as_deref()
                        .ok_or_else(|| format!("control {id}: an mqtt control needs a topic"))?,
                )?;
                let state_topic = entry
                    .state_topic
                    .as_deref()
                    .map(|topic| check_topic(id, "state_topic", topic))
                    .transpose()?;
                if kind == Kind::Slider
                    && (entry.payload_on.is_some() || entry.payload_off.is_some())
                {
                    return Err(format!(
                        "control {id}: payload_on/payload_off are for switches; a slider sends 0-100"
                    ));
                }
                let payload = |given: &Option<String>, default: &str| {
                    let payload = given.as_deref().unwrap_or(default).trim().to_owned();
                    if payload.is_empty() {
                        Err(format!("control {id}: an empty payload"))
                    } else {
                        Ok(payload)
                    }
                };
                let payload_on = payload(&entry.payload_on, DEFAULT_MQTT_ON)?;
                let payload_off = payload(&entry.payload_off, DEFAULT_MQTT_OFF)?;
                if payload_on.eq_ignore_ascii_case(&payload_off) {
                    return Err(format!(
                        "control {id}: payload_on and payload_off are the same"
                    ));
                }
                Binding::Mqtt {
                    topic,
                    state_topic,
                    payload_on,
                    payload_off,
                }
            }
            other => return Err(format!("control {id}: unknown chip {other:?}")),
        };
        if entry.backlight && (kind != Kind::Slider || !matches!(binding, Binding::Pwm { .. })) {
            return Err(format!("control {id}: the backlight is a PWM slider"));
        }
        if !entry.backlight && id == BACKLIGHT_ID {
            return Err(format!(
                "control {id}: the id is kept for [display.backlight]"
            ));
        }
        Ok(Self {
            id: id.to_owned(),
            name: entry.name.trim().to_owned(),
            kind,
            // An mqtt device keeps its own state; sending at start-up would
            // overrule whoever set it meanwhile.
            restore: entry
                .restore
                .unwrap_or(kind == Kind::Slider && !binding.is_mqtt()),
            binding,
            hidden: entry.backlight,
            boost: entry.boost_on_overheat.unwrap_or(false),
        })
    }

    /// What an mqtt control sends for `value`: its on/off payload, or the
    /// level as a number. `None` for other chips.
    pub fn mqtt_payload(&self, value: Value) -> Option<String> {
        let Binding::Mqtt {
            payload_on,
            payload_off,
            ..
        } = &self.binding
        else {
            return None;
        };
        Some(match value {
            Value::On(true) => payload_on.clone(),
            Value::On(false) => payload_off.clone(),
            Value::Level(level) => level.to_string(),
        })
    }

    /// Reads a report on the state topic: a switch knows its own payloads
    /// (case ignored), and 1/0, true/false, on/off; a slider a number,
    /// rounded and kept to 0-100. `None` when it cannot tell.
    pub fn mqtt_value(&self, payload: &str) -> Option<Value> {
        let Binding::Mqtt {
            payload_on,
            payload_off,
            ..
        } = &self.binding
        else {
            return None;
        };
        let payload = payload.trim();
        match self.kind {
            Kind::Switch => {
                if payload.eq_ignore_ascii_case(payload_on) {
                    Some(Value::On(true))
                } else if payload.eq_ignore_ascii_case(payload_off) {
                    Some(Value::On(false))
                } else {
                    match payload.to_ascii_lowercase().as_str() {
                        "1" | "true" | "on" => Some(Value::On(true)),
                        "0" | "false" | "off" => Some(Value::On(false)),
                        _ => None,
                    }
                }
            }
            Kind::Slider => payload
                .parse::<f64>()
                .ok()
                .filter(|level| level.is_finite())
                .map(|level| Value::Level(level.round().clamp(0.0, f64::from(LEVEL_MAX)) as u32)),
        }
    }

    /// The value without a saved one: off, but the backlight starts bright.
    /// The PWM channel a PWM control drives.
    fn pwm_key(&self) -> Option<PwmKey> {
        match &self.binding {
            Binding::Pwm { chip, channel, .. } => Some((chip.clone(), *channel)),
            _ => None,
        }
    }

    fn off_value(&self) -> Value {
        match self.kind {
            Kind::Switch => Value::On(false),
            Kind::Slider if self.hidden => Value::Level(LEVEL_MAX),
            Kind::Slider => Value::Level(LEVEL_MIN),
        }
    }
}

/// Duty cycle in nanoseconds for a value of a PWM control: on and level
/// 100 are full, off and level 0 nothing (or `min_level` where 0 is not
/// off), the levels between spread over `min_level`..100 %.
fn pwm_duty_ns(value: Value, period_ns: u64, min_level: u32, off_at_zero: bool) -> u64 {
    let percent = match value {
        Value::On(true) => u64::from(LEVEL_MAX),
        Value::On(false) => 0,
        Value::Level(0) if off_at_zero => 0,
        Value::Level(level) => {
            let level = u64::from(level.min(LEVEL_MAX));
            let min = u64::from(min_level);
            min + (u64::from(LEVEL_MAX) - min) * level / u64::from(LEVEL_MAX)
        }
    };
    period_ns * percent / u64::from(LEVEL_MAX)
}

/// One PWM channel: period and duty cycle in nanoseconds, enabled.
pub trait PwmChannel: Send {
    fn apply(&mut self, period_ns: u64, duty_ns: u64) -> io::Result<()>;
    /// Stops the output (the line goes low).
    fn disable(&mut self) -> io::Result<()>;
}

/// Opens channel N of a PWM chip, e.g. /sys/class/pwm/pwmchip0.
pub type PwmOpener = Box<dyn Fn(&Path, u32) -> io::Result<Box<dyn PwmChannel>> + Send + Sync>;

/// A channel under /sys/class/pwm/pwmchipN/pwmM.
struct SysfsPwm {
    dir: PathBuf,
    period_ns: Option<u64>,
    enabled: bool,
}

impl SysfsPwm {
    fn write(&self, name: &str, value: impl std::fmt::Display) -> io::Result<()> {
        let path = self.dir.join(name);
        std::fs::write(&path, value.to_string())
            .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))
    }
}

impl PwmChannel for SysfsPwm {
    /// The duty cycle may never exceed the period, so it goes to 0 before a
    /// new period and to its value after.
    fn apply(&mut self, period_ns: u64, duty_ns: u64) -> io::Result<()> {
        if self.period_ns != Some(period_ns) {
            self.write("duty_cycle", 0)?;
            self.write("period", period_ns)?;
            self.period_ns = Some(period_ns);
        }
        self.write("duty_cycle", duty_ns.min(period_ns))?;
        if !self.enabled {
            self.write("enable", 1)?;
            self.enabled = true;
        }
        Ok(())
    }

    fn disable(&mut self) -> io::Result<()> {
        self.write("enable", 0)?;
        self.enabled = false;
        Ok(())
    }
}

/// Exports the channel unless it is, then waits until its files can be
/// written: udev hands them to the gpio group only after the export.
pub fn linux_pwm_opener() -> PwmOpener {
    Box::new(|chip, channel| {
        let dir = chip.join(format!("pwm{channel}"));
        if !dir.exists() {
            std::fs::write(chip.join("export"), channel.to_string()).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "exporting PWM channel {channel} of {}: {error}",
                        chip.display()
                    ),
                )
            })?;
        }
        let started = std::time::Instant::now();
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .open(dir.join("duty_cycle"))
            {
                Ok(_) => break,
                Err(error) if started.elapsed() >= PWM_EXPORT_WAIT => {
                    return Err(io::Error::new(
                        error.kind(),
                        format!("{}: {error}", dir.join("duty_cycle").display()),
                    ))
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(20)),
            }
        }
        Ok(Box::new(SysfsPwm {
            dir,
            period_ns: None,
            enabled: false,
        }) as Box<dyn PwmChannel>)
    })
}

/// One PWM channel in use: its driver while it can be driven. It has its
/// own lock, held for a whole change of the channel, so a fan kick or an
/// export that waits for udev holds up no one else (#370).
struct PwmOutput {
    channel: Option<Box<dyn PwmChannel>>,
    missing_reported: bool,
}

type PwmSlot = Arc<Mutex<PwmOutput>>;

fn lock_slot(slot: &PwmSlot) -> std::sync::MutexGuard<'_, PwmOutput> {
    slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

type PwmKey = (PathBuf, u32);

/// Writes to and reads from devices on an I2C bus; the real one goes
/// through /dev/i2c-N.
pub trait I2cBus: Send {
    fn write(&mut self, address: u16, bytes: &[u8]) -> io::Result<()>;
    /// Reads `buffer.len()` bytes starting at `register`.
    fn read(&mut self, address: u16, register: u8, buffer: &mut [u8]) -> io::Result<()>;
}

/// Opens the bus at a path, e.g. /dev/i2c-1.
pub type BusOpener = Box<dyn Fn(&Path) -> io::Result<Box<dyn I2cBus>> + Send + Sync>;

/// /dev/i2c-N through the I2C_SLAVE ioctl.
struct LinuxI2cBus {
    file: std::fs::File,
}

impl LinuxI2cBus {
    fn select(&mut self, address: u16) -> io::Result<()> {
        use std::os::fd::AsRawFd;
        const I2C_SLAVE: libc::c_ulong = 0x0703;
        // SAFETY: plain ioctl on an open descriptor with an integer argument.
        let result = unsafe {
            libc::ioctl(
                self.file.as_raw_fd(),
                I2C_SLAVE as _,
                libc::c_ulong::from(address),
            )
        };
        if result < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl I2cBus for LinuxI2cBus {
    fn write(&mut self, address: u16, bytes: &[u8]) -> io::Result<()> {
        use std::io::Write;
        self.select(address)?;
        let written = self.file.write(bytes)?;
        if written != bytes.len() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                format!("wrote {written} of {} bytes", bytes.len()),
            ));
        }
        Ok(())
    }

    /// Register pointer first, then the bytes; the MCP23017 keeps the
    /// pointer across the stop in between.
    fn read(&mut self, address: u16, register: u8, buffer: &mut [u8]) -> io::Result<()> {
        use std::io::Read;
        self.write(address, &[register])?;
        let read = self.file.read(buffer)?;
        if read != buffer.len() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!("read {read} of {} bytes", buffer.len()),
            ));
        }
        Ok(())
    }
}

/// An output line that holds a chip's /RESET.
pub trait ResetLine: Send {
    fn set(&mut self, high: bool) -> io::Result<()>;
}

/// Requests a GPIO line as output, already high, from a GPIO chip.
pub type ResetOpener = Box<dyn Fn(&Path, u32) -> io::Result<Box<dyn ResetLine>> + Send + Sync>;

struct CdevResetLine {
    request: gpiocdev::Request,
    line: u32,
}

impl ResetLine for CdevResetLine {
    fn set(&mut self, high: bool) -> io::Result<()> {
        let value = if high {
            gpiocdev::line::Value::Active
        } else {
            gpiocdev::line::Value::Inactive
        };
        self.request
            .set_value(self.line, value)
            .map_err(|error| io::Error::other(error.to_string()))
    }
}

pub fn linux_reset_opener() -> ResetOpener {
    Box::new(|chip, line| {
        let request = gpiocdev::Request::builder()
            .on_chip(chip)
            .with_consumer("carnine-backend")
            .with_line(line)
            .as_output(gpiocdev::line::Value::Active)
            .request()
            .map_err(|error| io::Error::other(error.to_string()))?;
        Ok(Box::new(CdevResetLine { request, line }) as Box<dyn ResetLine>)
    })
}

pub fn linux_bus_opener() -> BusOpener {
    Box::new(|path| {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;
        Ok(Box::new(LinuxI2cBus { file }) as Box<dyn I2cBus>)
    })
}

/// One MCP23017: which of its pins are configured, and their output latch.
struct Mcp23017 {
    bus_path: PathBuf,
    address: u16,
    bus: Option<Box<dyn I2cBus>>,
    used_pins: u16,
    latch: u16,
    available: bool,
    reset: Option<(PathBuf, u32)>,
    reset_line: Option<Box<dyn ResetLine>>,
    /// Its absence is in the log already; the retries every few seconds
    /// stay quiet until it answers again.
    missing_reported: bool,
}

impl Mcp23017 {
    fn bus(&mut self, opener: &BusOpener) -> io::Result<&mut Box<dyn I2cBus>> {
        if self.bus.is_none() {
            self.bus = Some(opener(&self.bus_path)?);
        }
        Ok(self.bus.as_mut().expect("just opened"))
    }

    /// Takes the chip out of reset where a GPIO holds it: the first time by
    /// requesting the line high, after that with a short low pulse, so a
    /// chip that stopped answering starts from scratch.
    fn release_reset(&mut self, reset_opener: &ResetOpener) -> io::Result<()> {
        let Some((chip, line)) = &self.reset else {
            return Ok(());
        };
        match self.reset_line.as_mut() {
            None => {
                let reset_line = reset_opener(chip, *line).map_err(|error| {
                    io::Error::new(
                        error.kind(),
                        format!("reset GPIO {line} on {}: {error}", chip.display()),
                    )
                })?;
                self.reset_line = Some(reset_line);
            }
            Some(reset_line) => {
                reset_line.set(false)?;
                std::thread::sleep(RESET_SETTLE);
                reset_line.set(true)?;
            }
        }
        std::thread::sleep(RESET_SETTLE);
        Ok(())
    }

    /// Latch first, then the direction: a pin turns into an output already
    /// at its right level.
    fn initialise(&mut self, opener: &BusOpener, reset_opener: &ResetOpener) -> io::Result<()> {
        self.release_reset(reset_opener)?;
        let [latch_a, latch_b] = self.latch.to_le_bytes();
        let [inputs_a, inputs_b] = (!self.used_pins).to_le_bytes();
        let address = self.address;
        let bus = self.bus(opener)?;
        bus.write(address, &[MCP23017_OLATA, latch_a, latch_b])?;
        bus.write(address, &[MCP23017_IODIRA, inputs_a, inputs_b])
    }

    /// Whether the chip still holds the directions it was given. A chip
    /// that lost its supply or saw a reset for a moment answers again but
    /// is back at all inputs, and writing the latch alone switches nothing.
    fn holds_setup(&mut self, opener: &BusOpener) -> io::Result<bool> {
        let expected = (!self.used_pins).to_le_bytes();
        let address = self.address;
        let mut directions = [0u8; 2];
        self.bus(opener)?
            .read(address, MCP23017_IODIRA, &mut directions)?;
        Ok(directions == expected)
    }

    fn write_latch(&mut self, opener: &BusOpener) -> io::Result<()> {
        let [latch_a, latch_b] = self.latch.to_le_bytes();
        let address = self.address;
        self.bus(opener)?
            .write(address, &[MCP23017_OLATA, latch_a, latch_b])
    }
}

type ChipKey = (PathBuf, u16);

struct Inner {
    controls: Vec<Control>,
    states: Vec<ControlState>,
    chips: HashMap<ChipKey, Mcp23017>,
    pwm_outputs: HashMap<PwmKey, PwmSlot>,
    /// Which PWM channels are driven; kept here, not in the channel's
    /// lock, so the availability is known without waiting for a channel.
    pwm_available: HashMap<PwmKey, bool>,
    opener: BusOpener,
    reset_opener: ResetOpener,
    database_path: Option<PathBuf>,
    /// Set by [`ControlHub::shut_down`]: nothing touches a chip after it, so
    /// the retry every few seconds cannot lift the reset again.
    shutting_down: bool,
    /// The CPU is overheated and the boosted controls run at full.
    boosting: bool,
    /// Own values of the boosted controls while `boosting`.
    normal: HashMap<String, Value>,
    /// The broker connection of the mqtt controls, once attached.
    mqtt: Option<Arc<dyn MqttLink>>,
    /// The broker is connected; the mqtt controls are available.
    mqtt_connected: bool,
    /// The values with `restore` went out on the first connect.
    mqtt_restored: bool,
    /// Discovered devices by control id (#134 A).
    discovered: HashMap<String, Device>,
    /// What each discovered device reported last, by control id.
    reported: HashMap<String, Last>,
    /// The config topic each discovered device came from, by control id.
    discovered_from: HashMap<String, String>,
    /// The last payload on each availability topic, newest last.
    availability_seen: Vec<(String, String)>,
}

/// Keeps the state of every control and drives the chips. Clients read the
/// list, subscribe to changes and set values through it.
///
/// Lock order: a PWM channel's lock before the hub's, never the other way.
/// Readers take neither: they get the controls (fixed after the start) and
/// a copy of the states that every release of the hub's lock refreshes.
pub struct ControlHub {
    inner: Mutex<Inner>,
    controls: Vec<Control>,
    view: Mutex<Vec<ControlState>>,
    pwm_opener: PwmOpener,
    changes: broadcast::Sender<ControlState>,
}

impl std::fmt::Debug for ControlHub {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ControlHub")
            .field("states", &self.states())
            .finish_non_exhaustive()
    }
}

/// The hub's lock; on release it copies the states for the readers.
struct HubGuard<'a> {
    inner: std::sync::MutexGuard<'a, Inner>,
    view: &'a Mutex<Vec<ControlState>>,
}

impl std::ops::Deref for HubGuard<'_> {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.inner
    }
}

impl std::ops::DerefMut for HubGuard<'_> {
    fn deref_mut(&mut self) -> &mut Inner {
        &mut self.inner
    }
}

impl Drop for HubGuard<'_> {
    fn drop(&mut self) {
        let mut view = self
            .view
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if *view != self.inner.states {
            view.clone_from(&self.inner.states);
        }
    }
}

impl ControlHub {
    /// Builds the controls from the configuration, skipping broken entries
    /// and duplicate ids with an error in the log, restores the saved values
    /// and puts them on the chips. A chip that does not answer leaves its
    /// controls unavailable; [`ControlHub::retry_unavailable`] tries again.
    pub fn new(
        entries: &[ControlConfig],
        opener: BusOpener,
        reset_opener: ResetOpener,
        database_path: Option<PathBuf>,
    ) -> Self {
        Self::with_pwm(
            entries,
            opener,
            reset_opener,
            linux_pwm_opener(),
            database_path,
        )
    }

    /// [`ControlHub::new`] with its own way to open PWM channels.
    pub fn with_pwm(
        entries: &[ControlConfig],
        opener: BusOpener,
        reset_opener: ResetOpener,
        pwm_opener: PwmOpener,
        database_path: Option<PathBuf>,
    ) -> Self {
        let mut controls: Vec<Control> = Vec::new();
        for entry in entries {
            match Control::from_config(entry) {
                Ok(control) if controls.iter().any(|known| known.id == control.id) => {
                    error!(id = %control.id, "control skipped: its id is used twice");
                }
                Ok(control) => controls.push(control),
                Err(reason) => error!(reason = %reason, "control skipped"),
            }
        }
        let saved = database_path
            .as_deref()
            .and_then(|path| {
                crate::database::Database::open(path)
                    .and_then(|database| database.load_control_states())
                    .map_err(|error| warn!(error = %error, "loading control states failed"))
                    .ok()
            })
            .unwrap_or_default();
        let states = controls
            .iter()
            .map(|control| {
                let saved = saved.get(&control.id).copied();
                // A discovered device shows what it reported last until it
                // reports again; nothing is sent for it (#134 A, Michael
                // 13.12.: "Weg 2").
                let shows_saved =
                    control.restore || matches!(control.binding, Binding::Discovered { .. });
                let value = match (shows_saved, control.kind, saved) {
                    (true, Kind::Switch, Some((Some(on), _))) => Value::On(on),
                    (true, Kind::Slider, Some((_, Some(level)))) => {
                        Value::Level(level.min(LEVEL_MAX))
                    }
                    _ => control.off_value(),
                };
                ControlState {
                    id: control.id.clone(),
                    value,
                    available: true,
                }
            })
            .collect::<Vec<_>>();

        let mut chips: HashMap<ChipKey, Mcp23017> = HashMap::new();
        for (control, state) in controls.iter().zip(&states) {
            if let Binding::Mcp23017 {
                bus,
                address,
                pin,
                reset,
            } = &control.binding
            {
                let chip = chips
                    .entry((bus.clone(), *address))
                    .or_insert_with(|| Mcp23017 {
                        bus_path: bus.clone(),
                        address: *address,
                        bus: None,
                        used_pins: 0,
                        latch: 0,
                        available: false,
                        reset: reset.clone(),
                        reset_line: None,
                        missing_reported: false,
                    });
                if chip.reset != *reset {
                    warn!(id = %control.id, "controls of one MCP23017 name different reset GPIOs; the first one counts");
                }
                if chip.used_pins & (1 << pin) != 0 {
                    warn!(id = %control.id, pin, "MCP23017 pin used by two controls");
                }
                chip.used_pins |= 1 << pin;
                if state.value == Value::On(true) {
                    chip.latch |= 1 << pin;
                }
            }
        }
        let mut pwm_outputs: HashMap<PwmKey, PwmSlot> = HashMap::new();
        let mut pwm_available: HashMap<PwmKey, bool> = HashMap::new();
        for control in &controls {
            if let Binding::Pwm { chip, channel, .. } = &control.binding {
                if pwm_outputs.contains_key(&(chip.clone(), *channel)) {
                    warn!(id = %control.id, channel, "PWM channel used by two controls");
                }
                pwm_outputs.insert(
                    (chip.clone(), *channel),
                    Arc::new(Mutex::new(PwmOutput {
                        channel: None,
                        missing_reported: false,
                    })),
                );
                pwm_available.insert((chip.clone(), *channel), false);
            }
        }
        let (changes, _) = broadcast::channel(64);
        let hub = Self {
            view: Mutex::new(states.clone()),
            controls: controls.clone(),
            pwm_opener,
            inner: Mutex::new(Inner {
                controls,
                states,
                chips,
                pwm_outputs,
                pwm_available,
                opener,
                reset_opener,
                database_path,
                shutting_down: false,
                boosting: false,
                normal: HashMap::new(),
                mqtt: None,
                mqtt_connected: false,
                mqtt_restored: false,
                discovered: HashMap::new(),
                reported: HashMap::new(),
                discovered_from: HashMap::new(),
                availability_seen: Vec::new(),
            }),
            changes,
        };
        {
            let mut inner = hub.lock();
            let keys: Vec<ChipKey> = inner.chips.keys().cloned().collect();
            for key in keys {
                Self::bring_up(&mut inner, &key);
            }
            Self::refresh_availability(&mut inner);
        }
        hub.bring_up_pwm();
        info!(controls = hub.controls.len(), "controls ready");
        hub
    }

    fn lock(&self) -> HubGuard<'_> {
        HubGuard {
            inner: self
                .inner
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
            view: &self.view,
        }
    }

    fn bring_up(inner: &mut Inner, key: &ChipKey) -> bool {
        let Inner {
            chips,
            opener,
            reset_opener,
            ..
        } = inner;
        let chip = chips.get_mut(key).expect("known chip");
        match chip.initialise(opener, reset_opener) {
            Ok(()) => {
                if !chip.available {
                    info!(bus = %key.0.display(), address = format!("{:#04x}", key.1), "MCP23017 answers");
                }
                chip.available = true;
                chip.missing_reported = false;
            }
            Err(error) => {
                if !chip.missing_reported {
                    warn!(bus = %key.0.display(), address = format!("{:#04x}", key.1), error = %error, "MCP23017 does not answer");
                    chip.missing_reported = true;
                }
                chip.available = false;
                chip.bus = None;
            }
        }
        chip.available
    }

    /// Opens the PWM channels that are not driven yet and puts the current
    /// value on them, a fan with its start-up kick. Each channel is driven
    /// with only its own lock held.
    fn bring_up_pwm(&self) {
        let pending: Vec<(usize, PwmKey, PwmSlot)> = {
            let inner = self.lock();
            inner
                .controls
                .iter()
                .enumerate()
                .filter_map(|(index, control)| {
                    let key = control.pwm_key()?;
                    let slot = Arc::clone(&inner.pwm_outputs[&key]);
                    Some((index, key, slot))
                })
                .filter(|(_, key, _)| !inner.pwm_available[key])
                .collect()
        };
        for (index, key, slot) in pending {
            let control = &self.controls[index];
            let mut output = lock_slot(&slot);
            let value = {
                let inner = self.lock();
                if inner.shutting_down {
                    return;
                }
                if inner.pwm_available[&key] {
                    continue;
                }
                inner.states[index].value
            };
            let result = Self::drive_pwm(
                &self.pwm_opener,
                &mut output,
                false,
                control,
                control.off_value(),
                value,
            );
            let mut inner = self.lock();
            Self::note_pwm(&mut inner, control, &key, result.is_ok());
            if let Err(error) = result {
                if !output.missing_reported {
                    warn!(id = %control.id, chip = %key.0.display(), channel = key.1, error = %error, "PWM channel cannot be driven");
                    output.missing_reported = true;
                }
            }
            for state in Self::refresh_availability(&mut inner) {
                let _ = self.changes.send(state);
            }
        }
    }

    /// Puts `value` on the PWM channel of `control`, opening it first if
    /// needed; from off to on a kick at full duty comes first. Called with
    /// the channel's lock only: opening may wait for udev and the kick
    /// sleeps.
    fn drive_pwm(
        opener: &PwmOpener,
        output: &mut PwmOutput,
        available: bool,
        control: &Control,
        previous: Value,
        value: Value,
    ) -> io::Result<()> {
        let Binding::Pwm {
            chip,
            channel,
            period_ns,
            min_level,
            kick,
            off_at_zero,
            ..
        } = &control.binding
        else {
            return Ok(());
        };
        let result = (|| {
            if output.channel.is_none() {
                output.channel = Some(opener(chip, *channel)?);
            }
            let driver = output.channel.as_mut().expect("just opened");
            let duty = pwm_duty_ns(value, *period_ns, *min_level, *off_at_zero);
            let was_off =
                !available || pwm_duty_ns(previous, *period_ns, *min_level, *off_at_zero) == 0;
            if duty > 0 && was_off && !kick.is_zero() {
                driver.apply(*period_ns, *period_ns)?;
                std::thread::sleep(*kick);
            }
            driver.apply(*period_ns, duty)
        })();
        match &result {
            Ok(()) => output.missing_reported = false,
            Err(_) => output.channel = None,
        }
        result
    }

    /// Notes whether the channel of `control` could be driven.
    fn note_pwm(inner: &mut Inner, control: &Control, key: &PwmKey, driven: bool) {
        let was = inner.pwm_available.insert(key.clone(), driven);
        if driven && was != Some(true) {
            info!(id = %control.id, chip = %key.0.display(), channel = key.1, "PWM channel driven");
        }
    }

    /// Sets `available` of every state from its chip; returns the states
    /// that changed.
    fn refresh_availability(inner: &mut Inner) -> Vec<ControlState> {
        let mut changed = Vec::new();
        for (control, state) in inner.controls.iter().zip(inner.states.iter_mut()) {
            let available = match &control.binding {
                Binding::Demo => true,
                Binding::Mcp23017 { bus, address, .. } => inner
                    .chips
                    .get(&(bus.clone(), *address))
                    .is_some_and(|chip| chip.available),
                Binding::Pwm { chip, channel, .. } => inner
                    .pwm_available
                    .get(&(chip.clone(), *channel))
                    .copied()
                    .unwrap_or(false),
                Binding::Mqtt { .. } => inner.mqtt_connected,
                // Available while the device says so, before its first
                // report too: the page shows the last known value meanwhile
                // (Michael 13.12.: "Weg 2").
                Binding::Discovered { .. } => {
                    inner.mqtt_connected
                        && inner
                            .discovered
                            .get(&control.id)
                            .is_some_and(|device| device.available(&inner.availability_seen))
                }
            };
            if state.available != available {
                state.available = available;
                changed.push(state.clone());
            }
        }
        changed
    }

    pub fn controls(&self) -> Vec<Control> {
        self.controls.clone()
    }

    pub fn states(&self) -> Vec<ControlState> {
        self.view
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// The state of one control, `None` for an unknown id.
    pub fn state(&self, id: &str) -> Option<ControlState> {
        self.view
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .find(|state| state.id == id)
            .cloned()
    }

    /// Changes after the current states; [`ControlHub::states`] first, then
    /// this, gives a client the full picture.
    pub fn subscribe(&self) -> broadcast::Receiver<ControlState> {
        self.changes.subscribe()
    }

    pub fn set(&self, id: &str, value: Value) -> Result<ControlState, SetError> {
        let mut inner = self.lock();
        if inner.shutting_down {
            return Err(SetError::Unavailable(
                "the backend is shutting down".to_owned(),
            ));
        }
        let index = inner
            .controls
            .iter()
            .position(|control| control.id == id)
            .ok_or(SetError::NotFound)?;
        let control = inner.controls[index].clone();
        match (control.kind, value) {
            (Kind::Switch, Value::On(_)) => {}
            (Kind::Slider, Value::Level(level)) if level <= LEVEL_MAX => {}
            (Kind::Slider, Value::Level(level)) => {
                return Err(SetError::InvalidValue(format!(
                    "level {level} is not {LEVEL_MIN}-{LEVEL_MAX}"
                )))
            }
            (Kind::Switch, Value::Level(_)) => {
                return Err(SetError::InvalidValue(format!("{id} is a switch")))
            }
            (Kind::Slider, Value::On(_)) => {
                return Err(SetError::InvalidValue(format!("{id} is a slider")))
            }
        }

        if let Some(key) = control.pwm_key() {
            let slot = Arc::clone(&inner.pwm_outputs[&key]);
            drop(inner);
            return self.set_pwm(index, &control, &key, &slot, value);
        }

        // While the CPU is overheated a boosted control stays at full; what
        // is set now is its own value for afterwards.
        if inner.boosting && control.boost {
            return Ok(self.set_aside(&mut inner, index, value));
        }
        inner.normal.remove(id);

        self.put_on_hardware(&mut inner, index, value)?;
        // A discovered device with a state topic switches when it says so,
        // not when we asked (#134 A).
        if matches!(control.binding, Binding::Discovered { .. })
            && inner
                .discovered
                .get(id)
                .is_some_and(|device| device.state_topic.is_some())
        {
            info!(id, ?value, "control sent, waiting for the device's report");
            return Ok(inner.states[index].clone());
        }
        let state = ControlState {
            id: id.to_owned(),
            value,
            available: true,
        };
        inner.states[index] = state.clone();
        Self::save(&inner, id, value);
        info!(id, ?value, "control set");
        let _ = self.changes.send(state.clone());
        Ok(state)
    }

    /// Keeps `value` as the own value of a boosted control while the CPU
    /// is overheated; the control stays at full.
    fn set_aside(&self, inner: &mut Inner, index: usize, value: Value) -> ControlState {
        let id = inner.controls[index].id.clone();
        inner.normal.insert(id.clone(), value);
        Self::save(inner, &id, value);
        info!(id, ?value, "control set for after the overheat boost");
        let state = inner.states[index].clone();
        let _ = self.changes.send(state.clone());
        state
    }

    /// [`ControlHub::set`] for a PWM control: the channel's lock for the
    /// whole change, the hub's only before and after driving it.
    fn set_pwm(
        &self,
        index: usize,
        control: &Control,
        key: &PwmKey,
        slot: &PwmSlot,
        value: Value,
    ) -> Result<ControlState, SetError> {
        let id = control.id.as_str();
        let mut output = lock_slot(slot);
        let (previous, available) = {
            let mut inner = self.lock();
            if inner.shutting_down {
                return Err(SetError::Unavailable(
                    "the backend is shutting down".to_owned(),
                ));
            }
            if inner.boosting && control.boost {
                return Ok(self.set_aside(&mut inner, index, value));
            }
            inner.normal.remove(id);
            (inner.states[index].value, inner.pwm_available[key])
        };
        let result = Self::drive_pwm(
            &self.pwm_opener,
            &mut output,
            available,
            control,
            previous,
            value,
        );
        let mut inner = self.lock();
        Self::note_pwm(&mut inner, control, key, result.is_ok());
        if let Err(error) = result {
            warn!(id, error = %error, "setting a control failed");
            for state in Self::refresh_availability(&mut inner) {
                let _ = self.changes.send(state);
            }
            return Err(SetError::Unavailable(error.to_string()));
        }
        for state in Self::refresh_availability(&mut inner) {
            if state.id != id {
                let _ = self.changes.send(state);
            }
        }
        let state = ControlState {
            id: id.to_owned(),
            value,
            available: true,
        };
        inner.states[index] = state.clone();
        Self::save(&inner, id, value);
        info!(id, ?value, "control set");
        let _ = self.changes.send(state.clone());
        Ok(state)
    }

    /// Writes `value` of control `index` to its chip. On failure the
    /// controls of that chip turn unavailable (and are announced).
    fn put_on_hardware(
        &self,
        inner: &mut Inner,
        index: usize,
        value: Value,
    ) -> Result<(), SetError> {
        let control = inner.controls[index].clone();
        let id = control.id.as_str();
        if let Binding::Mcp23017 {
            bus, address, pin, ..
        } = &control.binding
        {
            let key = (bus.clone(), *address);
            let Inner {
                chips,
                opener,
                reset_opener,
                ..
            } = &mut *inner;
            let chip = chips.get_mut(&key).expect("known chip");
            let previous = chip.latch;
            if value == Value::On(true) {
                chip.latch |= 1 << pin;
            } else {
                chip.latch &= !(1 << pin);
            }
            // A chip that was away gets its whole setup again.
            let result = if chip.available {
                chip.write_latch(opener)
            } else {
                chip.initialise(opener, reset_opener)
            };
            if let Err(error) = result {
                chip.latch = previous;
                chip.available = false;
                chip.missing_reported = true;
                chip.bus = None;
                warn!(id, error = %error, "setting a control failed");
                for state in Self::refresh_availability(inner) {
                    let _ = self.changes.send(state);
                }
                return Err(SetError::Unavailable(error.to_string()));
            }
            chip.available = true;
            chip.missing_reported = false;
            for state in Self::refresh_availability(inner) {
                if state.id != id {
                    let _ = self.changes.send(state);
                }
            }
        }

        if let Binding::Mqtt { topic, .. } = &control.binding {
            let link = inner
                .mqtt
                .as_ref()
                .filter(|_| inner.mqtt_connected)
                .ok_or_else(|| {
                    SetError::Unavailable("not connected to the MQTT broker".to_owned())
                })?;
            let payload = control.mqtt_payload(value).expect("an mqtt control");
            if let Err(error) = link.publish(topic, &payload) {
                warn!(id, topic, error = %error, "setting a control failed");
                return Err(SetError::Unavailable(error.to_string()));
            }
        }

        if matches!(control.binding, Binding::Discovered { .. }) {
            let link = inner
                .mqtt
                .as_ref()
                .filter(|_| inner.mqtt_connected)
                .ok_or_else(|| {
                    SetError::Unavailable("not connected to the MQTT broker".to_owned())
                })?;
            let device = inner.discovered.get(id).ok_or_else(|| {
                SetError::Unavailable("the device has not announced itself (discovery)".to_owned())
            })?;
            // Unlike a chip, nothing here can bring it back by trying.
            if !inner.states[index].available {
                return Err(SetError::Unavailable(
                    "the device says it is offline".to_owned(),
                ));
            }
            for (topic, payload) in device.commands(value) {
                if let Err(error) = link.publish(&topic, &payload) {
                    warn!(id, topic, error = %error, "setting a control failed");
                    return Err(SetError::Unavailable(error.to_string()));
                }
            }
        }

        // PWM controls go through set_pwm and boost_pwm: no hub lock
        // while their channel is driven.
        Ok(())
    }

    fn save(inner: &Inner, id: &str, value: Value) {
        let Some(path) = &inner.database_path else {
            return;
        };
        let (switch_on, level) = match value {
            Value::On(on) => (Some(on), None),
            Value::Level(level) => (None, Some(level)),
        };
        if let Err(error) = crate::database::Database::open(path)
            .and_then(|database| database.save_control_state(id, switch_on, level))
        {
            warn!(id, error = %error, "saving a control state failed");
        }
    }

    /// Gives the mqtt controls their broker connection; until
    /// [`ControlHub::mqtt_connected`] says so they stay unavailable.
    pub fn attach_mqtt(&self, link: Arc<dyn MqttLink>) {
        self.lock().mqtt = Some(link);
    }

    /// Whether any control has chip "mqtt", so a connection is worth it.
    pub fn uses_mqtt(&self) -> bool {
        self.lock()
            .controls
            .iter()
            .any(|control| control.binding.is_mqtt())
    }

    /// Whether any control takes its device from discovery, so the
    /// discovery configs are worth subscribing to.
    pub fn wants_discovery(&self) -> bool {
        self.lock()
            .controls
            .iter()
            .any(|control| matches!(control.binding, Binding::Discovered { .. }))
    }

    /// A discovery config arrived on `topic` (`component`, object id from
    /// the topic): every control whose `discovery_id` is its unique_id or
    /// object id takes the device from it. An empty one, or one under
    /// another id, on the topic a device came from removes that device.
    /// Gives the topics to subscribe to for the devices taken.
    pub fn mqtt_discovery_config(
        &self,
        topic: &str,
        component: &str,
        object_id: &str,
        payload: &[u8],
    ) -> Vec<String> {
        let mut inner = self.lock();
        if inner.shutting_down {
            return Vec::new();
        }
        let payload = String::from_utf8_lossy(payload);
        let unique_id = Device::unique_id(&payload);
        let mut topics = Vec::new();
        for index in 0..inner.controls.len() {
            let control = inner.controls[index].clone();
            let Binding::Discovered {
                discovery_id,
                state_path,
            } = &control.binding
            else {
                continue;
            };
            let id = control.id.as_str();
            let named = unique_id.as_deref() == Some(discovery_id.as_str())
                || (unique_id.is_none() && object_id == discovery_id);
            let came_from_here = inner.discovered_from.get(id).map(String::as_str) == Some(topic);
            if !named && !came_from_here {
                continue;
            }
            if payload.trim().is_empty() || !named {
                inner.discovered_from.remove(id);
                if inner.discovered.remove(id).is_some() {
                    inner.reported.remove(id);
                    warn!(id, topic, "discovered device removed by its owner");
                }
                continue;
            }
            match Device::parse(component, &payload, control.kind, state_path.as_deref()) {
                Ok(device) => {
                    topics.extend(device.topics());
                    if inner.discovered.get(id) != Some(&device) {
                        info!(id, component, command_topic = %device.command_topic, "device taken from discovery");
                        inner.reported.remove(id);
                        inner.discovered.insert(id.to_owned(), device);
                    }
                    inner
                        .discovered_from
                        .insert(id.to_owned(), topic.to_owned());
                }
                Err(reason) => {
                    warn!(
                        id,
                        component, reason, "discovery config not usable for this control"
                    );
                    inner.discovered_from.remove(id);
                    inner.discovered.remove(id);
                    inner.reported.remove(id);
                }
            }
        }
        for state in Self::refresh_availability(&mut inner) {
            let _ = self.changes.send(state);
        }
        topics.sort();
        topics.dedup();
        topics
    }

    /// The state topics to subscribe to, each once, with those of the
    /// devices already discovered.
    pub fn mqtt_state_topics(&self) -> Vec<String> {
        let inner = self.lock();
        let mut topics: Vec<String> = Vec::new();
        for device in inner.discovered.values() {
            for topic in device.topics() {
                if !topics.contains(&topic) {
                    topics.push(topic);
                }
            }
        }
        for control in &inner.controls {
            if let Binding::Mqtt {
                state_topic: Some(topic),
                ..
            } = &control.binding
            {
                if !topics.contains(topic) {
                    topics.push(topic.clone());
                }
            }
        }
        topics
    }

    /// The broker connection came or went. The mqtt controls follow it; on
    /// the first connect those with `restore` send their value.
    pub fn mqtt_connected(&self, connected: bool) {
        let mut inner = self.lock();
        if inner.shutting_down || inner.mqtt_connected == connected {
            return;
        }
        inner.mqtt_connected = connected;
        if connected && !inner.mqtt_restored {
            inner.mqtt_restored = true;
            for index in 0..inner.controls.len() {
                let control = &inner.controls[index];
                let Binding::Mqtt { topic, .. } = &control.binding else {
                    continue;
                };
                if !control.restore {
                    continue;
                }
                let value = inner.states[index].value;
                let payload = control.mqtt_payload(value).expect("an mqtt control");
                if let Some(link) = &inner.mqtt {
                    match link.publish(topic, &payload) {
                        Ok(()) => info!(id = %control.id, ?value, "mqtt control restored"),
                        Err(error) => {
                            warn!(id = %control.id, error = %error, "restoring an mqtt control failed")
                        }
                    }
                }
            }
        }
        for state in Self::refresh_availability(&mut inner) {
            let _ = self.changes.send(state);
        }
    }

    /// A message on a state topic: every control reading that topic takes
    /// the value it can make of it, which is saved like a set value.
    pub fn mqtt_message(&self, topic: &str, payload: &[u8]) {
        let mut inner = self.lock();
        if inner.shutting_down {
            return;
        }
        let payload = String::from_utf8_lossy(payload);
        for index in 0..inner.controls.len() {
            let control = &inner.controls[index];
            let Binding::Mqtt {
                state_topic: Some(state_topic),
                ..
            } = &control.binding
            else {
                continue;
            };
            if state_topic != topic {
                continue;
            }
            let id = control.id.clone();
            let Some(value) = control.mqtt_value(&payload) else {
                debug!(id, topic, payload = %payload, "mqtt state not understood");
                continue;
            };
            if inner.states[index].value == value {
                continue;
            }
            inner.states[index].value = value;
            Self::save(&inner, &id, value);
            info!(id, ?value, "control reported over mqtt");
            let _ = self.changes.send(inner.states[index].clone());
        }
        Self::discovered_message(&mut inner, topic, &payload, &self.changes);
    }

    /// A message for the discovered devices (#134 A): availability topics
    /// keep their last payload, state topics give the device's value.
    fn discovered_message(
        inner: &mut Inner,
        topic: &str,
        payload: &str,
        changes: &broadcast::Sender<ControlState>,
    ) {
        if inner.discovered.is_empty() {
            return;
        }
        if inner
            .discovered
            .values()
            .any(|device| device.availability.iter().any(|entry| entry.topic == topic))
        {
            inner.availability_seen.retain(|(seen, _)| seen != topic);
            inner
                .availability_seen
                .push((topic.to_owned(), payload.to_owned()));
        }
        for index in 0..inner.controls.len() {
            let control = &inner.controls[index];
            let Some(device) = inner.discovered.get(&control.id) else {
                continue;
            };
            let last = inner.reported.get(&control.id).cloned().unwrap_or_default();
            let Some(next) = device.report(topic, payload, control.kind, &last) else {
                continue;
            };
            let value = device.value(control.kind, &next);
            let id = control.id.clone();
            inner.reported.insert(id.clone(), next);
            let Some(value) = value else { continue };
            if inner.states[index].value == value {
                continue;
            }
            inner.states[index].value = value;
            Self::save(inner, &id, value);
            info!(id, ?value, "discovered device reported");
            let _ = changes.send(inner.states[index].clone());
        }
        for state in Self::refresh_availability(inner) {
            let _ = changes.send(state);
        }
    }

    /// Follows the CPU overheat warning (#70): on, every control with
    /// `boost_on_overheat` goes to full (on, 100 %) and keeps its own value
    /// aside; off, each goes back to its own value. Nothing of it is saved,
    /// so a restart during the warning starts from the own value.
    pub fn set_overheated(&self, overheated: bool) {
        let boosted: Vec<usize> = {
            let mut inner = self.lock();
            if inner.shutting_down || inner.boosting == overheated {
                return;
            }
            inner.boosting = overheated;
            if overheated {
                warn!("CPU overheated: boosting the controls with boost_on_overheat");
            } else {
                info!("CPU cooled down: boosted controls back to their own values");
            }
            (0..inner.controls.len())
                .filter(|&index| inner.controls[index].boost)
                .collect()
        };
        // One control at a time; a PWM channel under its own lock (#370).
        for index in boosted {
            let control = &self.controls[index];
            let Some(key) = control.pwm_key() else {
                let mut inner = self.lock();
                if inner.shutting_down || inner.boosting != overheated {
                    return;
                }
                let target = Self::boost_target(&mut inner, index, overheated);
                // A chip that does not answer keeps the old value in the
                // state, so its retry puts back what the state says.
                if self.put_on_hardware(&mut inner, index, target).is_ok() {
                    inner.states[index].value = target;
                    info!(id = %control.id, value = ?target, "control follows the CPU temperature");
                    let _ = self.changes.send(inner.states[index].clone());
                }
                continue;
            };
            let slot = Arc::clone(&self.lock().pwm_outputs[&key]);
            let mut output = lock_slot(&slot);
            let (previous, target, available) = {
                let mut inner = self.lock();
                if inner.shutting_down || inner.boosting != overheated {
                    return;
                }
                let target = Self::boost_target(&mut inner, index, overheated);
                (inner.states[index].value, target, inner.pwm_available[&key])
            };
            let result = Self::drive_pwm(
                &self.pwm_opener,
                &mut output,
                available,
                control,
                previous,
                target,
            );
            let mut inner = self.lock();
            Self::note_pwm(&mut inner, control, &key, result.is_ok());
            match result {
                Ok(()) => {
                    inner.states[index].value = target;
                    info!(id = %control.id, value = ?target, "control follows the CPU temperature");
                    let _ = self.changes.send(inner.states[index].clone());
                }
                Err(error) => warn!(id = %control.id, error = %error, "setting a control failed"),
            }
            for state in Self::refresh_availability(&mut inner) {
                let _ = self.changes.send(state);
            }
        }
    }

    /// The value of boosted control `index` on an overheat change: full on
    /// (keeping its own value aside, unless one is set aside already), its
    /// own value on cooling down.
    fn boost_target(inner: &mut Inner, index: usize, overheated: bool) -> Value {
        let id = inner.controls[index].id.clone();
        let current = inner.states[index].value;
        if overheated {
            inner.normal.entry(id).or_insert(current);
            match inner.controls[index].kind {
                Kind::Switch => Value::On(true),
                Kind::Slider => Value::Level(LEVEL_MAX),
            }
        } else {
            inner.normal.remove(&id).unwrap_or(current)
        }
    }

    /// Puts every chip with a reset GPIO back into reset, which turns all
    /// its outputs off, and stops the PWM outputs that go off on exit (not
    /// the backlight), before the backend exits.
    pub fn shut_down(&self) {
        let stop: Vec<(PwmKey, PwmSlot)> = {
            let mut inner = self.lock();
            inner.shutting_down = true;
            inner
                .controls
                .iter()
                .filter_map(|control| match &control.binding {
                    Binding::Pwm {
                        chip,
                        channel,
                        off_on_exit: true,
                        ..
                    } => {
                        let key = (chip.clone(), *channel);
                        let slot = Arc::clone(&inner.pwm_outputs[&key]);
                        Some((key, slot))
                    }
                    _ => None,
                })
                .collect()
        };
        // Waits for a change in progress on the channel, a kick included;
        // none starts after `shutting_down`.
        for (key, slot) in stop {
            if let Some(driver) = lock_slot(&slot).channel.as_mut() {
                match driver.disable() {
                    Ok(()) => info!(chip = %key.0.display(), channel = key.1, "PWM output stopped"),
                    Err(error) => warn!(error = %error, "stopping a PWM output failed"),
                }
            }
        }
        let mut inner = self.lock();
        for (key, chip) in inner.chips.iter_mut() {
            if let Some(reset_line) = chip.reset_line.as_mut() {
                match reset_line.set(false) {
                    Ok(()) => {
                        info!(bus = %key.0.display(), address = format!("{:#04x}", key.1), "MCP23017 held in reset")
                    }
                    Err(error) => warn!(error = %error, "putting the MCP23017 into reset failed"),
                }
            }
        }
    }

    /// Checks that the answering chips still hold their setup and sets up
    /// again those that lost it, then tries the chips that did not answer
    /// and puts the current values on them; meant to run every few seconds.
    pub fn retry_unavailable(&self) {
        let mut inner = self.lock();
        if inner.shutting_down {
            return;
        }
        let answering: Vec<ChipKey> = inner
            .chips
            .iter()
            .filter(|(_, chip)| chip.available)
            .map(|(key, _)| key.clone())
            .collect();
        for key in answering {
            Self::check_setup(&mut inner, &key);
        }
        let keys: Vec<ChipKey> = inner
            .chips
            .iter()
            .filter(|(_, chip)| !chip.available)
            .map(|(key, _)| key.clone())
            .collect();
        for key in keys {
            Self::bring_up(&mut inner, &key);
        }
        for state in Self::refresh_availability(&mut inner) {
            let _ = self.changes.send(state);
        }
        drop(inner);
        self.bring_up_pwm();
    }

    /// Reads back the directions of an answering chip: lost → set up again
    /// (latch first, then the direction), no answer → unavailable until the
    /// retry finds it.
    fn check_setup(inner: &mut Inner, key: &ChipKey) {
        let Inner {
            chips,
            opener,
            reset_opener,
            ..
        } = inner;
        let chip = chips.get_mut(key).expect("known chip");
        let address = format!("{:#04x}", key.1);
        match chip.holds_setup(opener) {
            Ok(true) => {}
            Ok(false) => {
                warn!(bus = %key.0.display(), address, "MCP23017 lost its setup, setting it up again");
                if let Err(error) = chip.initialise(opener, reset_opener) {
                    warn!(bus = %key.0.display(), address, error = %error, "MCP23017 does not answer");
                    chip.available = false;
                    chip.missing_reported = true;
                    chip.bus = None;
                }
            }
            Err(error) => {
                warn!(bus = %key.0.display(), address, error = %error, "MCP23017 does not answer");
                chip.available = false;
                chip.missing_reported = true;
                chip.bus = None;
            }
        }
    }
}

/// ControlService: the [`ControlHub`] over gRPC.
pub struct ControlServiceImpl {
    hub: std::sync::Arc<ControlHub>,
}

impl ControlServiceImpl {
    pub fn new(hub: std::sync::Arc<ControlHub>) -> Self {
        Self { hub }
    }
}

fn state_to_proto(state: &ControlState) -> proto::ControlState {
    proto::ControlState {
        id: state.id.clone(),
        value: Some(match state.value {
            Value::On(on) => proto::control_state::Value::On(on),
            Value::Level(level) => proto::control_state::Value::Level(level),
        }),
        available: state.available,
    }
}

type StateStream = std::pin::Pin<
    Box<dyn tokio_stream::Stream<Item = Result<proto::ControlState, tonic::Status>> + Send>,
>;

#[tonic::async_trait]
impl proto::control_service_server::ControlService for ControlServiceImpl {
    async fn get_controls(
        &self,
        _request: tonic::Request<proto::Empty>,
    ) -> Result<tonic::Response<proto::ControlList>, tonic::Status> {
        let controls = self
            .hub
            .controls()
            .into_iter()
            .filter(|control| !control.hidden)
            .map(|control| {
                let (kind, min, max) = match control.kind {
                    Kind::Switch => (proto::ControlType::Switch, 0, 0),
                    Kind::Slider => (proto::ControlType::Slider, LEVEL_MIN, LEVEL_MAX),
                };
                proto::Control {
                    id: control.id,
                    name: control.name,
                    r#type: kind as i32,
                    min,
                    max,
                }
            })
            .collect();
        Ok(tonic::Response::new(proto::ControlList { controls }))
    }

    type StreamControlStatesStream = StateStream;

    async fn stream_control_states(
        &self,
        _request: tonic::Request<proto::Empty>,
    ) -> Result<tonic::Response<Self::StreamControlStatesStream>, tonic::Status> {
        use tokio_stream::StreamExt;
        // The backlight belongs to the options, not to this page.
        let hidden: std::collections::HashSet<String> = self
            .hub
            .controls()
            .into_iter()
            .filter(|control| control.hidden)
            .map(|control| control.id)
            .collect();
        let shown = move |state: &ControlState| !hidden.contains(&state.id);
        let shown_now = shown.clone();
        // Subscribe before taking the snapshot, so no change falls between.
        let changes = tokio_stream::wrappers::BroadcastStream::new(self.hub.subscribe())
            .filter_map(move |change| {
                change
                    .ok()
                    .filter(|state| shown(state))
                    .map(|state| Ok(state_to_proto(&state)))
            });
        let current: Vec<_> = self
            .hub
            .states()
            .iter()
            .filter(|state| shown_now(state))
            .map(|state| Ok(state_to_proto(state)))
            .collect();
        info!("control state stream opened");
        Ok(tonic::Response::new(Box::pin(
            tokio_stream::iter(current).chain(changes),
        )))
    }

    async fn set_control_state(
        &self,
        request: tonic::Request<proto::SetControlStateRequest>,
    ) -> Result<tonic::Response<proto::ControlState>, tonic::Status> {
        let proto::SetControlStateRequest { id, value } = request.into_inner();
        let value = match value {
            Some(proto::set_control_state_request::Value::On(on)) => Value::On(on),
            Some(proto::set_control_state_request::Value::Level(level)) => Value::Level(level),
            None => return Err(tonic::Status::invalid_argument("no value given")),
        };
        let hub = std::sync::Arc::clone(&self.hub);
        // I2C writes block; keep them off the async workers.
        let result = tokio::task::spawn_blocking(move || hub.set(&id, value))
            .await
            .map_err(|error| tonic::Status::internal(error.to_string()))?;
        match result {
            Ok(state) => Ok(tonic::Response::new(state_to_proto(&state))),
            Err(SetError::NotFound) => Err(tonic::Status::not_found("no such control")),
            Err(SetError::InvalidValue(reason)) => Err(tonic::Status::invalid_argument(reason)),
            Err(SetError::Unavailable(reason)) => Err(tonic::Status::unavailable(reason)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex as StdMutex};

    /// What the fake bus saw, and whether it answers. `directions` is the
    /// chip's IODIRA/IODIRB as the writes left them; `None` is the power-on
    /// state, all inputs.
    #[derive(Default)]
    struct BusLog {
        writes: Vec<(u16, Vec<u8>)>,
        broken: bool,
        directions: Option<[u8; 2]>,
        reads: usize,
    }

    impl BusLog {
        /// The chip lost its supply for a moment: back at all inputs.
        fn forget_setup(&mut self) {
            self.directions = None;
        }
    }

    struct FakeBus(Arc<StdMutex<BusLog>>);

    impl I2cBus for FakeBus {
        fn write(&mut self, address: u16, bytes: &[u8]) -> io::Result<()> {
            let mut log = self.0.lock().unwrap();
            if log.broken {
                return Err(io::Error::from_raw_os_error(libc::EREMOTEIO));
            }
            if let [MCP23017_IODIRA, a, b] = bytes {
                log.directions = Some([*a, *b]);
            }
            log.writes.push((address, bytes.to_vec()));
            Ok(())
        }

        fn read(&mut self, _address: u16, register: u8, buffer: &mut [u8]) -> io::Result<()> {
            let mut log = self.0.lock().unwrap();
            if log.broken {
                return Err(io::Error::from_raw_os_error(libc::EREMOTEIO));
            }
            assert_eq!(register, MCP23017_IODIRA, "only the directions are read");
            log.reads += 1;
            buffer.copy_from_slice(&log.directions.unwrap_or([0xFF, 0xFF]));
            Ok(())
        }
    }

    fn fake_opener(log: &Arc<StdMutex<BusLog>>) -> BusOpener {
        let log = Arc::clone(log);
        Box::new(move |_| Ok(Box::new(FakeBus(Arc::clone(&log))) as Box<dyn I2cBus>))
    }

    fn no_reset() -> ResetOpener {
        Box::new(|_, _| panic!("no reset GPIO is configured"))
    }

    /// Records what happens on the reset line, in order with the bus.
    struct FakeReset(Arc<StdMutex<BusLog>>);

    impl ResetLine for FakeReset {
        fn set(&mut self, high: bool) -> io::Result<()> {
            let mut log = self.0.lock().unwrap();
            log.writes.push((0, vec![if high { 0xF1 } else { 0xF0 }]));
            Ok(())
        }
    }

    fn fake_reset(log: &Arc<StdMutex<BusLog>>) -> ResetOpener {
        let log = Arc::clone(log);
        Box::new(move |_, line| {
            assert_eq!(line, 17);
            // Requesting the line drives it high at once.
            log.lock().unwrap().writes.push((0, vec![0xF1]));
            Ok(Box::new(FakeReset(Arc::clone(&log))) as Box<dyn ResetLine>)
        })
    }

    fn entry(id: &str, kind: &str, chip: &str, pin: Option<u8>) -> ControlConfig {
        ControlConfig {
            id: id.to_owned(),
            name: format!("Name {id}"),
            kind: kind.to_owned(),
            chip: chip.to_owned(),
            pin,
            ..ControlConfig::default()
        }
    }

    fn last_latch(log: &Arc<StdMutex<BusLog>>) -> Vec<u8> {
        log.lock()
            .unwrap()
            .writes
            .iter()
            .rev()
            .find(|(_, bytes)| bytes[0] == MCP23017_OLATA)
            .map(|(_, bytes)| bytes.clone())
            .expect("a latch write")
    }

    // ---- PWM ----------------------------------------------------------

    /// What the fake PWM channels saw: per channel the applied (period,
    /// duty) pairs and "off" for a disable; `broken` makes opening fail.
    #[derive(Default)]
    struct PwmLog {
        events: Vec<(u32, Option<(u64, u64)>)>,
        broken: bool,
        opened: usize,
        /// How long opening waits, like an export whose files udev has
        /// not handed over yet.
        open_delay: std::time::Duration,
        /// Opening has started (set before the wait).
        opening: bool,
    }

    struct FakePwm {
        channel: u32,
        log: Arc<StdMutex<PwmLog>>,
    }

    impl PwmChannel for FakePwm {
        fn apply(&mut self, period_ns: u64, duty_ns: u64) -> io::Result<()> {
            let mut log = self.log.lock().unwrap();
            if log.broken {
                return Err(io::Error::from_raw_os_error(libc::ENODEV));
            }
            log.events.push((self.channel, Some((period_ns, duty_ns))));
            Ok(())
        }

        fn disable(&mut self) -> io::Result<()> {
            self.log.lock().unwrap().events.push((self.channel, None));
            Ok(())
        }
    }

    fn fake_pwm(log: &Arc<StdMutex<PwmLog>>) -> PwmOpener {
        let log = Arc::clone(log);
        Box::new(move |chip, channel| {
            assert_eq!(chip, Path::new(DEFAULT_PWM_CHIP));
            let delay = {
                let mut guard = log.lock().unwrap();
                guard.opening = true;
                guard.open_delay
            };
            std::thread::sleep(delay);
            let mut guard = log.lock().unwrap();
            if guard.broken {
                return Err(io::Error::new(io::ErrorKind::NotFound, "no pwmchip0"));
            }
            guard.opened += 1;
            Ok(Box::new(FakePwm {
                channel,
                log: Arc::clone(&log),
            }) as Box<dyn PwmChannel>)
        })
    }

    fn fan(min_level: u32, kick_ms: u64) -> ControlConfig {
        ControlConfig {
            channel: Some(0),
            min_level: Some(min_level),
            kick_ms: Some(kick_ms),
            ..entry("case_fan", "slider", "pwm", None)
        }
    }

    fn pwm_hub(entries: &[ControlConfig], log: &Arc<StdMutex<PwmLog>>) -> ControlHub {
        let bus = Arc::new(StdMutex::new(BusLog::default()));
        ControlHub::with_pwm(entries, fake_opener(&bus), no_reset(), fake_pwm(log), None)
    }

    fn pwm_events(log: &Arc<StdMutex<PwmLog>>) -> Vec<(u32, Option<(u64, u64)>)> {
        std::mem::take(&mut log.lock().unwrap().events)
    }

    /// 100 Hz, the default for a control.
    const FAN_PERIOD: u64 = 10_000_000;

    #[test]
    fn pwm_levels_spread_over_min_level_and_zero_is_off_or_min() {
        let period = 1_000_000;
        assert_eq!(pwm_duty_ns(Value::Level(0), period, 30, true), 0);
        assert_eq!(pwm_duty_ns(Value::Level(100), period, 30, true), period);
        assert_eq!(pwm_duty_ns(Value::Level(50), period, 30, true), 650_000);
        assert_eq!(pwm_duty_ns(Value::Level(1), period, 30, true), 300_000);
        // Without off at zero (backlight) 0 is the floor, not dark.
        assert_eq!(pwm_duty_ns(Value::Level(0), period, 10, false), 100_000);
        assert_eq!(pwm_duty_ns(Value::On(true), period, 30, true), period);
        assert_eq!(pwm_duty_ns(Value::On(false), period, 30, true), 0);
        assert_eq!(pwm_duty_ns(Value::Level(40), period, 0, true), 400_000);
    }

    #[test]
    fn broken_pwm_entries_are_refused_with_a_reason() {
        let cases = [
            (entry("a", "slider", "pwm", None), "needs a channel"),
            (
                ControlConfig {
                    frequency: Some(0),
                    ..fan(0, 0)
                },
                "frequency",
            ),
            (
                ControlConfig {
                    frequency: Some(2_000_000),
                    ..fan(0, 0)
                },
                "frequency",
            ),
            (fan(101, 0), "min_level"),
            (fan(0, 6000), "kick_ms"),
            (
                ControlConfig {
                    channel: Some(1),
                    ..entry(BACKLIGHT_ID, "slider", "pwm", None)
                },
                "kept for [display.backlight]",
            ),
            (
                ControlConfig {
                    backlight: true,
                    ..entry(BACKLIGHT_ID, "slider", "demo", None)
                },
                "PWM slider",
            ),
        ];
        for (entry, reason) in cases {
            let error = Control::from_config(&entry).expect_err(reason);
            assert!(error.contains(reason), "{error} lacks {reason}");
        }
        let control = Control::from_config(&fan(30, 500)).unwrap();
        assert_eq!(
            control.binding,
            Binding::Pwm {
                chip: PathBuf::from(DEFAULT_PWM_CHIP),
                channel: 0,
                period_ns: FAN_PERIOD,
                min_level: 30,
                kick: std::time::Duration::from_millis(500),
                off_at_zero: true,
                off_on_exit: true,
            }
        );
        assert!(!control.hidden);
    }

    #[test]
    fn a_pwm_slider_sets_the_duty_cycle_and_a_fan_gets_its_kick_from_off() {
        let log = Arc::new(StdMutex::new(PwmLog::default()));
        let hub = pwm_hub(&[fan(30, 1)], &log);
        // Starts off: no saved level.
        assert_eq!(pwm_events(&log), [(0, Some((FAN_PERIOD, 0)))]);
        assert!(hub.states()[0].available);

        hub.set("case_fan", Value::Level(50)).unwrap();
        assert_eq!(
            pwm_events(&log),
            [
                (0, Some((FAN_PERIOD, FAN_PERIOD))),
                (0, Some((FAN_PERIOD, 6_500_000))),
            ],
            "full duty first, then the level"
        );
        hub.set("case_fan", Value::Level(100)).unwrap();
        assert_eq!(
            pwm_events(&log),
            [(0, Some((FAN_PERIOD, FAN_PERIOD)))],
            "no kick while running"
        );
        hub.set("case_fan", Value::Level(0)).unwrap();
        assert_eq!(pwm_events(&log), [(0, Some((FAN_PERIOD, 0)))]);
    }

    /// Waits until `ready` says so, at most 5 s.
    fn wait_for(ready: impl Fn() -> bool) {
        let started = std::time::Instant::now();
        while !ready() {
            assert!(started.elapsed() < std::time::Duration::from_secs(5));
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// Calls `f` and says whether it came back quickly (#370).
    fn quick<T>(f: impl FnOnce() -> T) -> T {
        let started = std::time::Instant::now();
        let result = f();
        let took = started.elapsed();
        assert!(
            took < std::time::Duration::from_millis(500),
            "took {took:?}"
        );
        result
    }

    #[test]
    fn a_fan_kick_holds_up_neither_readers_nor_other_controls() {
        let log = Arc::new(StdMutex::new(PwmLog::default()));
        let lamp = entry("lamp", "switch", "demo", None);
        let hub = Arc::new(pwm_hub(&[fan(30, 1500), lamp], &log));
        pwm_events(&log);
        let setter = {
            let hub = Arc::clone(&hub);
            std::thread::spawn(move || hub.set("case_fan", Value::Level(50)))
        };
        // The kick (full duty) is on, the level follows after 1.5 s.
        wait_for(|| !log.lock().unwrap().events.is_empty());

        assert_eq!(quick(|| hub.states()).len(), 2);
        assert_eq!(quick(|| hub.controls()).len(), 2);
        assert!(quick(|| hub.state("case_fan")).is_some());
        quick(|| hub.set("lamp", Value::On(true))).unwrap();

        assert_eq!(setter.join().unwrap().unwrap().value, Value::Level(50));
        assert_eq!(hub.state("case_fan").unwrap().value, Value::Level(50));
        assert_eq!(
            pwm_events(&log),
            [
                (0, Some((FAN_PERIOD, FAN_PERIOD))),
                (0, Some((FAN_PERIOD, 6_500_000))),
            ]
        );
    }

    #[test]
    fn a_slow_pwm_export_does_not_hold_up_readers() {
        let log = Arc::new(StdMutex::new(PwmLog {
            broken: true,
            ..PwmLog::default()
        }));
        let hub = Arc::new(pwm_hub(&[fan(0, 0)], &log));
        {
            let mut guard = log.lock().unwrap();
            guard.broken = false;
            guard.opening = false;
            guard.open_delay = std::time::Duration::from_millis(1500);
        }
        let retry = {
            let hub = Arc::clone(&hub);
            std::thread::spawn(move || hub.retry_unavailable())
        };
        wait_for(|| log.lock().unwrap().opening);

        assert!(!quick(|| hub.states())[0].available);
        retry.join().unwrap();
        assert!(hub.states()[0].available);
    }

    #[test]
    fn shutting_down_during_a_kick_stops_the_fan_after_it() {
        let log = Arc::new(StdMutex::new(PwmLog::default()));
        let hub = Arc::new(pwm_hub(&[fan(30, 300)], &log));
        pwm_events(&log);
        let setter = {
            let hub = Arc::clone(&hub);
            std::thread::spawn(move || hub.set("case_fan", Value::Level(50)))
        };
        wait_for(|| !log.lock().unwrap().events.is_empty());
        hub.shut_down();
        setter.join().unwrap().unwrap();
        assert_eq!(
            pwm_events(&log),
            [
                (0, Some((FAN_PERIOD, FAN_PERIOD))),
                (0, Some((FAN_PERIOD, 6_500_000))),
                (0, None),
            ],
            "the stop comes last"
        );
        assert!(hub.set("case_fan", Value::Level(80)).is_err());
    }

    #[test]
    fn an_overheat_during_a_kick_boosts_after_it_and_keeps_the_new_own_value() {
        let log = Arc::new(StdMutex::new(PwmLog::default()));
        let hub = Arc::new(pwm_hub(
            &[ControlConfig {
                boost_on_overheat: Some(true),
                ..fan(30, 300)
            }],
            &log,
        ));
        pwm_events(&log);
        let setter = {
            let hub = Arc::clone(&hub);
            std::thread::spawn(move || hub.set("case_fan", Value::Level(50)))
        };
        wait_for(|| !log.lock().unwrap().events.is_empty());
        hub.set_overheated(true);
        setter.join().unwrap().unwrap();
        assert_eq!(hub.state("case_fan").unwrap().value, Value::Level(100));
        hub.set_overheated(false);
        assert_eq!(
            hub.state("case_fan").unwrap().value,
            Value::Level(50),
            "back to what was set during the kick"
        );
        assert_eq!(
            pwm_events(&log),
            [
                (0, Some((FAN_PERIOD, FAN_PERIOD))),
                (0, Some((FAN_PERIOD, 6_500_000))),
                (0, Some((FAN_PERIOD, FAN_PERIOD))),
                (0, Some((FAN_PERIOD, 6_500_000))),
            ]
        );
    }

    #[test]
    fn a_pwm_switch_is_full_or_nothing() {
        let log = Arc::new(StdMutex::new(PwmLog::default()));
        let hub = pwm_hub(
            &[ControlConfig {
                channel: Some(0),
                ..entry("fan", "switch", "pwm", None)
            }],
            &log,
        );
        pwm_events(&log);
        hub.set("fan", Value::On(true)).unwrap();
        hub.set("fan", Value::On(false)).unwrap();
        assert_eq!(
            pwm_events(&log),
            [
                (0, Some((FAN_PERIOD, FAN_PERIOD))),
                (0, Some((FAN_PERIOD, 0)))
            ]
        );
    }

    #[test]
    fn a_missing_pwm_chip_greys_out_and_comes_back_with_the_current_level() {
        let log = Arc::new(StdMutex::new(PwmLog {
            broken: true,
            ..PwmLog::default()
        }));
        let hub = pwm_hub(&[fan(0, 0)], &log);
        assert!(!hub.states()[0].available);
        let error = hub.set("case_fan", Value::Level(40)).unwrap_err();
        assert!(matches!(error, SetError::Unavailable(_)), "{error:?}");
        assert_eq!(
            hub.states()[0].value,
            Value::Level(0),
            "not taken on failure"
        );

        let mut changes = hub.subscribe();
        log.lock().unwrap().broken = false;
        hub.retry_unavailable();
        assert!(hub.states()[0].available);
        assert_eq!(changes.try_recv().unwrap().id, "case_fan");
        assert_eq!(pwm_events(&log), [(0, Some((FAN_PERIOD, 0)))]);
        // Once driven, the retry leaves it alone.
        hub.retry_unavailable();
        assert_eq!(log.lock().unwrap().opened, 1);
    }

    #[test]
    fn the_backlight_is_hidden_starts_bright_and_never_goes_dark() {
        let log = Arc::new(StdMutex::new(PwmLog::default()));
        let display = crate::config::DisplayConfig {
            backlight: Some(crate::config::BacklightConfig {
                channel: 1,
                ..Default::default()
            }),
        };
        let entries = [fan(0, 0), display.backlight_control().unwrap()];
        let hub = pwm_hub(&entries, &log);
        let backlight_period = 1_000_000; // 1 kHz
        assert_eq!(
            pwm_events(&log),
            [
                (0, Some((FAN_PERIOD, 0))),
                (1, Some((backlight_period, backlight_period)))
            ]
        );
        assert_eq!(hub.state(BACKLIGHT_ID).unwrap().value, Value::Level(100));
        hub.set(BACKLIGHT_ID, Value::Level(0)).unwrap();
        assert_eq!(
            pwm_events(&log),
            [(1, Some((backlight_period, 100_000)))],
            "0 is the 10 % floor"
        );

        // Exit: the fan stops, the backlight stays as it is.
        hub.shut_down();
        assert_eq!(pwm_events(&log), [(0, None)]);
    }

    #[tokio::test]
    async fn the_technik_page_does_not_see_the_backlight() {
        use proto::control_service_server::ControlService;
        use tokio_stream::StreamExt;
        let log = Arc::new(StdMutex::new(PwmLog::default()));
        let display = crate::config::DisplayConfig {
            backlight: Some(crate::config::BacklightConfig {
                channel: 1,
                ..Default::default()
            }),
        };
        let hub = Arc::new(pwm_hub(
            &[fan(0, 0), display.backlight_control().unwrap()],
            &log,
        ));
        let service = ControlServiceImpl::new(Arc::clone(&hub));
        let list = service
            .get_controls(tonic::Request::new(proto::Empty {}))
            .await
            .unwrap()
            .into_inner();
        let ids: Vec<_> = list.controls.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["case_fan"]);

        let mut stream = service
            .stream_control_states(tonic::Request::new(proto::Empty {}))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(stream.next().await.unwrap().unwrap().id, "case_fan");
        let hub_for_set = Arc::clone(&hub);
        tokio::task::spawn_blocking(move || {
            hub_for_set.set(BACKLIGHT_ID, Value::Level(50)).unwrap();
            hub_for_set.set("case_fan", Value::Level(20)).unwrap();
        })
        .await
        .unwrap();
        assert_eq!(
            stream.next().await.unwrap().unwrap().id,
            "case_fan",
            "the backlight change is not streamed"
        );
    }

    #[test]
    fn boosted_controls_run_full_while_overheated_and_return_to_their_own_value() {
        let path =
            std::env::temp_dir().join(format!("carnine-boost-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let log = Arc::new(StdMutex::new(PwmLog::default()));
        let bus = Arc::new(StdMutex::new(BusLog::default()));
        let entries = [
            ControlConfig {
                boost_on_overheat: Some(true),
                ..fan(0, 0)
            },
            ControlConfig {
                boost_on_overheat: Some(true),
                ..entry("pump", "switch", "demo", None)
            },
            entry("dimmer", "slider", "demo", None),
        ];
        let open = |log: &Arc<StdMutex<PwmLog>>| {
            ControlHub::with_pwm(
                &entries,
                fake_opener(&bus),
                no_reset(),
                fake_pwm(log),
                Some(path.clone()),
            )
        };
        let hub = open(&log);
        hub.set("case_fan", Value::Level(50)).unwrap();
        hub.set("dimmer", Value::Level(20)).unwrap();
        pwm_events(&log);
        let mut changes = hub.subscribe();

        hub.set_overheated(true);
        hub.set_overheated(true); // no second transition
        assert_eq!(pwm_events(&log), [(0, Some((FAN_PERIOD, FAN_PERIOD)))]);
        let values: Vec<Value> = hub.states().into_iter().map(|s| s.value).collect();
        assert_eq!(
            values,
            [Value::Level(100), Value::On(true), Value::Level(20)]
        );
        let announced: Vec<String> = std::iter::from_fn(|| changes.try_recv().ok())
            .map(|state| state.id)
            .collect();
        assert_eq!(announced, ["case_fan", "pump"]);

        // Set during the warning: own value for afterwards, the fan stays full.
        let state = hub.set("case_fan", Value::Level(30)).unwrap();
        assert_eq!(state.value, Value::Level(100));
        assert!(pwm_events(&log).is_empty());

        // A restart during the warning starts from the own value.
        drop(hub);
        let restarted_log = Arc::new(StdMutex::new(PwmLog::default()));
        let restarted = open(&restarted_log);
        assert_eq!(restarted.states()[0].value, Value::Level(30));
        restarted.set_overheated(true);
        assert_eq!(restarted.states()[0].value, Value::Level(100));

        restarted.set_overheated(false);
        assert_eq!(
            pwm_events(&restarted_log).last(),
            Some(&(0, Some((FAN_PERIOD, 3_000_000))))
        );
        let values: Vec<Value> = restarted.states().into_iter().map(|s| s.value).collect();
        assert_eq!(
            values,
            [Value::Level(30), Value::On(false), Value::Level(20)]
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn the_sysfs_channel_is_exported_set_in_order_and_disabled() {
        let chip = std::env::temp_dir().join(format!("carnine-pwmchip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&chip);
        std::fs::create_dir_all(&chip).unwrap();
        // A fake sysfs: writing "export" does not create pwm0 by itself, so
        // the directory is made after the export the way the kernel would.
        std::fs::write(chip.join("export"), "").unwrap();
        let channel_dir = chip.join("pwm0");
        std::fs::create_dir_all(&channel_dir).unwrap();
        for name in ["period", "duty_cycle", "enable"] {
            std::fs::write(channel_dir.join(name), "").unwrap();
        }
        let mut channel = linux_pwm_opener()(&chip, 0).expect("opens");
        let read = |name: &str| std::fs::read_to_string(channel_dir.join(name)).unwrap();
        channel.apply(10_000_000, 2_500_000).unwrap();
        assert_eq!(read("period"), "10000000");
        assert_eq!(read("duty_cycle"), "2500000");
        assert_eq!(read("enable"), "1");
        // A shorter period: duty to 0 first (checked by the kernel), here
        // only the end state is visible.
        channel.apply(1_000_000, 5_000_000).unwrap();
        assert_eq!(read("period"), "1000000");
        assert_eq!(read("duty_cycle"), "1000000", "never above the period");
        channel.disable().unwrap();
        assert_eq!(read("enable"), "0");

        // A channel that is not there and does not appear: the export fails
        // without a writable export file.
        let error = linux_pwm_opener()(&chip.join("missing"), 3)
            .err()
            .expect("no chip");
        assert!(
            error.to_string().contains("exporting PWM channel 3"),
            "{error}"
        );
        std::fs::remove_dir_all(&chip).unwrap();
    }

    #[test]
    fn broken_entries_are_skipped_not_fatal() {
        let entries = vec![
            entry("light", "switch", "mcp23017", Some(0)),
            entry("", "switch", "demo", None),
            entry("fan", "slider", "mcp23017", Some(1)),
            entry("pump", "valve", "demo", None),
            entry("horn", "switch", "mcp23017", Some(16)),
            entry("light", "switch", "demo", None),
            entry("dimmer", "slider", "demo", None),
        ];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);

        let ids: Vec<String> = hub.controls().into_iter().map(|c| c.id).collect();
        assert_eq!(ids, ["light", "dimmer"]);
    }

    #[test]
    fn the_mcp23017_starts_with_its_pins_as_outputs_and_off() {
        let entries = vec![
            entry("a0", "switch", "mcp23017", Some(0)),
            entry("b1", "switch", "mcp23017", Some(9)),
        ];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);

        let writes = log.lock().unwrap().writes.clone();
        // Latch (all off) before direction; only pins 0 and 9 are outputs.
        assert_eq!(
            writes,
            [
                (0x20, vec![MCP23017_OLATA, 0x00, 0x00]),
                (0x20, vec![MCP23017_IODIRA, 0xFE, 0xFD]),
            ]
        );
        assert!(hub
            .states()
            .iter()
            .all(|state| state.available && state.value == Value::On(false)));
    }

    #[test]
    fn switching_writes_the_latch_and_tells_subscribers() {
        let entries = vec![
            entry("a0", "switch", "mcp23017", Some(0)),
            entry("b1", "switch", "mcp23017", Some(9)),
        ];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);
        let mut changes = hub.subscribe();

        hub.set("b1", Value::On(true)).unwrap();
        assert_eq!(last_latch(&log), [MCP23017_OLATA, 0x00, 0x02]);
        hub.set("a0", Value::On(true)).unwrap();
        assert_eq!(last_latch(&log), [MCP23017_OLATA, 0x01, 0x02]);
        hub.set("b1", Value::On(false)).unwrap();
        assert_eq!(last_latch(&log), [MCP23017_OLATA, 0x01, 0x00]);

        let first = changes.try_recv().unwrap();
        assert_eq!(first.id, "b1");
        assert_eq!(first.value, Value::On(true));
    }

    #[test]
    fn wrong_values_and_ids_are_refused() {
        let entries = vec![
            entry("light", "switch", "demo", None),
            entry("dimmer", "slider", "demo", None),
        ];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);

        assert_eq!(hub.set("nope", Value::On(true)), Err(SetError::NotFound));
        assert!(matches!(
            hub.set("light", Value::Level(5)),
            Err(SetError::InvalidValue(_))
        ));
        assert!(matches!(
            hub.set("dimmer", Value::On(true)),
            Err(SetError::InvalidValue(_))
        ));
        assert!(matches!(
            hub.set("dimmer", Value::Level(101)),
            Err(SetError::InvalidValue(_))
        ));
        assert_eq!(
            hub.set("dimmer", Value::Level(0)).unwrap().value,
            Value::Level(0)
        );
        assert_eq!(
            hub.set("dimmer", Value::Level(100)).unwrap().value,
            Value::Level(100)
        );
    }

    #[test]
    fn the_demo_chip_keeps_what_is_set() {
        let entries = vec![entry("dimmer", "slider", "demo", None)];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);

        hub.set("dimmer", Value::Level(42)).unwrap();

        assert_eq!(hub.states()[0].value, Value::Level(42));
        assert!(hub.states()[0].available);
        assert!(log.lock().unwrap().writes.is_empty());
    }

    #[test]
    fn a_missing_chip_greys_out_its_controls_and_comes_back() {
        let entries = vec![
            entry("a0", "switch", "mcp23017", Some(0)),
            entry("dimmer", "slider", "demo", None),
        ];
        let log = Arc::new(StdMutex::new(BusLog {
            broken: true,
            ..BusLog::default()
        }));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);
        let mut changes = hub.subscribe();

        assert!(!hub.states()[0].available);
        assert!(hub.states()[1].available);
        assert!(matches!(
            hub.set("a0", Value::On(true)),
            Err(SetError::Unavailable(_))
        ));
        assert_eq!(hub.states()[0].value, Value::On(false));

        log.lock().unwrap().broken = false;
        hub.retry_unavailable();

        assert!(hub.states()[0].available);
        let back = changes.try_recv().unwrap();
        assert_eq!((back.id.as_str(), back.available), ("a0", true));
        // The chip was set up again before it counted as back.
        let writes = log.lock().unwrap().writes.clone();
        assert_eq!(writes.last().unwrap().1[0], MCP23017_IODIRA);
    }

    #[test]
    fn a_chip_lost_while_switching_is_reported_and_reset_on_return() {
        let entries = vec![entry("a0", "switch", "mcp23017", Some(0))];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);
        let mut changes = hub.subscribe();

        log.lock().unwrap().broken = true;
        assert!(matches!(
            hub.set("a0", Value::On(true)),
            Err(SetError::Unavailable(_))
        ));
        let lost = changes.try_recv().unwrap();
        assert!(!lost.available);

        log.lock().unwrap().broken = false;
        hub.set("a0", Value::On(true)).unwrap();
        let writes = log.lock().unwrap().writes.clone();
        let tail: Vec<u8> = writes.iter().rev().take(2).map(|(_, b)| b[0]).collect();
        // Back with latch and direction, not the latch alone.
        assert_eq!(tail, [MCP23017_IODIRA, MCP23017_OLATA]);
        assert!(hub.states()[0].available);
    }

    #[test]
    fn a_chip_that_forgot_its_setup_is_set_up_again_with_the_current_values() {
        // jeep-pi 04.10.2026: found again, then a moment without supply while
        // plugging; it answered with IODIRA 0xff and switching did nothing.
        let entries = vec![
            entry("a0", "switch", "mcp23017", Some(0)),
            entry("b1", "switch", "mcp23017", Some(9)),
        ];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);
        hub.set("a0", Value::On(true)).unwrap();
        assert_eq!(log.lock().unwrap().directions, Some([0xFE, 0xFD]));

        log.lock().unwrap().forget_setup();
        let before = log.lock().unwrap().writes.len();
        hub.retry_unavailable();

        let log = log.lock().unwrap();
        assert_eq!(log.directions, Some([0xFE, 0xFD]));
        let again: Vec<&Vec<u8>> = log.writes[before..].iter().map(|(_, b)| b).collect();
        // The switched-on output comes back on, and only then turns into an
        // output, as at start-up.
        assert_eq!(
            again,
            [
                &vec![MCP23017_OLATA, 0x01, 0x00],
                &vec![MCP23017_IODIRA, 0xFE, 0xFD]
            ]
        );
        assert!(hub.states().iter().all(|state| state.available));
        assert_eq!(hub.states()[0].value, Value::On(true));
    }

    #[test]
    fn a_chip_that_holds_its_setup_is_only_read() {
        let entries = vec![entry("a0", "switch", "mcp23017", Some(0))];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);
        let before = log.lock().unwrap().writes.len();

        hub.retry_unavailable();
        hub.retry_unavailable();

        let log = log.lock().unwrap();
        assert_eq!(log.writes.len(), before);
        assert_eq!(log.reads, 2);
    }

    #[test]
    fn a_chip_that_stops_answering_between_switches_greys_out_and_comes_back() {
        let entries = vec![entry("a0", "switch", "mcp23017", Some(0))];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), None);
        let mut changes = hub.subscribe();

        log.lock().unwrap().broken = true;
        hub.retry_unavailable();
        assert!(!hub.states()[0].available);
        assert!(!changes.try_recv().unwrap().available);

        log.lock().unwrap().broken = false;
        log.lock().unwrap().forget_setup();
        hub.retry_unavailable();
        assert!(hub.states()[0].available);
        assert!(changes.try_recv().unwrap().available);
        assert_eq!(log.lock().unwrap().directions, Some([0xFE, 0xFF]));
    }

    #[test]
    fn sliders_restore_their_level_switches_start_off() {
        let path =
            std::env::temp_dir().join(format!("carnine-controls-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let entries = vec![
            entry("light", "switch", "demo", None),
            entry("dimmer", "slider", "demo", None),
            ControlConfig {
                restore: Some(true),
                ..entry("pump", "switch", "demo", None)
            },
        ];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        {
            let hub = ControlHub::new(&entries, fake_opener(&log), no_reset(), Some(path.clone()));
            hub.set("light", Value::On(true)).unwrap();
            hub.set("dimmer", Value::Level(70)).unwrap();
            hub.set("pump", Value::On(true)).unwrap();
        }

        let restarted =
            ControlHub::new(&entries, fake_opener(&log), no_reset(), Some(path.clone()));
        let values: Vec<Value> = restarted.states().into_iter().map(|s| s.value).collect();
        assert_eq!(
            values,
            [Value::On(false), Value::Level(70), Value::On(true)]
        );
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn the_service_lists_streams_and_sets() {
        use proto::control_service_server::ControlService;
        use tokio_stream::StreamExt;

        let entries = vec![
            entry("light", "switch", "demo", None),
            entry("dimmer", "slider", "demo", None),
        ];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = std::sync::Arc::new(ControlHub::new(
            &entries,
            fake_opener(&log),
            no_reset(),
            None,
        ));
        let service = ControlServiceImpl::new(std::sync::Arc::clone(&hub));

        let list = service
            .get_controls(tonic::Request::new(proto::Empty {}))
            .await
            .unwrap()
            .into_inner()
            .controls;
        assert_eq!(list.len(), 2);
        assert_eq!(
            (list[0].id.as_str(), list[0].name.as_str(), list[0].r#type()),
            ("light", "Name light", proto::ControlType::Switch)
        );
        assert_eq!(
            (list[1].r#type(), list[1].min, list[1].max),
            (proto::ControlType::Slider, 0, 100)
        );

        let mut stream = service
            .stream_control_states(tonic::Request::new(proto::Empty {}))
            .await
            .unwrap()
            .into_inner();
        let first = stream.next().await.unwrap().unwrap();
        let second = stream.next().await.unwrap().unwrap();
        assert_eq!(first.value, Some(proto::control_state::Value::On(false)));
        assert_eq!(second.value, Some(proto::control_state::Value::Level(0)));

        let set = |id: &str, value| {
            service.set_control_state(tonic::Request::new(proto::SetControlStateRequest {
                id: id.to_owned(),
                value,
            }))
        };
        let applied = set(
            "dimmer",
            Some(proto::set_control_state_request::Value::Level(55)),
        )
        .await
        .unwrap()
        .into_inner();
        assert_eq!(applied.value, Some(proto::control_state::Value::Level(55)));
        let pushed = tokio::time::timeout(std::time::Duration::from_secs(2), stream.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(pushed, applied);

        let code = |result: Result<tonic::Response<proto::ControlState>, tonic::Status>| {
            result.unwrap_err().code()
        };
        assert_eq!(
            code(
                set(
                    "nope",
                    Some(proto::set_control_state_request::Value::On(true))
                )
                .await
            ),
            tonic::Code::NotFound
        );
        assert_eq!(
            code(
                set(
                    "light",
                    Some(proto::set_control_state_request::Value::Level(1))
                )
                .await
            ),
            tonic::Code::InvalidArgument
        );
        assert_eq!(code(set("light", None).await), tonic::Code::InvalidArgument);
    }

    #[test]
    fn a_reset_gpio_releases_the_chip_before_it_is_talked_to() {
        let entries = vec![ControlConfig {
            reset_gpio: Some(17),
            ..entry("a0", "switch", "mcp23017", Some(0))
        }];
        let log = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(&entries, fake_opener(&log), fake_reset(&log), None);

        let steps: Vec<u8> = log
            .lock()
            .unwrap()
            .writes
            .iter()
            .map(|(_, b)| b[0])
            .collect();
        // Reset high first, then latch and direction.
        assert_eq!(steps, [0xF1, MCP23017_OLATA, MCP23017_IODIRA]);
        assert!(hub.states()[0].available);

        hub.shut_down();
        assert_eq!(log.lock().unwrap().writes.last().unwrap().1, [0xF0]);
    }

    #[test]
    fn after_shut_down_nothing_lifts_the_reset_again() {
        // As on carnine-pc without the board: the chip never answers, so the
        // retry every five seconds keeps pulsing the reset - and the backend
        // still runs for a few seconds after the shutdown began.
        let entries = vec![ControlConfig {
            reset_gpio: Some(17),
            ..entry("a0", "switch", "mcp23017", Some(0))
        }];
        let log = Arc::new(StdMutex::new(BusLog {
            broken: true,
            ..BusLog::default()
        }));
        let hub = ControlHub::new(&entries, fake_opener(&log), fake_reset(&log), None);

        hub.shut_down();
        hub.retry_unavailable();
        assert!(matches!(
            hub.set("a0", Value::On(true)),
            Err(SetError::Unavailable(_))
        ));

        assert_eq!(log.lock().unwrap().writes.last().unwrap().1, [0xF0]);
    }

    #[test]
    fn a_chip_that_came_back_gets_a_reset_pulse_first() {
        let entries = vec![ControlConfig {
            reset_gpio: Some(17),
            ..entry("a0", "switch", "mcp23017", Some(0))
        }];
        let log = Arc::new(StdMutex::new(BusLog {
            broken: true,
            ..BusLog::default()
        }));
        let hub = ControlHub::new(&entries, fake_opener(&log), fake_reset(&log), None);
        assert!(!hub.states()[0].available);

        log.lock().unwrap().broken = false;
        log.lock().unwrap().writes.clear();
        hub.retry_unavailable();

        let steps: Vec<u8> = log
            .lock()
            .unwrap()
            .writes
            .iter()
            .map(|(_, b)| b[0])
            .collect();
        assert_eq!(steps, [0xF0, 0xF1, MCP23017_OLATA, MCP23017_IODIRA]);
        assert!(hub.states()[0].available);
    }

    /// What the fake broker connection was asked to send; fails on demand.
    #[derive(Default)]
    struct SentLog {
        sent: Vec<(String, String)>,
        broken: bool,
    }

    struct FakeLink(Arc<StdMutex<SentLog>>);

    impl MqttLink for FakeLink {
        fn publish(&self, topic: &str, payload: &str) -> io::Result<()> {
            let mut log = self.0.lock().unwrap();
            if log.broken {
                return Err(io::Error::other("request queue full"));
            }
            log.sent.push((topic.to_owned(), payload.to_owned()));
            Ok(())
        }
    }

    fn mqtt(id: &str, kind: &str, topic: &str, state_topic: Option<&str>) -> ControlConfig {
        ControlConfig {
            topic: Some(topic.to_owned()),
            state_topic: state_topic.map(str::to_owned),
            ..entry(id, kind, "mqtt", None)
        }
    }

    fn mqtt_hub(
        entries: &[ControlConfig],
        path: Option<PathBuf>,
    ) -> (ControlHub, Arc<StdMutex<SentLog>>) {
        let bus = Arc::new(StdMutex::new(BusLog::default()));
        let hub = ControlHub::new(entries, fake_opener(&bus), no_reset(), path);
        let log = Arc::new(StdMutex::new(SentLog::default()));
        hub.attach_mqtt(Arc::new(FakeLink(Arc::clone(&log))));
        (hub, log)
    }

    fn sent(log: &Arc<StdMutex<SentLog>>) -> Vec<(String, String)> {
        std::mem::take(&mut log.lock().unwrap().sent)
    }

    fn pair(topic: &str, payload: &str) -> (String, String) {
        (topic.to_owned(), payload.to_owned())
    }

    #[test]
    fn broken_mqtt_entries_are_refused_with_a_reason() {
        let cases = [
            (entry("a", "switch", "mqtt", None), "needs a topic"),
            (mqtt("a", "switch", "  ", None), "topic is empty"),
            (mqtt("a", "switch", "car/+/set", None), "not a plain topic"),
            (
                mqtt("a", "switch", "car/set", Some("car/#")),
                "not a plain topic",
            ),
            (
                ControlConfig {
                    payload_on: Some("1".into()),
                    ..mqtt("a", "slider", "car/fan", None)
                },
                "are for switches",
            ),
            (
                ControlConfig {
                    payload_on: Some("on".into()),
                    payload_off: Some("ON".into()),
                    ..mqtt("a", "switch", "car/set", None)
                },
                "are the same",
            ),
            (
                ControlConfig {
                    payload_off: Some(" ".into()),
                    ..mqtt("a", "switch", "car/set", None)
                },
                "empty payload",
            ),
        ];
        for (config, expected) in cases {
            let reason = Control::from_config(&config).unwrap_err();
            assert!(
                reason.contains(expected),
                "{reason:?} should say {expected:?}"
            );
        }
    }

    #[test]
    fn an_mqtt_entry_gets_on_off_and_does_not_restore_by_default() {
        let switch = Control::from_config(&mqtt(
            "light",
            "switch",
            " car/light/set ",
            Some("car/light"),
        ))
        .unwrap();
        assert_eq!(
            switch.binding,
            Binding::Mqtt {
                topic: "car/light/set".into(),
                state_topic: Some("car/light".into()),
                payload_on: "ON".into(),
                payload_off: "OFF".into(),
            }
        );
        assert!(!switch.restore);
        let slider = Control::from_config(&mqtt("fan", "slider", "car/fan", None)).unwrap();
        assert!(
            !slider.restore,
            "an mqtt slider does not restore unless told"
        );
        let told = Control::from_config(&ControlConfig {
            restore: Some(true),
            ..mqtt("fan", "slider", "car/fan", None)
        })
        .unwrap();
        assert!(told.restore);
    }

    #[test]
    fn mqtt_controls_wait_for_the_broker_then_send_their_payloads() {
        let entries = [
            mqtt("light", "switch", "car/light/set", None),
            mqtt("fan", "slider", "car/fan/set", None),
            ControlConfig {
                payload_on: Some("1".into()),
                payload_off: Some("0".into()),
                ..mqtt("pump", "switch", "car/pump", None)
            },
            entry("demo", "switch", "demo", None),
        ];
        let (hub, log) = mqtt_hub(&entries, None);
        let mut changes = hub.subscribe();
        assert!(hub.states()[..3].iter().all(|state| !state.available));
        assert!(
            hub.states()[3].available,
            "other chips do not wait for the broker"
        );
        assert_eq!(
            hub.set("light", Value::On(true)),
            Err(SetError::Unavailable(
                "not connected to the MQTT broker".into()
            ))
        );

        hub.mqtt_connected(true);
        assert!(hub.states().iter().all(|state| state.available));
        let mut announced: Vec<String> = Vec::new();
        while let Ok(state) = changes.try_recv() {
            announced.push(state.id);
        }
        assert_eq!(announced, ["light", "fan", "pump"]);
        assert!(sent(&log).is_empty(), "connecting sends nothing");

        hub.set("light", Value::On(true)).unwrap();
        hub.set("light", Value::On(false)).unwrap();
        hub.set("fan", Value::Level(42)).unwrap();
        hub.set("pump", Value::On(true)).unwrap();
        assert_eq!(
            sent(&log),
            [
                pair("car/light/set", "ON"),
                pair("car/light/set", "OFF"),
                pair("car/fan/set", "42"),
                pair("car/pump", "1"),
            ]
        );
        assert_eq!(hub.state("fan").unwrap().value, Value::Level(42));
    }

    #[test]
    fn a_lost_broker_greys_out_and_a_failed_send_keeps_the_value() {
        let (hub, log) = mqtt_hub(&[mqtt("light", "switch", "car/light/set", None)], None);
        hub.mqtt_connected(true);
        hub.set("light", Value::On(true)).unwrap();

        log.lock().unwrap().broken = true;
        assert!(matches!(
            hub.set("light", Value::On(false)),
            Err(SetError::Unavailable(_))
        ));
        assert_eq!(hub.state("light").unwrap().value, Value::On(true));

        log.lock().unwrap().broken = false;
        hub.mqtt_connected(false);
        assert!(!hub.state("light").unwrap().available);
        assert!(matches!(
            hub.set("light", Value::On(false)),
            Err(SetError::Unavailable(_))
        ));
        assert_eq!(sent(&log), [pair("car/light/set", "ON")]);
    }

    #[test]
    fn only_restore_sends_and_only_on_the_first_connect() {
        let path = std::env::temp_dir().join(format!(
            "carnine-controls-mqtt-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let entries = [
            mqtt("light", "switch", "car/light/set", None),
            ControlConfig {
                restore: Some(true),
                ..mqtt("fan", "slider", "car/fan/set", None)
            },
        ];
        {
            let (hub, _) = mqtt_hub(&entries, Some(path.clone()));
            hub.mqtt_connected(true);
            hub.set("light", Value::On(true)).unwrap();
            hub.set("fan", Value::Level(60)).unwrap();
        }

        let (hub, log) = mqtt_hub(&entries, Some(path.clone()));
        hub.mqtt_connected(true);
        assert_eq!(sent(&log), [pair("car/fan/set", "60")]);
        hub.mqtt_connected(false);
        hub.mqtt_connected(true);
        assert!(sent(&log).is_empty(), "a reconnect sends nothing");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn the_state_topic_is_the_state() {
        let entries = [
            mqtt("light", "switch", "car/light/set", Some("car/light")),
            mqtt("lamp", "switch", "car/lamp/set", Some("car/light")),
            mqtt("fan", "slider", "car/fan/set", Some("car/fan")),
            mqtt("pump", "switch", "car/pump/set", None),
        ];
        let (hub, log) = mqtt_hub(&entries, None);
        assert_eq!(hub.mqtt_state_topics(), ["car/light", "car/fan"]);
        hub.mqtt_connected(true);
        let mut changes = hub.subscribe();

        hub.mqtt_message("car/light", b" on ");
        assert_eq!(hub.state("light").unwrap().value, Value::On(true));
        assert_eq!(hub.state("lamp").unwrap().value, Value::On(true));
        assert_eq!(changes.try_recv().unwrap().id, "light");
        assert_eq!(changes.try_recv().unwrap().id, "lamp");

        hub.mqtt_message("car/light", b"ON");
        assert!(changes.try_recv().is_err(), "the same value is no change");
        hub.mqtt_message("car/light", b"{\"POWER\":\"OFF\"}");
        assert_eq!(
            hub.state("light").unwrap().value,
            Value::On(true),
            "not understood"
        );
        hub.mqtt_message("car/light", b"0");
        assert_eq!(hub.state("light").unwrap().value, Value::On(false));

        for (payload, level) in [("37.6", 38), ("150", 100), ("-3", 0)] {
            hub.mqtt_message("car/fan", payload.as_bytes());
            assert_eq!(
                hub.state("fan").unwrap().value,
                Value::Level(level),
                "{payload}"
            );
        }
        hub.mqtt_message("car/fan", b"NaN");
        assert_eq!(hub.state("fan").unwrap().value, Value::Level(0));
        hub.mqtt_message("car/pump/set", b"ON");
        assert_eq!(
            hub.state("pump").unwrap().value,
            Value::On(false),
            "no state topic"
        );
        assert!(sent(&log).is_empty(), "a report is not sent back");
    }

    #[test]
    fn after_shut_down_mqtt_sends_and_takes_nothing() {
        let (hub, log) = mqtt_hub(
            &[mqtt("light", "switch", "car/light/set", Some("car/light"))],
            None,
        );
        hub.mqtt_connected(true);
        hub.set("light", Value::On(true)).unwrap();
        sent(&log);

        hub.shut_down();
        hub.mqtt_message("car/light", b"OFF");
        hub.mqtt_connected(false);
        assert_eq!(hub.state("light").unwrap().value, Value::On(true));
        assert!(sent(&log).is_empty(), "nothing is switched off on exit");
    }
}
