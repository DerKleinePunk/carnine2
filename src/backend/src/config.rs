use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct Config {
    pub server: ServerConfig,
    pub media: MediaConfig,
    pub audio: AudioConfig,
    pub logging: LoggingConfig,
    /// Optional: configurations written before health sampling existed stay
    /// valid and get the defaults below.
    #[serde(default)]
    pub system: SystemConfig,
    /// Optional: without it navigation runs with no position source.
    #[serde(default)]
    pub navigation: NavigationConfig,
    /// Optional: without it the backend does not talk to a power supply.
    #[serde(default)]
    pub power_supply: PowerSupplyConfig,
    /// Optional: defaults of the reversing camera; what the settings page
    /// saves overrides them (CameraService).
    #[serde(default)]
    pub camera: CameraConfig,
    /// Optional: without a hash the factory default exit password applies.
    #[serde(default)]
    pub exit_password: ExitPasswordConfig,
    /// Switches and sliders of the "Technik" page (ControlService). Checked
    /// by the controls module, which skips a broken entry instead of
    /// keeping the backend from starting.
    #[serde(default)]
    pub controls: Vec<ControlConfig>,
    /// Optional: the display's backlight over a PWM channel, for the
    /// brightness in the options (SystemService).
    #[serde(default)]
    pub display: DisplayConfig,
    /// Optional: spoken turn announcements. Without the voice package the
    /// backend runs on silently.
    #[serde(default)]
    pub voice: VoiceConfig,
    /// Optional: where the reverse gear is read from (#137). Without it the
    /// backend reports the gear as not configured.
    #[serde(default)]
    pub reverse_gear: ReverseGearConfig,
    /// Optional: updates from GitHub releases on demand (#148). Off without
    /// the section.
    #[serde(default)]
    pub update: UpdateConfig,
    /// Optional: music from the phone over Bluetooth (#225). Off unless the
    /// driver switches it on in the options.
    #[serde(default)]
    pub bluetooth: BluetoothConfig,
    /// Optional: the MQTT broker for controls with chip "mqtt" (#134).
    /// Without a broker no connection is made.
    #[serde(default)]
    pub mqtt: MqttConfig,
    /// Why `config.d/99-ui.toml` (the expert page, #138) was left out at
    /// start; `None` when it was used or is not there. Never in a file.
    #[serde(skip)]
    pub ui_drop_in_error: Option<String>,
    /// Files of the configuration left out at start because they could not
    /// be read or made it invalid, in file order (#410). Never in a file.
    #[serde(skip)]
    pub left_out: Vec<LeftOut>,
    /// `config.toml` itself could not be used: the backend runs on the
    /// built-in defaults, with the drop-ins over them (#410).
    #[serde(skip)]
    pub safe_mode: bool,
}

/// A configuration file left out at start, and why (#410).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    pub file: PathBuf,
    pub error: String,
}

/// The configuration the image installs, for when `config.toml` cannot be
/// used (#410): the backend starts on it instead of not at all.
const BUILT_IN: &str = include_str!("../../../resources/config/carnine.toml");

/// The drop-in the expert page writes (#138). It is laid over everything
/// else, last, and left out when the configuration is invalid with it but
/// valid without it, so the page can never keep the backend from starting.
pub const UI_DROP_IN: &str = "99-ui.toml";

/// `[update]`: updates from GitHub releases on demand (#148). The backend
/// checks at start and on request, downloads and installs only on request.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct UpdateConfig {
    /// Check for updates at all. Off by default; an `[update]` drop-in
    /// switches it on (the image does not yet, #148).
    pub enabled: bool,
    /// The newest release, as GitHub's API answers it. A test device may
    /// point it at a local server.
    pub source: String,
    /// The minisign public keys a release may be signed with.
    pub keys_dir: PathBuf,
    /// Downloaded releases, one folder per version; also the way back.
    pub cache_dir: PathBuf,
    /// Releases kept in the cache, the installed one included.
    pub keep_versions: usize,
}

impl UpdateConfig {
    fn validate(&self) -> Result<()> {
        // Plain http is allowed for a test server: the signature, not the
        // transport, decides what gets installed.
        anyhow::ensure!(
            self.source.starts_with("https://") || self.source.starts_with("http://"),
            "[update] source must be an http(s) URL, got {:?}",
            self.source
        );
        anyhow::ensure!(
            self.keep_versions >= 1,
            "[update] keep_versions must be at least 1"
        );
        Ok(())
    }
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            source: "https://api.github.com/repos/DerKleinePunk/carnine2/releases/latest"
                .to_owned(),
            keys_dir: PathBuf::from("/usr/share/carnine/update-keys"),
            cache_dir: PathBuf::from("/var/cache/carnine/update"),
            keep_versions: 2,
        }
    }
}

/// `[voice]`: text to speech for turn announcements (sherpa-onnx).
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct VoiceConfig {
    /// Speak at all; the options can switch it, which is then saved.
    pub enabled: bool,
    /// Where libsherpa-onnx-c-api.so and libonnxruntime.so are.
    pub library_dir: PathBuf,
    /// Folder holding one subfolder per voice.
    pub voices_dir: PathBuf,
    /// The voice's subfolder, "thorsten-medium" or "thorsten-low".
    pub voice: String,
    /// Core the synthesis runs on, away from the map; none for no pinning.
    pub cpu: Option<usize>,
    /// Threads of the synthesis.
    pub threads: u32,
    /// Synthesized speech lives here (tmpfs).
    pub cache_dir: PathBuf,
    /// Loudness of announcements, 0-100; the options can change it.
    pub volume_percent: u32,
    /// Music level while an announcement plays, 0-100.
    pub music_under_percent: u32,
    /// Spoken lane hints after the turn announcements (#159); the options
    /// can switch them.
    pub lane_hints: bool,
    /// Sentences kept synthesized for good, synthesized once the voice is on
    /// and pinned in the cache, so they play at once even when the prepared
    /// list did not reach them. They have to match the map library's texts
    /// word for word; an empty list synthesizes none.
    pub fixed_texts: Vec<String>,
}

/// The map library's sentence when it computes the route again (local_map
/// `AnnouncementTexts.german.rerouting`). The library prepares it last in
/// every list, so a newer list, a full cache or no route yet can leave it
/// unsynthesized; then it waits for its synthesis, 1.4 s on a Pi 4.
pub const REROUTING_TEXT: &str = "Die Route wird neu berechnet.";

/// The sentence of "Sprache testen" in the options (frontend
/// `AnnouncementSettingsController.testSentence`). Nobody prepares it, so
/// the first tap after a start waited for its synthesis (#170).
pub const TEST_TEXT: &str = "In 300 Metern rechts abbiegen.";

impl Default for VoiceConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            library_dir: PathBuf::from("/usr/lib/carnine/voice"),
            voices_dir: PathBuf::from("/usr/share/carnine/voices"),
            voice: "thorsten-medium".to_string(),
            cpu: Some(3),
            threads: 1,
            cache_dir: PathBuf::from("/run/carnine/voice"),
            volume_percent: 100,
            music_under_percent: 30,
            lane_hints: true,
            fixed_texts: vec![REROUTING_TEXT.to_string(), TEST_TEXT.to_string()],
        }
    }
}

/// `[bluetooth]`: pairing and music from the phone (#225).
#[derive(Debug, Clone, PartialEq, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct BluetoothConfig {
    /// The default until the driver switches it in the options, which is
    /// then saved. Off: the radio stays off and nothing is visible.
    pub enabled: bool,
    /// The name phones show.
    pub name: String,
    /// How long the car is visible and pairable after "Handy koppeln".
    pub pairing_window_seconds: u32,
    /// Phones kept paired; pairing another needs one removed first.
    pub max_paired_devices: usize,
    /// Music from the phone (A2DP) through the backend's mixer.
    pub a2dp: bool,
    /// The phone's sound comes in bursts; this much is kept ahead. More
    /// rides out longer gaps (a phone that is also a hotspot) and delays
    /// the sound by as much.
    pub buffer_ms: u32,
    /// The phone's level against the own music, set on the device. Above
    /// 0 dB a soft limiter keeps it from clipping.
    pub phone_gain_db: f32,
}

/// Longest pairing window `[bluetooth]` accepts; BlueZ counts it in seconds
/// and a car should not stay visible for long.
pub const MAX_PAIRING_WINDOW_SECONDS: u32 = 600;
/// Most phones `[bluetooth]` accepts.
pub const MAX_PAIRED_DEVICES: usize = 20;
/// Range of `[bluetooth] buffer_ms`.
pub const PHONE_BUFFER_MS: std::ops::RangeInclusive<u32> = 100..=1500;
/// Range of `[bluetooth] phone_gain_db`.
pub const PHONE_GAIN_DB: std::ops::RangeInclusive<f32> = -20.0..=20.0;

impl Default for BluetoothConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            name: "carnine".to_string(),
            pairing_window_seconds: 120,
            max_paired_devices: 5,
            a2dp: true,
            buffer_ms: 500,
            // Hearing test on carnine-pc 04.12.2026 (Galaxy A55): +10 dB
            // (from 23.11.) was too loud with Samsung Music, +4 dB fitted;
            // Spotify levels itself.
            phone_gain_db: 4.0,
        }
    }
}

impl BluetoothConfig {
    fn validate(&self) -> Result<()> {
        let name = self.name.trim();
        // BlueZ cuts the name at 248 bytes; phones show far less.
        if name.is_empty() || self.name.len() > 248 {
            anyhow::bail!("bluetooth.name must be 1 to 248 bytes, not {:?}", self.name);
        }
        if !(30..=MAX_PAIRING_WINDOW_SECONDS).contains(&self.pairing_window_seconds) {
            anyhow::bail!(
                "bluetooth.pairing_window_seconds must be between 30 and {MAX_PAIRING_WINDOW_SECONDS}, not {}",
                self.pairing_window_seconds
            );
        }
        if !(1..=MAX_PAIRED_DEVICES).contains(&self.max_paired_devices) {
            anyhow::bail!(
                "bluetooth.max_paired_devices must be between 1 and {MAX_PAIRED_DEVICES}, not {}",
                self.max_paired_devices
            );
        }
        if !PHONE_BUFFER_MS.contains(&self.buffer_ms) {
            anyhow::bail!(
                "bluetooth.buffer_ms must be between {} and {}, not {}",
                PHONE_BUFFER_MS.start(),
                PHONE_BUFFER_MS.end(),
                self.buffer_ms
            );
        }
        if !PHONE_GAIN_DB.contains(&self.phone_gain_db) {
            anyhow::bail!(
                "bluetooth.phone_gain_db must be between {} and {}, not {}",
                PHONE_GAIN_DB.start(),
                PHONE_GAIN_DB.end(),
                self.phone_gain_db
            );
        }
        Ok(())
    }
}

/// Id of the control built from `[display.backlight]`.
pub const BACKLIGHT_ID: &str = "display_backlight";

/// `[display]`. Only the backlight so far.
#[derive(Debug, Clone, Default, Deserialize, serde::Serialize)]
pub struct DisplayConfig {
    #[serde(default)]
    pub backlight: Option<BacklightConfig>,
}

/// `[display.backlight]`: a display modified so that a PWM channel of the
/// Pi drives its backlight (Waveshare 7H: resistor out, pad to GPIO 19).
#[derive(Debug, Clone, Default, Deserialize, serde::Serialize)]
pub struct BacklightConfig {
    /// sysfs PWM chip, /sys/class/pwm/pwmchip0 unless given.
    #[serde(default)]
    pub pwm_chip: Option<PathBuf>,
    /// Channel of that chip: 1 is GPIO 19 with `dtoverlay=pwm-2chan`.
    pub channel: u32,
    /// Hz, 1000 unless given; Waveshare asks for more than 1 kHz.
    #[serde(default)]
    pub frequency: Option<u32>,
    /// Duty cycle at the lowest setting, 10 % unless given, so the screen
    /// never goes dark from the options.
    #[serde(default)]
    pub min_percent: Option<u32>,
}

impl DisplayConfig {
    /// The backlight as a control of the controls module, hidden from the
    /// "Technik" page and set through SystemService instead.
    pub fn backlight_control(&self) -> Option<ControlConfig> {
        let backlight = self.backlight.as_ref()?;
        Some(ControlConfig {
            id: BACKLIGHT_ID.to_owned(),
            name: "Display".to_owned(),
            kind: "slider".to_owned(),
            chip: "pwm".to_owned(),
            pwm_chip: backlight.pwm_chip.clone(),
            channel: Some(backlight.channel),
            frequency: Some(backlight.frequency.unwrap_or(1000)),
            min_level: Some(backlight.min_percent.unwrap_or(10)),
            restore: Some(true),
            backlight: true,
            ..ControlConfig::default()
        })
    }
}

/// One `[[controls]]` entry. Kept as plain strings and options here; see
/// `controls::Control::from_config` for what is accepted.
#[derive(Debug, Clone, Default, Deserialize, serde::Serialize)]
pub struct ControlConfig {
    pub id: String,
    pub name: String,
    /// "switch" or "slider".
    #[serde(rename = "type")]
    pub kind: String,
    /// "mcp23017", "pwm", "mqtt" or "demo" (keeps what is set, for WSL and
    /// tests).
    #[serde(default)]
    pub chip: String,
    /// I2C bus device, /dev/i2c-1 unless given.
    #[serde(default)]
    pub bus: Option<PathBuf>,
    /// 7-bit I2C address, 0x20 unless given.
    #[serde(default)]
    pub address: Option<u16>,
    /// MCP23017: 0-7 = GPA0-7, 8-15 = GPB0-7.
    #[serde(default)]
    pub pin: Option<u8>,
    /// Bring back the last value at start-up. Unset: sliders do, switches
    /// start off.
    #[serde(default)]
    pub restore: Option<bool>,
    /// GPIO (BCM number) that holds the chip's /RESET high; on Michael's IO
    /// board a pull-down keeps the MCP23017 in reset without it. The same
    /// for every control of one chip.
    #[serde(default)]
    pub reset_gpio: Option<u32>,
    /// GPIO character device of reset_gpio, /dev/gpiochip0 unless given.
    #[serde(default)]
    pub gpio_chip: Option<PathBuf>,
    /// chip "pwm": sysfs PWM chip, /sys/class/pwm/pwmchip0 unless given.
    #[serde(default)]
    pub pwm_chip: Option<PathBuf>,
    /// chip "pwm": channel of that chip; with `dtoverlay=pwm-2chan` 0 is
    /// GPIO 18 (Pin 12) and 1 is GPIO 19 (Pin 35).
    #[serde(default)]
    pub channel: Option<u32>,
    /// chip "pwm": Hz, 100 unless given (the case fan stage on the IO
    /// board switches slowly).
    #[serde(default)]
    pub frequency: Option<u32>,
    /// chip "pwm": duty cycle in percent at the lowest setting above off,
    /// e.g. where a fan still turns; 0 unless given.
    #[serde(default)]
    pub min_level: Option<u32>,
    /// chip "pwm": full duty for this long when switching on from off, so a
    /// fan starts; 0 unless given.
    #[serde(default)]
    pub kick_ms: Option<u64>,
    /// Full (on, 100 %) while the CPU overheat warning is on, back to the
    /// own value when it clears; e.g. the case fan. Off unless given.
    #[serde(default)]
    pub boost_on_overheat: Option<bool>,
    /// chip "mqtt": topic the value is sent to ("ON"/"OFF" or 0-100).
    #[serde(default)]
    pub topic: Option<String>,
    /// chip "mqtt": topic the device reports its state on; the page shows
    /// what comes there. Without it the page shows what was sent last.
    #[serde(default)]
    pub state_topic: Option<String>,
    /// chip "mqtt", switches: what is sent for on, "ON" unless given.
    #[serde(default)]
    pub payload_on: Option<String>,
    /// chip "mqtt", switches: what is sent for off, "OFF" unless given.
    #[serde(default)]
    pub payload_off: Option<String>,
    /// chip "mqtt": take topics and payloads from the Home Assistant
    /// discovery config with this unique_id (or object id) instead of
    /// topic/state_topic/payload_on/payload_off (#134 A).
    #[serde(default)]
    pub discovery_id: Option<String>,
    /// chip "mqtt" with discovery_id: path to the state in a JSON report
    /// ("Status.Alarm"), for a value_template that is more than a path.
    #[serde(default)]
    pub state_path: Option<String>,
    /// Set only for the entry built from `[display.backlight]`.
    #[serde(skip)]
    pub backlight: bool,
}

/// `[mqtt]`: the broker the controls with chip "mqtt" talk to (#134). The
/// password is never written back out (expert page, logs).
#[derive(Clone, Default, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct MqttConfig {
    /// "mqtt://host:port", "host:port" or "host" (port 1883 unless given).
    /// Unset: no connection, the mqtt controls stay unavailable.
    pub broker: Option<String>,
    /// Client id at the broker; "carnine-<hostname>" unless given. Two
    /// clients with the same id throw each other out.
    pub client_id: Option<String>,
    pub username: Option<String>,
    #[serde(skip_serializing)]
    pub password: Option<String>,
    /// Seconds between pings; 30 unless given.
    pub keep_alive_seconds: Option<u64>,
    /// Announce our own controls (not the mqtt ones, not the backlight)
    /// with Home Assistant MQTT discovery and take commands for them
    /// (#134 B). Off unless given.
    pub publish_controls: bool,
    /// Topic the announced controls live under: `<base>/<id>/set`,
    /// `.../state`, `.../availability` and `<base>/availability`;
    /// "carnine/<node>" unless given (node: the client id in a-z, 0-9, _).
    pub base_topic: Option<String>,
    /// Discovery prefix of Home Assistant, "homeassistant" unless given.
    pub discovery_prefix: Option<String>,
}

impl std::fmt::Debug for MqttConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MqttConfig")
            .field("broker", &self.broker)
            .field("client_id", &self.client_id)
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<hidden>"))
            .field("keep_alive_seconds", &self.keep_alive_seconds)
            .field("publish_controls", &self.publish_controls)
            .field("base_topic", &self.base_topic)
            .field("discovery_prefix", &self.discovery_prefix)
            .finish()
    }
}

/// Port of an MQTT broker unless `[mqtt] broker` names one.
pub const MQTT_DEFAULT_PORT: u16 = 1883;

/// Host and port of `broker`: "mqtt://host:port", "tcp://host:port",
/// "host:port" or "host" (port 1883), IPv6 in brackets.
pub fn broker_address(broker: &str) -> Result<(String, u16), String> {
    let text = broker.trim();
    let rest = match text.split_once("://") {
        Some(("mqtt" | "tcp", rest)) => rest,
        Some((scheme, _)) => {
            return Err(format!(
                "{scheme}:// is not supported, only mqtt:// (no TLS)"
            ))
        }
        None => text,
    };
    let rest = rest.trim_end_matches('/');
    let (host, port) = if let Some(bracketed) = rest.strip_prefix('[') {
        let (host, after) = bracketed
            .split_once(']')
            .ok_or("an IPv6 address without ]")?;
        match after {
            "" => (host, None),
            port => (
                host,
                Some(port.strip_prefix(':').ok_or("expected :port after ]")?),
            ),
        }
    } else {
        match rest.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (rest, None),
        }
    };
    if host.is_empty() {
        return Err("no host".to_owned());
    }
    if host.contains(['/', '@', ' ', ':']) && !rest.starts_with('[') {
        return Err(format!("{host:?} is not a host name or address"));
    }
    let port = match port {
        None => MQTT_DEFAULT_PORT,
        Some(port) => port
            .parse::<u16>()
            .ok()
            .filter(|port| *port != 0)
            .ok_or_else(|| format!("port {port:?} is not 1-65535"))?,
    };
    Ok((host.to_owned(), port))
}

/// A topic others are put under: not empty, no `+`/`#`/NUL, no `/` at
/// either end, no empty level, at most 200 bytes.
pub fn check_topic_prefix(topic: &str) -> Result<(), String> {
    if topic.is_empty() || topic.len() > 200 {
        return Err("must be 1-200 bytes".to_owned());
    }
    if topic.contains(['+', '#', '\0']) {
        return Err("no + or # in it".to_owned());
    }
    if topic.split('/').any(str::is_empty) {
        return Err("no / at the start or end and no //".to_owned());
    }
    Ok(())
}

/// Keep-alive `[mqtt]` accepts, in seconds.
pub const MQTT_KEEP_ALIVE_SECONDS: std::ops::RangeInclusive<u64> = 5..=3600;

impl MqttConfig {
    fn validate(&self) -> Result<()> {
        if let Some(broker) = &self.broker {
            broker_address(broker)
                .map_err(|reason| anyhow::anyhow!("mqtt.broker {broker:?}: {reason}"))?;
        }
        if let Some(id) = &self.client_id {
            if id.is_empty() || id.len() > 64 || !id.chars().all(|c| c.is_ascii_graphic()) {
                anyhow::bail!("mqtt.client_id must be 1-64 visible ASCII characters: {id:?}");
            }
        }
        if self.password.is_some() && self.username.is_none() {
            anyhow::bail!("mqtt.password needs mqtt.username");
        }
        if let Some(seconds) = self
            .keep_alive_seconds
            .filter(|seconds| !MQTT_KEEP_ALIVE_SECONDS.contains(seconds))
        {
            anyhow::bail!(
                "mqtt.keep_alive_seconds must be between {} and {}, not {seconds}",
                MQTT_KEEP_ALIVE_SECONDS.start(),
                MQTT_KEEP_ALIVE_SECONDS.end()
            );
        }
        for (key, topic) in [
            ("base_topic", &self.base_topic),
            ("discovery_prefix", &self.discovery_prefix),
        ] {
            if let Some(topic) = topic {
                check_topic_prefix(topic)
                    .map_err(|reason| anyhow::anyhow!("mqtt.{key} {topic:?}: {reason}"))?;
            }
        }
        Ok(())
    }
}

/// The password "Beenden" asks for (#51), as an Argon2id hash only. The
/// image ships the factory default; SetExitPassword writes a changed one
/// into the drop-in `30-exit-password.toml`.
#[derive(Debug, Clone, Default, Deserialize, serde::Serialize)]
pub struct ExitPasswordConfig {
    #[serde(default)]
    pub hash: Option<String>,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct ServerConfig {
    /// Primary gRPC transport (ADR-002): a Unix domain socket local to this
    /// machine. Frontend and backend run as the same user in production, so
    /// this needs no separate auth layer - only filesystem permissions.
    pub socket_path: PathBuf,
    /// Optional TCP loopback fallback, off by default. Only needed in
    /// development setups where client and server do not share a
    /// kernel/socket namespace, e.g. a Windows-hosted Flutter debug build
    /// talking to a backend running inside WSL2. Must stay unset in the
    /// versioned configuration and the generated image (docs/07-deployment.md).
    #[serde(default)]
    pub tcp_address: Option<String>,
    /// Permissions for the socket file, as an octal string such as `"0660"`.
    /// Unset means `0600`: only the `carnine` user itself, which is what
    /// production runs (docs/07-deployment.md §7.4). Widening this to `0660`
    /// lets every member of the `carnine` group connect - useful on a test
    /// device where a second login needs to reach the service, and a
    /// deliberate weakening everywhere else. Overridable through
    /// `CARNINE_SOCKET_MODE`, which is how the test Pi sets it: a systemd
    /// drop-in survives a deployment, this file does not.
    #[serde(default)]
    pub socket_mode: Option<String>,
}

/// Permissions the socket gets when `socket_mode` says nothing.
pub const DEFAULT_SOCKET_MODE: u32 = 0o600;

impl ServerConfig {
    /// Parsed `socket_mode`, or the default when unset.
    pub fn socket_permissions(&self) -> Result<u32> {
        let Some(mode) = &self.socket_mode else {
            return Ok(DEFAULT_SOCKET_MODE);
        };
        let parsed = u32::from_str_radix(mode.trim(), 8)
            .with_context(|| format!("server.socket_mode {mode} is not an octal file mode"))?;
        if parsed > 0o777 {
            anyhow::bail!("server.socket_mode {mode} sets bits outside the permission bits");
        }
        if parsed & 0o007 != 0 {
            anyhow::bail!("server.socket_mode {mode} would expose the socket to every account");
        }
        Ok(parsed)
    }
}

/// The values of `media.resume_mode` the player knows (see its
/// `play_playlist` and `restore_path`); the first is the fallback (#355).
pub const RESUME_MODES: [&str; 3] = ["restore_paused", "auto-play", "start-last-title"];

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct MediaConfig {
    pub database_path: PathBuf,
    pub folders: Vec<PathBuf>,
    pub supported_formats: Vec<String>,
    pub rescan_on_start: bool,
    pub resume_mode: String,
    pub cover_cache_dir: PathBuf,
}

impl MediaConfig {
    /// `resume_mode` if the player knows it, else `restore_paused` (#355).
    /// Not refused in `validate`: in the car a refused start is a restart
    /// loop until the power supply's watchdog cuts the Pi; `run()` logs the
    /// fallback instead.
    pub fn effective_resume_mode(&self) -> &str {
        if RESUME_MODES.contains(&self.resume_mode.as_str()) {
            &self.resume_mode
        } else {
            RESUME_MODES[0]
        }
    }
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct AudioConfig {
    /// Where the volume survives a restart. Optional: configurations written
    /// before it existed keep the path that used to be fixed in the code.
    #[serde(default = "default_volume_state_path")]
    pub volume_state_path: PathBuf,
    /// Channels the output is opened with; without it the device's own
    /// default (stereo). 4 or 6 feed rear speakers, e.g. through an AC-3
    /// encoder to a 5.1 decoder: the music plays there at its full level,
    /// announcements and the lowered music only in front.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<u16>,
    /// Level of the rear speakers in percent of the front (0-100, 100 unless
    /// given), for cars whose rear amplifier is much stronger. Set once at
    /// installation; without rear speakers it does nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rear_percent: Option<u32>,
    /// ALSA card id of the output the speakers are wired to (#48), e.g.
    /// `Headphones` or `vc4hdmi0` (`/proc/asound/cards`, CLI audio-outputs).
    /// Without it the system default, as the image sets it. Read at start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_card: Option<String>,
    /// Mixer control the volume is set on, `PCM` unless given (e.g. for a
    /// USB card whose control has another name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mixer_control: Option<String>,
}

impl AudioConfig {
    /// `rear_percent` as a gain, 1.0 unless given.
    pub fn rear_level(&self) -> f32 {
        self.rear_percent.unwrap_or(100) as f32 / 100.0
    }
}

/// Whether `id` can be an ALSA card id, as `audio.output_card` takes it.
pub fn is_alsa_card_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 32
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn default_volume_state_path() -> PathBuf {
    PathBuf::from("/var/lib/carnine/audio-volume")
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct SystemConfig {
    /// Cadence for CPU temperature and load.
    #[serde(default = "default_metrics_interval_seconds")]
    pub metrics_interval_seconds: u64,
    /// Cadence for disk usage. Each sample costs a `statvfs` per filesystem and
    /// the value barely moves, so this is deliberately much slower.
    #[serde(default = "default_disk_metrics_interval_seconds")]
    pub disk_metrics_interval_seconds: u64,
    /// Filesystems to report. Empty means the default: the root filesystem
    /// plus every `media.folders` entry, deduplicated per filesystem.
    #[serde(default)]
    pub disk_paths: Vec<PathBuf>,
    /// From here on the CPU counts as overheated, and every UI shows a
    /// warning that has to be confirmed (#70). The Pi 4 throttles at 80 °C.
    #[serde(default = "default_cpu_temperature_warn_celsius")]
    pub cpu_temperature_warn_celsius: f64,
    /// Overheated ends only below this, so a reading around the warn
    /// threshold does not make the warning come and go.
    #[serde(default = "default_cpu_temperature_clear_celsius")]
    pub cpu_temperature_clear_celsius: f64,
    /// Cadence while the CPU is at or above the clear threshold.
    #[serde(default = "default_warm_metrics_interval_seconds")]
    pub warm_metrics_interval_seconds: u64,
}

fn default_metrics_interval_seconds() -> u64 {
    30
}

fn default_cpu_temperature_warn_celsius() -> f64 {
    75.0
}

fn default_cpu_temperature_clear_celsius() -> f64 {
    70.0
}

fn default_warm_metrics_interval_seconds() -> u64 {
    5
}

fn default_disk_metrics_interval_seconds() -> u64 {
    300
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            metrics_interval_seconds: default_metrics_interval_seconds(),
            disk_metrics_interval_seconds: default_disk_metrics_interval_seconds(),
            disk_paths: Vec::new(),
            cpu_temperature_warn_celsius: default_cpu_temperature_warn_celsius(),
            cpu_temperature_clear_celsius: default_cpu_temperature_clear_celsius(),
            warm_metrics_interval_seconds: default_warm_metrics_interval_seconds(),
        }
    }
}

/// Where the backend's own position comes from (ADR-021).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PositionSourceSetting {
    #[default]
    None,
    /// GPS mouse: NMEA read from `serial_device`.
    Serial,
    /// Recorded NMEA tour replayed from `replay_file` (trade fair, tests).
    Replay,
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct NavigationConfig {
    #[serde(default)]
    pub position_source: PositionSourceSetting,
    #[serde(default)]
    pub serial_device: Option<PathBuf>,
    /// Line speed of `serial_device`. 4800 is the NMEA 0183 standard rate;
    /// USB CDC receivers (`ttyACM`) ignore it, USB serial adapters (`ttyUSB`)
    /// and UARTs need the receiver's rate.
    #[serde(default = "default_serial_baud")]
    pub serial_baud: u32,
    /// Set the system clock from the first valid GPS fix while NTP has not
    /// synchronized it (no RTC, no network in the car). Needs CAP_SYS_TIME.
    #[serde(default)]
    pub set_system_clock: bool,
    /// Where SetTrackRecording writes the receiver's raw NMEA, one file per
    /// drive. Unset means recording is not available.
    #[serde(default)]
    pub track_directory: Option<PathBuf>,
    #[serde(default)]
    pub replay_file: Option<PathBuf>,
    /// Start the replay again when it reaches the end.
    #[serde(default = "default_replay_loop")]
    pub replay_loop: bool,
    /// Name of the place the replay tour ends at, shown as its destination
    /// ("Kunsthalle Montez"). Unset means street and locality from
    /// `names_database`.
    #[serde(default)]
    pub replay_destination_name: Option<String>,
    /// Trade fair mode: the device drives the replay tour on its own and the
    /// frontend returns to the map after a while without a touch (#128).
    #[serde(default)]
    pub demo_mode: bool,
    /// Base URL of the Valhalla service the backend routes with.
    #[serde(default = "default_valhalla_url")]
    pub valhalla_url: String,
    /// Region of the installed map data, reported to the frontend as is.
    #[serde(default)]
    pub map_region: String,
    /// FTS5 names index built next to the tiles (`<map>_names.db`). Unset
    /// means place search answers UNAVAILABLE.
    #[serde(default)]
    pub names_database: Option<PathBuf>,
    /// Where `carnine-install-maps` keeps the country routing packages' info
    /// and border; routes stay inside the countries installed there. Nothing
    /// there (a whole-area routing tar) leaves routes as Valhalla finds them.
    #[serde(default = "default_routing_packages_dir")]
    pub routing_packages_dir: PathBuf,
}

/// Line speeds the serial devices (GPS receivers, the power supply) use.
pub const SERIAL_BAUD_RATES: [u32; 6] = [4800, 9600, 19200, 38400, 57600, 115200];

fn default_serial_baud() -> u32 {
    4800
}

fn default_replay_loop() -> bool {
    true
}

fn default_routing_packages_dir() -> PathBuf {
    PathBuf::from("/var/lib/valhalla/pakete")
}

fn default_valhalla_url() -> String {
    "http://127.0.0.1:8002".to_string()
}

impl Default for NavigationConfig {
    fn default() -> Self {
        Self {
            position_source: PositionSourceSetting::default(),
            serial_device: None,
            serial_baud: default_serial_baud(),
            set_system_clock: false,
            track_directory: None,
            replay_file: None,
            replay_loop: default_replay_loop(),
            replay_destination_name: None,
            demo_mode: false,
            valhalla_url: default_valhalla_url(),
            map_region: String::new(),
            names_database: None,
            routing_packages_dir: default_routing_packages_dir(),
        }
    }
}

/// Video norm of the reversing camera's signal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CameraNormSetting {
    #[default]
    Ntsc,
    Pal,
}

/// Highest grabber input the backend accepts; the STK1160 has 0-4.
pub const MAX_CAMERA_INPUT: u32 = 15;

/// Picture widths the video grabber offers.
pub const CAMERA_WIDTHS: [u32; 2] = [360, 720];

/// Whether `device` may be a camera: a V4L2 node, by number or by the stable
/// /dev/v4l/ links udev makes.
pub fn is_camera_device(device: &str) -> bool {
    let numbered = device
        .strip_prefix("/dev/video")
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()));
    let linked = device
        .strip_prefix("/dev/v4l/")
        .is_some_and(|rest| !rest.is_empty() && !rest.split('/').any(|part| part == ".."));
    numbered || linked
}

/// Defaults of the reversing camera: the video grabber on the camera page.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct CameraConfig {
    #[serde(default = "default_camera_device")]
    pub device: String,
    #[serde(default)]
    pub norm: CameraNormSetting,
    #[serde(default)]
    pub input: u32,
    #[serde(default = "default_camera_width")]
    pub width: u32,
}

fn default_camera_width() -> u32 {
    360
}

fn default_camera_device() -> String {
    "/dev/video0".to_string()
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self {
            device: default_camera_device(),
            norm: CameraNormSetting::default(),
            input: 0,
            width: default_camera_width(),
        }
    }
}

/// The car power supply AuPrV1_1 (docs/23-power-supply.md) on a serial line.
/// Its watchdog cuts the Pi off when the backend stops sending signs of life.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct PowerSupplyConfig {
    /// Off unless a supply is connected: on a device without one the backend
    /// would only retry opening the device.
    #[serde(default)]
    pub enabled: bool,
    /// The link the backend package's udev rule creates for uart5.
    #[serde(default = "default_power_supply_device")]
    pub device: PathBuf,
    /// The firmware's fixed line speed.
    #[serde(default = "default_power_supply_baud")]
    pub baud: u32,
    /// Shut the Pi down when the supply goes to POWEROFF (ignition off). Off
    /// on a bench where the Pi should stay up while the ignition is tried.
    #[serde(default = "default_true")]
    pub shutdown_on_poweroff: bool,
    /// Switch the amplifier's remote input (REM) on Rel3: on once the UI is
    /// ready and the supply runs, off before the audio output closes. false
    /// when Rel3 is used for something else.
    #[serde(default = "default_true")]
    pub amplifier_relay: bool,
}

fn default_power_supply_device() -> PathBuf {
    PathBuf::from("/dev/powersupply")
}

fn default_power_supply_baud() -> u32 {
    38400
}

fn default_true() -> bool {
    true
}

impl Default for PowerSupplyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            device: default_power_supply_device(),
            baud: default_power_supply_baud(),
            shutdown_on_poweroff: true,
            amplifier_relay: true,
        }
    }
}

/// Where the reverse gear signal comes from (#137, `[reverse_gear]`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ReverseGearSource {
    /// Not read; the backend reports it as not configured.
    #[default]
    None,
    /// A GPIO input, e.g. behind an optocoupler on the reversing light.
    Gpio,
    /// Set over gRPC (`SetReverseGear`), for WSL and the trade fair.
    Demo,
    /// One bit field of a CAN message on a SocketCAN interface.
    Can,
}

/// Pull resistor of the GPIO input.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GpioBias {
    /// Pulled to 3.3 V: an optocoupler or switch to ground needs nothing else.
    #[default]
    PullUp,
    PullDown,
    /// No pull resistor; the circuit drives the line both ways.
    None,
}

/// `[reverse_gear]`: the reverse gear as one event, whatever the source.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct ReverseGearConfig {
    pub source: ReverseGearSource,
    /// The kernel ignores changes shorter than this (gpio-cdev
    /// debounce_period). 0 turns it off.
    pub debounce_ms: u32,
    pub gpio_chip: PathBuf,
    /// Line offset on `gpio_chip`. No default: the pin depends on the
    /// wiring (docs/24), so `source = "gpio"` needs it.
    pub gpio_line: Option<u32>,
    /// The line reads low while the gear is in, as with an optocoupler that
    /// pulls it to ground.
    pub active_low: bool,
    pub bias: GpioBias,
    /// SocketCAN interface, e.g. `can0` (MCP2515, docs/24).
    pub can_interface: String,
    /// Identifier of the message that carries the gear. No default: it
    /// depends on the car, so `source = "can"` needs it.
    pub can_id: Option<u32>,
    /// `can_id` is a 29-bit extended identifier.
    pub can_extended: bool,
    /// Data byte (0..7) that holds the gear.
    pub can_byte: Option<u8>,
    /// Bits of `can_byte` that matter.
    pub can_mask: Option<u8>,
    /// `can_byte & can_mask == can_value` means the gear is in.
    pub can_value: Option<u8>,
    /// No matching message for this long makes the gear unknown.
    pub timeout_ms: u32,
}

/// Bounds of `reverse_gear.timeout_ms`: below that a normal gap between two
/// messages would already count as lost, above it a pulled plug is noticed
/// too late.
pub const MIN_REVERSE_GEAR_TIMEOUT_MS: u32 = 50;
pub const MAX_REVERSE_GEAR_TIMEOUT_MS: u32 = 10_000;

/// Longest network interface name Linux takes (IFNAMSIZ minus the NUL).
const MAX_INTERFACE_NAME: usize = 15;

/// Longest debounce `[reverse_gear]` accepts; anything slower would make the
/// camera page come late.
pub const MAX_REVERSE_GEAR_DEBOUNCE_MS: u32 = 1000;

impl Default for ReverseGearConfig {
    fn default() -> Self {
        Self {
            source: ReverseGearSource::None,
            debounce_ms: 50,
            gpio_chip: PathBuf::from("/dev/gpiochip0"),
            gpio_line: None,
            active_low: true,
            bias: GpioBias::PullUp,
            can_interface: "can0".to_string(),
            can_id: None,
            can_extended: false,
            can_byte: None,
            can_mask: None,
            can_value: None,
            timeout_ms: 500,
        }
    }
}

impl ReverseGearConfig {
    fn validate(&self) -> Result<()> {
        if self.debounce_ms > MAX_REVERSE_GEAR_DEBOUNCE_MS {
            anyhow::bail!(
                "reverse_gear.debounce_ms must be between 0 and {MAX_REVERSE_GEAR_DEBOUNCE_MS}, not {}",
                self.debounce_ms
            );
        }
        match self.source {
            ReverseGearSource::None | ReverseGearSource::Demo => Ok(()),
            ReverseGearSource::Gpio => {
                if self.gpio_chip.as_os_str().is_empty() {
                    anyhow::bail!("reverse_gear.source = \"gpio\" needs reverse_gear.gpio_chip");
                }
                if self.gpio_line.is_none() {
                    anyhow::bail!(
                        "reverse_gear.source = \"gpio\" needs reverse_gear.gpio_line \
                         (the line offset on the chip, e.g. 26 for GPIO 26)"
                    );
                }
                Ok(())
            }
            ReverseGearSource::Can => self.validate_can(),
        }
    }

    fn validate_can(&self) -> Result<()> {
        let name = &self.can_interface;
        if name.is_empty()
            || name.len() > MAX_INTERFACE_NAME
            || name.contains(['/', '\0'])
            || name.chars().any(char::is_whitespace)
        {
            anyhow::bail!(
                "reverse_gear.can_interface must be a network interface name of 1 to \
                 {MAX_INTERFACE_NAME} characters, e.g. \"can0\", not {name:?}"
            );
        }
        let Some(id) = self.can_id else {
            anyhow::bail!(
                "reverse_gear.source = \"can\" needs reverse_gear.can_id \
                 (the identifier of the message, it depends on the car)"
            );
        };
        let (max_id, kind) = if self.can_extended {
            (0x1FFF_FFFF, "an extended (29-bit)")
        } else {
            (0x7FF, "a standard (11-bit)")
        };
        if id > max_id {
            anyhow::bail!(
                "reverse_gear.can_id {id:#X} is too large for {kind} identifier \
                 (at most {max_id:#X}; set can_extended = true for 29 bits)"
            );
        }
        match self.can_byte {
            None => {
                anyhow::bail!("reverse_gear.source = \"can\" needs reverse_gear.can_byte (0 to 7)")
            }
            Some(byte) if byte > 7 => {
                anyhow::bail!("reverse_gear.can_byte must be between 0 and 7, not {byte}")
            }
            Some(_) => {}
        }
        let mask = match self.can_mask {
            None | Some(0) => anyhow::bail!(
                "reverse_gear.source = \"can\" needs reverse_gear.can_mask, the bits of \
                 can_byte that hold the gear (not 0)"
            ),
            Some(mask) => mask,
        };
        let Some(value) = self.can_value else {
            anyhow::bail!(
                "reverse_gear.source = \"can\" needs reverse_gear.can_value \
                 (can_byte & can_mask == can_value means the gear is in)"
            );
        };
        if value & !mask != 0 {
            anyhow::bail!(
                "reverse_gear.can_value {value:#04X} has bits outside can_mask {mask:#04X}, \
                 so the gear could never be in"
            );
        }
        if !(MIN_REVERSE_GEAR_TIMEOUT_MS..=MAX_REVERSE_GEAR_TIMEOUT_MS).contains(&self.timeout_ms) {
            anyhow::bail!(
                "reverse_gear.timeout_ms must be between {MIN_REVERSE_GEAR_TIMEOUT_MS} and \
                 {MAX_REVERSE_GEAR_TIMEOUT_MS}, not {}",
                self.timeout_ms
            );
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct LoggingConfig {
    pub directory: PathBuf,
    pub level: String,
}

impl Config {
    pub fn validate(&self) -> Result<()> {
        if self.server.socket_path.as_os_str().is_empty() {
            anyhow::bail!("server.socket_path must not be empty");
        }
        if let Some(tcp_address) = &self.server.tcp_address {
            tcp_address
                .parse::<std::net::SocketAddr>()
                .with_context(|| format!("invalid server tcp_address {tcp_address}"))?;
        }
        if self.media.database_path.as_os_str().is_empty()
            || self
                .media
                .folders
                .iter()
                .any(|path| path.as_os_str().is_empty())
            || self.media.cover_cache_dir.as_os_str().is_empty()
            || self.audio.volume_state_path.as_os_str().is_empty()
            || self.logging.directory.as_os_str().is_empty()
        {
            anyhow::bail!("configuration contains an empty path");
        }
        if !matches!(
            self.logging.level.trim().to_ascii_lowercase().as_str(),
            "trace" | "debug" | "info" | "warn" | "error"
        ) {
            anyhow::bail!("invalid log level: {}", self.logging.level);
        }
        self.server.socket_permissions()?;
        if let Some(channels) = self.audio.channels {
            if !matches!(channels, 2 | 4 | 6) {
                anyhow::bail!("audio.channels must be 2, 4 or 6, not {channels}");
            }
        }
        if let Some(rear) = self.audio.rear_percent.filter(|rear| *rear > 100) {
            anyhow::bail!("audio.rear_percent must be between 0 and 100, not {rear}");
        }
        if let Some(card) = self
            .audio
            .output_card
            .as_ref()
            .filter(|card| !is_alsa_card_id(card))
        {
            anyhow::bail!(
                "audio.output_card must be an ALSA card id such as Headphones or vc4hdmi0 \
                 (see carnine audio-outputs), not {card:?}"
            );
        }
        if let Some(control) = self.audio.mixer_control.as_ref().filter(|control| {
            control.is_empty()
                || control.len() > 64
                || control
                    .chars()
                    .any(|c| c.is_control() || c == ',' || c == '\'')
        }) {
            anyhow::bail!("audio.mixer_control is not a mixer control name: {control:?}");
        }
        if self.system.metrics_interval_seconds == 0
            || self.system.disk_metrics_interval_seconds == 0
            || self.system.warm_metrics_interval_seconds == 0
        {
            anyhow::bail!("system metric intervals must be greater than zero");
        }
        if self
            .system
            .disk_paths
            .iter()
            .any(|path| path.as_os_str().is_empty())
        {
            anyhow::bail!("system.disk_paths contains an empty path");
        }
        let (warn, clear) = (
            self.system.cpu_temperature_warn_celsius,
            self.system.cpu_temperature_clear_celsius,
        );
        if !(warn.is_finite() && clear.is_finite() && clear < warn) {
            anyhow::bail!(
                "system.cpu_temperature_clear_celsius ({clear}) must be below \
                 system.cpu_temperature_warn_celsius ({warn})"
            );
        }
        let navigation = &self.navigation;
        let missing =
            |path: &Option<PathBuf>| path.as_ref().is_none_or(|p| p.as_os_str().is_empty());
        match navigation.position_source {
            PositionSourceSetting::Serial if missing(&navigation.serial_device) => {
                anyhow::bail!(
                    "navigation.position_source = \"serial\" needs navigation.serial_device"
                )
            }
            PositionSourceSetting::Replay if missing(&navigation.replay_file) => {
                anyhow::bail!(
                    "navigation.position_source = \"replay\" needs navigation.replay_file"
                )
            }
            _ => {}
        }
        if !SERIAL_BAUD_RATES.contains(&navigation.serial_baud) {
            anyhow::bail!(
                "navigation.serial_baud {} is not one of {:?}",
                navigation.serial_baud,
                SERIAL_BAUD_RATES
            );
        }
        let power_supply = &self.power_supply;
        if power_supply.enabled && power_supply.device.as_os_str().is_empty() {
            anyhow::bail!("power_supply.enabled needs power_supply.device");
        }
        if !SERIAL_BAUD_RATES.contains(&power_supply.baud) {
            anyhow::bail!(
                "power_supply.baud {} is not one of {:?}",
                power_supply.baud,
                SERIAL_BAUD_RATES
            );
        }
        if !is_camera_device(&self.camera.device) {
            anyhow::bail!(
                "camera.device must be /dev/video<n> or under /dev/v4l/: {}",
                self.camera.device
            );
        }
        if !CAMERA_WIDTHS.contains(&self.camera.width) {
            anyhow::bail!(
                "camera.width {} is not one of {CAMERA_WIDTHS:?}",
                self.camera.width
            );
        }
        if self.camera.input > MAX_CAMERA_INPUT {
            anyhow::bail!(
                "camera.input {} is above {MAX_CAMERA_INPUT}",
                self.camera.input
            );
        }
        if !navigation.valhalla_url.starts_with("http://") {
            anyhow::bail!(
                "navigation.valhalla_url must be a plain http:// URL on this machine: {}",
                navigation.valhalla_url
            );
        }
        self.reverse_gear.validate()?;
        self.update.validate()?;
        self.bluetooth.validate()?;
        self.mqtt.validate()?;
        Ok(())
    }

    /// Filesystems the disk sampler probes: what `system.disk_paths` says, or
    /// the root filesystem plus the media folders when it says nothing.
    pub fn disk_metric_paths(&self) -> Vec<PathBuf> {
        if !self.system.disk_paths.is_empty() {
            return self.system.disk_paths.clone();
        }
        let mut paths = vec![PathBuf::from("/")];
        paths.extend(self.media.folders.iter().cloned());
        paths
    }

    pub fn load() -> Result<(Self, PathBuf)> {
        Self::load_with_env(|key| env::var_os(key))
    }

    /// The whole of [`Config::load`], with the environment injected instead of
    /// read from the process. Tests pass `|_| None` so that they see the file
    /// as it is on disk; a developer shell that exports `CARNINE_SOCKET_PATH`
    /// or `CARNINE_TCP_ADDRESS` would otherwise make them fail for no reason.
    fn load_with_env(lookup: impl Fn(&str) -> Option<OsString>) -> Result<(Self, PathBuf)> {
        let path = lookup("CARNINE_CONFIG")
            .map(PathBuf::from)
            .or_else(|| {
                let system_path = Path::new("/etc/carnine/config.toml");
                system_path.is_file().then(|| system_path.to_path_buf())
            })
            .unwrap_or_else(|| PathBuf::from("../../resources/config/carnine.toml"));
        let mut drop_ins = Vec::new();
        let mut ui = None;
        for drop_in in Self::drop_in_files(&path)? {
            if drop_in.file_name().is_some_and(|name| name == UI_DROP_IN) {
                ui = Some(drop_in);
            } else {
                drop_ins.push(drop_in);
            }
        }
        // The expert page's file is laid over everything else, last.
        drop_ins.extend(ui);
        let resolved = Self::resolve(&path, &drop_ins, &lookup)?;
        let mut config = resolved.config;
        config.ui_drop_in_error = resolved
            .left_out
            .iter()
            .find(|left| left.file.file_name().is_some_and(|name| name == UI_DROP_IN))
            .map(|left| left.error.clone());
        config.left_out = resolved.left_out;
        config.safe_mode = resolved.safe_mode;
        Ok((config, path))
    }

    /// The configuration from `path` and `drop_ins` (in that order), never
    /// stopped by one bad file (#410):
    ///
    /// - all of them valid together: used as they are;
    /// - else each drop-in is taken in order as long as the configuration
    ///   stays valid with it, and those left out get another try once the
    ///   others are in (one may need a later one);
    /// - `path` itself unreadable, or invalid with whatever drop-ins: the
    ///   built-in defaults take its place, the drop-ins go over them the same
    ///   way ([`Resolved::safe_mode`]).
    ///
    /// Fails only when not even the built-in defaults give a valid
    /// configuration (e.g. a broken `CARNINE_*` override).
    fn resolve(
        path: &Path,
        drop_ins: &[PathBuf],
        lookup: &impl Fn(&str) -> Option<OsString>,
    ) -> Result<Resolved> {
        let mut unreadable = Vec::new();
        let mut layers = Vec::new();
        for drop_in in drop_ins {
            match read_table(drop_in) {
                Ok(table) => layers.push((drop_in.clone(), table)),
                Err(error) => unreadable.push(LeftOut {
                    file: drop_in.clone(),
                    error: format!("{error:#}"),
                }),
            }
        }
        let main = read_table(path);
        let main_error = match main {
            Ok(base) => match Self::take_valid(base, &layers, path, lookup) {
                Ok((config, table, left_out)) => {
                    return Ok(Resolved::new(config, table, unreadable, left_out, false));
                }
                Err(error) => error,
            },
            Err(error) => error,
        };
        let built_in: toml::Table =
            toml::from_str(BUILT_IN).context("the built-in configuration does not parse")?;
        let main_text = format!("{main_error:#}");
        let (config, table, left_out) =
            Self::take_valid(built_in, &layers, path, lookup).map_err(|built_in_error| {
                main_error.context(format!(
                    "not even the built-in defaults work: {built_in_error:#}"
                ))
            })?;
        let mut resolved = Resolved::new(config, table, unreadable, left_out, true);
        resolved.left_out.insert(
            0,
            LeftOut {
                file: path.to_path_buf(),
                error: main_text,
            },
        );
        Ok(resolved)
    }

    /// `base` with as many of `layers` as keep it valid (see
    /// [`Config::resolve`]); the layers left out with why. Fails when no
    /// choice of them makes `base` valid, with the error of `base` and all
    /// layers together.
    fn take_valid(
        base: toml::Table,
        layers: &[(PathBuf, toml::Table)],
        path: &Path,
        lookup: &impl Fn(&str) -> Option<OsString>,
    ) -> Result<(Self, toml::Table, Vec<LeftOut>)> {
        let merged = |taken: &[bool]| {
            let mut table = base.clone();
            for ((_, layer), _) in layers.iter().zip(taken).filter(|(_, taken)| **taken) {
                merge_tables(&mut table, layer.clone());
            }
            table
        };
        let attempt = |taken: &[bool]| Self::finish(merged(taken), path, lookup);
        let all = vec![true; layers.len()];
        let all_error = match attempt(&all) {
            Ok(config) => return Ok((config, merged(&all), Vec::new())),
            Err(error) => error,
        };
        let mut taken = vec![false; layers.len()];
        let mut errors: Vec<Option<String>> = vec![None; layers.len()];
        loop {
            let mut changed = false;
            for index in 0..layers.len() {
                if taken[index] {
                    continue;
                }
                taken[index] = true;
                match attempt(&taken) {
                    Ok(_) => changed = true,
                    Err(error) => {
                        taken[index] = false;
                        errors[index] = Some(format!("{error:#}"));
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let config = attempt(&taken).map_err(|_| all_error)?;
        let left_out = layers
            .iter()
            .zip(&taken)
            .zip(errors)
            .filter(|((_, taken), _)| !**taken)
            .map(|(((file, _), _), error)| LeftOut {
                file: file.clone(),
                error: error.unwrap_or_default(),
            })
            .collect();
        Ok((config, merged(&taken), left_out))
    }

    /// A merged table as configuration: parsed, with the environment's
    /// overrides, checked.
    fn finish(
        table: toml::Table,
        path: &Path,
        lookup: &impl Fn(&str) -> Option<OsString>,
    ) -> Result<Self> {
        let mut config: Config = toml::Value::Table(table)
            .try_into()
            .with_context(|| format!("failed to parse configuration {}", path.display()))?;
        if let Some(log_directory) = lookup("CARNINE_LOG_DIRECTORY") {
            config.logging.directory = PathBuf::from(log_directory);
        }
        if let Some(database_path) = lookup("CARNINE_DATABASE_PATH") {
            config.media.database_path = PathBuf::from(database_path);
        }
        if let Some(socket_path) = lookup("CARNINE_SOCKET_PATH") {
            config.server.socket_path = PathBuf::from(socket_path);
        }
        if let Some(socket_mode) = lookup("CARNINE_SOCKET_MODE") {
            config.server.socket_mode = Some(socket_mode.into_string().map_err(|value| {
                anyhow::anyhow!("CARNINE_SOCKET_MODE is not valid UTF-8: {value:?}")
            })?);
        }
        if let Some(tcp_address) = lookup("CARNINE_TCP_ADDRESS") {
            config.server.tcp_address = Some(tcp_address.into_string().map_err(|value| {
                anyhow::anyhow!("CARNINE_TCP_ADDRESS is not valid UTF-8: {value:?}")
            })?);
        }
        config.validate()?;
        Ok(config)
    }

    /// What the configuration at `path` would be with `ui` as its
    /// [`UI_DROP_IN`]: the same parsing and checks as at start (#138).
    /// `lookup` is the environment, as for [`Config::load`].
    pub fn with_ui_drop_in(
        path: &Path,
        ui: &toml::Table,
        lookup: impl Fn(&str) -> Option<OsString>,
    ) -> Result<Self> {
        let others: Vec<PathBuf> = Self::drop_in_files(path)?
            .into_iter()
            .filter(|drop_in| drop_in.file_name().is_none_or(|name| name != UI_DROP_IN))
            .collect();
        // What is active without the page's file, files left out at start
        // (#410) left out here too; the page's values strictly on top.
        let active = Self::resolve(path, &others, &lookup)?;
        let mut table = active.table;
        merge_tables(&mut table, ui.clone());
        Self::finish(table, path, &lookup)
    }

    /// The main file and its drop-ins one by one, in the order they are
    /// laid over each other, [`UI_DROP_IN`] last: where a value comes from.
    pub fn layers(path: &Path) -> Result<Vec<(PathBuf, toml::Table)>> {
        let mut layers = vec![(path.to_path_buf(), read_table(path)?)];
        let mut ui = None;
        for drop_in in Self::drop_in_files(path)? {
            if drop_in.file_name().is_some_and(|name| name == UI_DROP_IN) {
                ui = Some(drop_in);
                continue;
            }
            // Left out at start (#410), so it sets nothing.
            if let Ok(table) = read_table(&drop_in) {
                layers.push((drop_in, table));
            }
        }
        if let Some(ui) = ui {
            if let Ok(table) = read_table(&ui) {
                layers.push((ui, table));
            }
        }
        Ok(layers)
    }

    /// Drop-ins for the configuration at `path`: the `*.toml` files in the
    /// directory beside it named after it, `/etc/carnine/config.d` for
    /// `/etc/carnine/config.toml`, in name order. [`Config::load`] lays each
    /// over the main file, so a later file wins. No package owns them and no
    /// deployment touches them, which is what keeps device-specific sections
    /// such as `[navigation]` alive across `deploy_pi.sh`. A missing directory
    /// means no drop-ins.
    pub fn drop_in_files(path: &Path) -> Result<Vec<PathBuf>> {
        let directory = path.with_extension("d");
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(error).with_context(|| {
                    format!(
                        "failed to read configuration drop-ins {}",
                        directory.display()
                    )
                })
            }
        };
        let mut files = Vec::new();
        for entry in entries {
            let file = entry
                .with_context(|| {
                    format!(
                        "failed to read configuration drop-ins {}",
                        directory.display()
                    )
                })?
                .path();
            if file
                .extension()
                .is_some_and(|extension| extension == "toml")
                && file.is_file()
            {
                files.push(file);
            }
        }
        files.sort();
        Ok(files)
    }
}

/// What [`Config::resolve`] found: the configuration, the merged table it
/// came from, and the files left out.
struct Resolved {
    config: Config,
    table: toml::Table,
    left_out: Vec<LeftOut>,
    safe_mode: bool,
}

impl Resolved {
    fn new(
        config: Config,
        table: toml::Table,
        unreadable: Vec<LeftOut>,
        invalid: Vec<LeftOut>,
        safe_mode: bool,
    ) -> Self {
        let mut left_out: Vec<LeftOut> = unreadable.into_iter().chain(invalid).collect();
        left_out.sort_by(|a, b| a.file.cmp(&b.file));
        Self {
            config,
            table,
            left_out,
            safe_mode,
        }
    }
}

fn read_table(path: &Path) -> Result<toml::Table> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("failed to read configuration {}", path.display()))?;
    toml::from_str(&content)
        .with_context(|| format!("failed to parse configuration {}", path.display()))
}

/// Lays `overlay` over `base`: tables merge key by key, anything else
/// replaces what was there. A drop-in can so change one value of a section
/// without repeating the rest of it.
fn merge_tables(base: &mut toml::Table, overlay: toml::Table) {
    for (key, value) in overlay {
        match (base.get_mut(&key), value) {
            (Some(toml::Value::Table(existing)), toml::Value::Table(overlay)) => {
                merge_tables(existing, overlay)
            }
            (_, value) => {
                base.insert(key, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Config, TEST_TEXT};
    use std::ffi::OsString;

    #[test]
    fn loads_repository_configuration() {
        let (config, path) =
            Config::load_with_env(|_| None).expect("repository config should load");
        assert!(path.ends_with("resources/config/carnine.toml"));
        // No controls unless a drop-in names them.
        assert!(config.controls.is_empty());
        // The image ships the factory exit password, as a hash only (#51).
        let exit_hash = config.exit_password.hash.as_deref().unwrap();
        assert_eq!(exit_hash, crate::exit_password::DEFAULT_HASH);
        assert!(crate::exit_password::verify(exit_hash, "4321"));
        assert_eq!(
            config.server.socket_path,
            std::path::PathBuf::from("/run/carnine/carnine.sock")
        );
        assert_eq!(config.server.tcp_address, None);
        assert_eq!(config.server.socket_mode, None);
        assert_eq!(
            config
                .server
                .socket_permissions()
                .expect("default mode should parse"),
            0o600
        );
        assert_eq!(
            config.audio.volume_state_path,
            std::path::PathBuf::from("/var/lib/carnine/audio-volume")
        );
        assert_eq!(config.system.metrics_interval_seconds, 30);
        assert_eq!(config.system.disk_metrics_interval_seconds, 300);
    }

    #[test]
    fn environment_overrides_replace_the_file_values() {
        let (config, _) = Config::load_with_env(|key| match key {
            "CARNINE_SOCKET_PATH" => Some(OsString::from("/tmp/carnine-dev.sock")),
            "CARNINE_SOCKET_MODE" => Some(OsString::from("0660")),
            "CARNINE_TCP_ADDRESS" => Some(OsString::from("127.0.0.1:50051")),
            _ => None,
        })
        .expect("overridden config should load");
        assert_eq!(
            config.server.socket_path,
            std::path::PathBuf::from("/tmp/carnine-dev.sock")
        );
        assert_eq!(
            config
                .server
                .socket_permissions()
                .expect("overridden mode should parse"),
            0o660
        );
        assert_eq!(
            config.server.tcp_address.as_deref(),
            Some("127.0.0.1:50051")
        );
    }

    #[test]
    fn falls_back_to_root_and_media_folders_for_disk_metrics() {
        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        config.system.disk_paths.clear();
        let paths = config.disk_metric_paths();
        assert_eq!(paths.first(), Some(&std::path::PathBuf::from("/")));
        assert_eq!(paths.len(), 1 + config.media.folders.len());

        config.system.disk_paths = vec![std::path::PathBuf::from("/srv")];
        assert_eq!(
            config.disk_metric_paths(),
            vec![std::path::PathBuf::from("/srv")]
        );
    }

    #[test]
    fn bluetooth_is_off_by_default_and_its_example_matches() {
        let base = std::fs::read_to_string("../../resources/config/carnine.toml")
            .expect("repository config should be readable");
        let config: Config = toml::from_str(&base).expect("repository config parses");
        assert_eq!(config.bluetooth, super::BluetoothConfig::default());
        assert!(!config.bluetooth.enabled);
        config.validate().expect("the defaults are valid");

        let example: String = base
            .lines()
            .skip_while(|line| *line != "# [bluetooth]")
            .take_while(|line| line.starts_with('#'))
            .map(|line| line.trim_start_matches('#').trim_start().to_string() + "\n")
            .collect();
        assert!(example.starts_with("[bluetooth]"), "the example is there");
        let config: Config = toml::from_str(&format!("{base}\n{example}")).expect("example parses");
        assert_eq!(config.bluetooth, super::BluetoothConfig::default());
    }

    #[test]
    fn mqtt_is_off_by_default_and_its_example_matches() {
        let base = std::fs::read_to_string("../../resources/config/carnine.toml").unwrap();
        let config: Config = toml::from_str(&base).unwrap();
        assert!(config.mqtt.broker.is_none());
        assert!(!config.controls.iter().any(|control| control.chip == "mqtt"));

        let example: String = base
            .lines()
            .skip_while(|line| *line != "# [mqtt]")
            .take_while(|line| line.starts_with('#'))
            .map(|line| line.trim_start_matches('#').trim_start().to_string() + "\n")
            .collect();
        assert!(example.starts_with("[mqtt]"), "the example is there");
        let config: Config = toml::from_str(&format!("{base}\n{example}")).expect("example parses");
        config.validate().unwrap();
        assert_eq!(
            config.mqtt.broker.as_deref(),
            Some("mqtt://192.168.2.47:1883")
        );
        assert!(config.mqtt.publish_controls);
        let discovered = &config.controls[config.controls.len() - 2];
        assert_eq!(
            discovered.discovery_id.as_deref(),
            Some("example_outdoor_light")
        );
        crate::controls::Control::from_config(discovered).expect("the discovery example is valid");
        let control = config.controls.last().expect("the example control");
        assert_eq!(control.chip, "mqtt");
        assert_eq!(control.state_topic.as_deref(), Some("stat/markise/POWER"));
        crate::controls::Control::from_config(control).expect("the example control is valid");
    }

    #[test]
    fn mqtt_settings_are_checked() {
        let base = std::fs::read_to_string("../../resources/config/carnine.toml").unwrap();
        let with = |section: &str| -> Config {
            toml::from_str(&format!("{base}\n[mqtt]\n{section}\n")).expect("parses")
        };
        with("broker = \"broker.local\"\nclient_id = \"jeep\"\nusername = \"car\"\npassword = \"x\"\nkeep_alive_seconds = 5")
            .validate()
            .unwrap();
        with("username = \"car\"").validate().unwrap();
        let published = with(
            "publish_controls = true\nbase_topic = \"womo/carnine\"\ndiscovery_prefix = \"ha\"",
        );
        published.validate().unwrap();
        assert!(published.mqtt.publish_controls);
        assert!(!with("").mqtt.publish_controls, "off unless given");
        for (broken, says) in [
            ("base_topic = \"\"", "base_topic"),
            ("base_topic = \"carnine/\"", "base_topic"),
            ("base_topic = \"/carnine\"", "base_topic"),
            ("base_topic = \"car//nine\"", "base_topic"),
            ("base_topic = \"carnine/+\"", "base_topic"),
            ("discovery_prefix = \"home#\"", "discovery_prefix"),
            ("broker = \"mqtts://broker\"", "only mqtt://"),
            ("broker = \"broker:99999\"", "not 1-65535"),
            ("client_id = \"\"", "client_id"),
            ("client_id = \"mit leerzeichen\"", "client_id"),
            ("password = \"x\"", "needs mqtt.username"),
            ("keep_alive_seconds = 4", "keep_alive_seconds"),
            ("keep_alive_seconds = 3601", "keep_alive_seconds"),
        ] {
            let error = with(broken).validate().unwrap_err().to_string();
            assert!(error.contains(says), "{broken}: {error}");
        }
    }

    #[test]
    fn bluetooth_limits_are_checked() {
        let base = std::fs::read_to_string("../../resources/config/carnine.toml").unwrap();
        let with = |section: &str| -> Config {
            toml::from_str(&format!("{base}\n[bluetooth]\n{section}\n")).expect("parses")
        };
        let config = with(
            "enabled = true\nname = \"Jeep\"\npairing_window_seconds = 30\nmax_paired_devices = 1",
        );
        assert!(config.bluetooth.enabled);
        assert_eq!(config.bluetooth.name, "Jeep");
        config.validate().unwrap();
        with("pairing_window_seconds = 600\nmax_paired_devices = 20")
            .validate()
            .unwrap();
        with("buffer_ms = 100\nphone_gain_db = -20.0")
            .validate()
            .unwrap();
        with("buffer_ms = 1500\nphone_gain_db = 20\na2dp = false")
            .validate()
            .unwrap();
        for broken in [
            "name = \"\"",
            "name = \"   \"",
            "pairing_window_seconds = 29",
            "pairing_window_seconds = 601",
            "max_paired_devices = 0",
            "max_paired_devices = 21",
            "buffer_ms = 99",
            "buffer_ms = 1501",
            "phone_gain_db = -20.5",
            "phone_gain_db = 20.5",
            "phone_gain_db = nan",
        ] {
            assert!(with(broken).validate().is_err(), "{broken}");
        }
        let long = format!("name = \"{}\"", "x".repeat(249));
        assert!(with(&long).validate().is_err());
        with(&format!("name = \"{}\"", "x".repeat(248)))
            .validate()
            .unwrap();
    }

    #[test]
    fn the_voice_defaults_and_its_example_match() {
        let base = std::fs::read_to_string("../../resources/config/carnine.toml")
            .expect("repository config should be readable");
        let config: Config = toml::from_str(&base).expect("repository config parses");
        assert_eq!(config.voice.voice, "thorsten-medium");
        assert_eq!(config.voice.cpu, Some(3));
        assert!(config.voice.enabled);

        // The commented example, switched on, gives the same values.
        let example: String = base
            .lines()
            .skip_while(|line| *line != "# [voice]")
            .take_while(|line| line.starts_with('#'))
            .map(|line| line.trim_start_matches('#').trim_start().to_string() + "\n")
            .collect();
        let config: Config = toml::from_str(&format!("{base}\n{example}")).expect("example parses");
        let defaults = super::VoiceConfig::default();
        assert_eq!(config.voice.voice, defaults.voice);
        assert_eq!(config.voice.voices_dir, defaults.voices_dir);
        assert_eq!(config.voice.library_dir, defaults.library_dir);
        assert_eq!(config.voice.cache_dir, defaults.cache_dir);
        assert_eq!(
            config.voice.music_under_percent,
            defaults.music_under_percent
        );
        assert_eq!(config.voice.fixed_texts, defaults.fixed_texts);

        let config: Config = toml::from_str(&format!(
            "{base}\n[voice]\nvoice = \"thorsten-low\"\ncpu = 2\n"
        ))
        .expect("a voice section parses");
        assert_eq!(config.voice.voice, "thorsten-low");
        assert_eq!(config.voice.cpu, Some(2));
        assert_eq!(
            config.voice.volume_percent, 100,
            "the rest keeps its default"
        );
    }

    #[test]
    fn the_fixed_texts_default_to_the_rerouting_and_test_sentences() {
        let base = std::fs::read_to_string("../../resources/config/carnine.toml")
            .expect("repository config should be readable");
        let config: Config = toml::from_str(&base).expect("repository config parses");
        assert_eq!(
            config.voice.fixed_texts,
            [
                "Die Route wird neu berechnet.",
                "In 300 Metern rechts abbiegen."
            ]
        );

        let config: Config = toml::from_str(&format!(
            "{base}\n[voice]\nfixed_texts = [\"Sie haben Ihr Ziel erreicht.\", \"Achtung.\"]\n"
        ))
        .expect("an own list parses");
        assert_eq!(
            config.voice.fixed_texts,
            ["Sie haben Ihr Ziel erreicht.", "Achtung."]
        );

        let config: Config = toml::from_str(&format!("{base}\n[voice]\nfixed_texts = []\n"))
            .expect("an empty list parses");
        assert!(config.voice.fixed_texts.is_empty());
    }

    #[test]
    fn the_test_sentence_matches_the_options_word_for_word() {
        // The cache finds a sentence only by its exact text (#170).
        let options = std::fs::read_to_string(
            "../frontend/lib/features/settings/presentation/announcement_settings_controller.dart",
        )
        .expect("frontend options controller should be readable");
        assert!(
            options.contains(&format!("testSentence = '{TEST_TEXT}';")),
            "TEST_TEXT must match AnnouncementSettingsController.testSentence"
        );
    }

    #[test]
    fn reads_the_display_backlight_and_pwm_controls() {
        let base = std::fs::read_to_string("../../resources/config/carnine.toml")
            .expect("repository config should be readable");
        let config: Config = toml::from_str(&base).expect("repository config parses");
        assert!(config.display.backlight_control().is_none());

        let config: Config = toml::from_str(&format!(
            "{base}\n[display.backlight]\nchannel = 1\n\n\
             [[controls]]\nid = \"case_fan\"\nname = \"Lüfter\"\ntype = \"slider\"\n\
             chip = \"pwm\"\nchannel = 0\nmin_level = 30\nkick_ms = 800\n"
        ))
        .expect("a backlight and a PWM control parse");
        let backlight = config.display.backlight_control().unwrap();
        assert_eq!(backlight.id, super::BACKLIGHT_ID);
        assert!(backlight.backlight);
        assert_eq!(backlight.channel, Some(1));
        assert_eq!(backlight.frequency, Some(1000));
        assert_eq!(backlight.min_level, Some(10));
        let fan = config.controls.last().unwrap();
        assert_eq!(
            (fan.channel, fan.min_level, fan.kick_ms),
            (Some(0), Some(30), Some(800))
        );
        assert!(
            !fan.backlight,
            "only [display.backlight] makes the backlight"
        );
    }

    #[test]
    fn accepts_a_configuration_without_a_system_section() {
        let config: Config = toml::from_str(
            &std::fs::read_to_string("../../resources/config/carnine.toml")
                .expect("repository config should be readable")
                .replace("[system]", "[unused_section]"),
        )
        .expect("a config without [system] must stay valid");
        assert_eq!(config.system.metrics_interval_seconds, 30);
        assert_eq!(config.system.cpu_temperature_warn_celsius, 75.0);
        assert_eq!(config.system.cpu_temperature_clear_celsius, 70.0);
        assert_eq!(config.system.warm_metrics_interval_seconds, 5);
    }

    #[test]
    fn rejects_a_clear_threshold_at_or_above_the_warn_threshold() {
        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        assert!(config.validate().is_ok());

        config.system.cpu_temperature_clear_celsius = config.system.cpu_temperature_warn_celsius;
        assert!(config.validate().is_err());

        config.system.cpu_temperature_clear_celsius = f64::NAN;
        assert!(config.validate().is_err());

        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        config.system.warm_metrics_interval_seconds = 0;
        assert!(config.validate().is_err());
    }

    #[test]
    fn keeps_the_old_volume_state_path_when_the_key_is_missing() {
        let content = std::fs::read_to_string("../../resources/config/carnine.toml")
            .expect("repository config should be readable");
        let without_key: String = content
            .lines()
            .filter(|line| !line.starts_with("volume_state_path"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_ne!(without_key, content);
        let config: Config =
            toml::from_str(&without_key).expect("a config without the key must stay valid");
        assert_eq!(
            config.audio.volume_state_path,
            std::path::PathBuf::from("/var/lib/carnine/audio-volume")
        );
    }

    // #355: a typo here passed the start and failed every restore of a
    // resume state later, in a restart loop. Refusing it at the start would
    // be a restart loop too (until the supply's watchdog cuts the Pi), so an
    // unknown value starts with restore_paused (Michael, 2026-12-18).
    #[test]
    fn an_unknown_resume_mode_falls_back_to_restore_paused() {
        for (mode, used) in [
            ("restore_paused", "restore_paused"),
            ("auto-play", "auto-play"),
            ("start-last-title", "start-last-title"),
            ("autoplay", "restore_paused"),
            ("restore-paused", "restore_paused"),
            ("", "restore_paused"),
        ] {
            let (mut config, _) =
                Config::load_with_env(|_| None).expect("repository config should load");
            config.media.resume_mode = mode.to_string();
            config
                .validate()
                .unwrap_or_else(|error| panic!("{mode:?} must not stop the start: {error:#}"));
            assert_eq!(config.media.effective_resume_mode(), used, "{mode:?}");
        }
    }

    #[test]
    fn rejects_invalid_runtime_values() {
        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");

        config.server.socket_path = std::path::PathBuf::new();
        assert!(config.validate().is_err());

        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        config.server.tcp_address = Some("not-an-address".to_string());
        assert!(config.validate().is_err());

        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        config.logging.level = "not a filter".to_string();
        assert!(config.validate().is_err());

        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        config.system.metrics_interval_seconds = 0;
        assert!(config.validate().is_err());

        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        config.audio.volume_state_path = std::path::PathBuf::new();
        assert!(config.validate().is_err());

        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        for (channels, valid) in [
            (1, false),
            (2, true),
            (3, false),
            (4, true),
            (6, true),
            (8, false),
        ] {
            config.audio.channels = Some(channels);
            assert_eq!(
                config.validate().is_ok(),
                valid,
                "audio.channels = {channels}"
            );
        }
        config.audio.channels = Some(4);
        for (rear, valid) in [(0, true), (50, true), (100, true), (101, false)] {
            config.audio.rear_percent = Some(rear);
            assert_eq!(
                config.validate().is_ok(),
                valid,
                "audio.rear_percent = {rear}"
            );
        }
        config.audio.rear_percent = None;
        assert_eq!(config.audio.rear_level(), 1.0);
        config.audio.rear_percent = Some(30);
        assert!((config.audio.rear_level() - 0.3).abs() < 1e-6);

        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        config.server.socket_mode = Some("not-a-mode".to_string());
        assert!(config.validate().is_err());

        // World access would defeat the point of a filesystem-guarded socket.
        config.server.socket_mode = Some("0666".to_string());
        assert!(config.validate().is_err());

        config.server.socket_mode = Some("0660".to_string());
        assert!(config.validate().is_ok());
        assert_eq!(
            config
                .server
                .socket_permissions()
                .expect("0660 should parse"),
            0o660
        );
    }

    #[test]
    fn navigation_defaults_to_no_source_and_checks_source_paths() {
        use super::PositionSourceSetting;

        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        assert_eq!(
            config.navigation.position_source,
            PositionSourceSetting::None
        );
        assert_eq!(config.navigation.valhalla_url, "http://127.0.0.1:8002");
        assert!(config.navigation.replay_loop);

        config.navigation.position_source = PositionSourceSetting::Replay;
        assert!(config.validate().is_err());
        config.navigation.replay_file =
            Some(std::path::PathBuf::from("/var/lib/carnine/tour.nmea"));
        assert!(config.validate().is_ok());

        config.navigation.position_source = PositionSourceSetting::Serial;
        assert!(config.validate().is_err());
        config.navigation.serial_device = Some(std::path::PathBuf::from("/dev/gps"));
        assert!(config.validate().is_ok());

        assert_eq!(config.navigation.serial_baud, 4800);
        config.navigation.serial_baud = 9600;
        assert!(config.validate().is_ok());
        config.navigation.serial_baud = 4801;
        assert!(config.validate().is_err());
        config.navigation.serial_baud = 4800;

        config.navigation.valhalla_url = "https://example.org".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn power_supply_is_off_by_default_and_checks_its_line() {
        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        assert!(!config.power_supply.enabled);
        assert_eq!(
            config.power_supply.device,
            std::path::PathBuf::from("/dev/powersupply")
        );
        assert_eq!(config.power_supply.baud, 38400);

        config.power_supply.enabled = true;
        assert!(config.validate().is_ok());
        config.power_supply.baud = 38401;
        assert!(config.validate().is_err());
        config.power_supply.baud = 38400;
        config.power_supply.device = std::path::PathBuf::new();
        assert!(config.validate().is_err());
    }

    #[test]
    fn the_audio_output_is_the_default_unless_a_card_is_named() {
        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        assert_eq!(config.audio.output_card, None);
        assert_eq!(config.audio.mixer_control, None);
        config.audio.output_card = Some("Headphones".to_string());
        config.audio.mixer_control = Some("Speaker".to_string());
        assert!(config.validate().is_ok());
        for bad in ["", "hw:2", "default:CARD=x", "two words"] {
            config.audio.output_card = Some(bad.to_string());
            let error = config.validate().unwrap_err().to_string();
            assert!(error.contains("audio.output_card"), "{bad}: {error}");
        }
        config.audio.output_card = None;
        for bad in ["", "PCM,0", "a'b"] {
            config.audio.mixer_control = Some(bad.to_string());
            assert!(config.validate().is_err(), "{bad}");
        }
        let section: super::AudioConfig =
            toml::from_str("output_card = \"vc4hdmi1\"").expect("drop-in should parse");
        assert_eq!(section.output_card.as_deref(), Some("vc4hdmi1"));
    }

    #[test]
    fn updates_are_off_by_default_and_the_section_is_checked() {
        use super::UpdateConfig;
        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        assert!(!config.update.enabled);
        assert!(config.update.source.starts_with("https://api.github.com/"));
        assert!(config.validate().is_ok());

        config.update.source = "ftp://example.invalid/latest".to_owned();
        assert!(config.validate().is_err());
        config.update.source = "http://192.168.2.10:8080/latest".to_owned();
        assert!(config.validate().is_ok());
        config.update.keep_versions = 0;
        assert!(config.validate().is_err());

        let section: UpdateConfig = toml::from_str("enabled = true\nkeep_versions = 3").unwrap();
        assert!(section.enabled);
        assert_eq!(section.keep_versions, 3);
        assert_eq!(section.cache_dir, UpdateConfig::default().cache_dir);
    }

    #[test]
    fn the_reverse_gear_is_off_by_default_and_checks_its_source() {
        use super::{GpioBias, ReverseGearConfig, ReverseGearSource};
        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        assert_eq!(config.reverse_gear, ReverseGearConfig::default());
        assert_eq!(config.reverse_gear.source, ReverseGearSource::None);
        assert!(config.validate().is_ok());

        config.reverse_gear.source = ReverseGearSource::Demo;
        assert!(config.validate().is_ok());

        // GPIO needs the line: the pin depends on the wiring.
        config.reverse_gear.source = ReverseGearSource::Gpio;
        let error = config.validate().unwrap_err().to_string();
        assert!(error.contains("gpio_line"), "{error}");
        config.reverse_gear.gpio_line = Some(26);
        assert!(config.validate().is_ok());
        config.reverse_gear.gpio_chip = std::path::PathBuf::new();
        assert!(config.validate().is_err());
        config.reverse_gear.gpio_chip = std::path::PathBuf::from("/dev/gpiochip0");

        config.reverse_gear.debounce_ms = 1000;
        assert!(config.validate().is_ok());
        config.reverse_gear.debounce_ms = 1001;
        assert!(config.validate().is_err());
        config.reverse_gear.debounce_ms = 0;
        assert!(config.validate().is_ok());

        // CAN needs the message: id, byte, mask and value depend on the car.
        config.reverse_gear.source = ReverseGearSource::Can;
        let error = config.validate().unwrap_err().to_string();
        assert!(error.contains("can_id"), "{error}");

        let section: ReverseGearConfig = toml::from_str(
            "source = \"gpio\"\ngpio_line = 26\nbias = \"pull_down\"\nactive_low = false",
        )
        .expect("drop-in should parse");
        assert_eq!(section.source, ReverseGearSource::Gpio);
        assert_eq!(section.gpio_line, Some(26));
        assert_eq!(section.bias, GpioBias::PullDown);
        assert!(!section.active_low);
        assert_eq!(section.debounce_ms, 50);
        assert_eq!(
            section.gpio_chip,
            std::path::PathBuf::from("/dev/gpiochip0")
        );
        for broken in ["source = \"relay\"", "bias = \"up\"", "gpio_line = -1"] {
            assert!(
                toml::from_str::<ReverseGearConfig>(broken).is_err(),
                "{broken}"
            );
        }
        let none: ReverseGearConfig =
            toml::from_str("bias = \"none\"").expect("drop-in should parse");
        assert_eq!(none.bias, GpioBias::None);
    }

    #[test]
    fn the_can_source_checks_every_value_it_needs() {
        use super::{ReverseGearConfig, ReverseGearSource};
        // Made-up message: id 0x123, bit 0 of byte 2.
        let valid = ReverseGearConfig {
            source: ReverseGearSource::Can,
            can_id: Some(0x123),
            can_byte: Some(2),
            can_mask: Some(0x01),
            can_value: Some(0x01),
            ..ReverseGearConfig::default()
        };
        assert!(valid.validate().is_ok());
        assert_eq!(valid.can_interface, "can0");
        assert_eq!(valid.timeout_ms, 500);

        let fails = |change: &dyn Fn(&mut ReverseGearConfig), needle: &str| {
            let mut config = valid.clone();
            change(&mut config);
            let error = config.validate().expect_err(needle).to_string();
            assert!(error.contains(needle), "{needle}: {error}");
        };
        fails(&|c| c.can_id = None, "can_id");
        fails(&|c| c.can_id = Some(0x800), "too large");
        fails(&|c| c.can_byte = None, "can_byte");
        fails(&|c| c.can_byte = Some(8), "between 0 and 7");
        fails(&|c| c.can_mask = None, "can_mask");
        fails(&|c| c.can_mask = Some(0), "can_mask");
        fails(&|c| c.can_value = None, "can_value");
        fails(&|c| c.can_value = Some(0x02), "outside can_mask");
        fails(&|c| c.can_interface = String::new(), "can_interface");
        fails(&|c| c.can_interface = "can0 ".to_string(), "can_interface");
        fails(
            &|c| c.can_interface = "a-very-long-name0".to_string(),
            "can_interface",
        );
        fails(&|c| c.timeout_ms = 49, "timeout_ms");
        fails(&|c| c.timeout_ms = 10_001, "timeout_ms");

        // 29 bits only with can_extended; the value 0 with a mask is "bit clear".
        let mut config = valid.clone();
        config.can_id = Some(0x1FFF_FFFF);
        assert!(config.validate().is_err());
        config.can_extended = true;
        assert!(config.validate().is_ok());
        config.can_id = Some(0x2000_0000);
        assert!(config.validate().is_err());
        let mut config = valid.clone();
        config.can_value = Some(0);
        config.timeout_ms = 50;
        assert!(config.validate().is_ok());
        config.timeout_ms = 10_000;
        assert!(config.validate().is_ok());

        // Hex literals as a drop-in writes them.
        let section: ReverseGearConfig = toml::from_str(
            "source = \"can\"\ncan_interface = \"vcan0\"\ncan_id = 0x123\ncan_byte = 2\n\
             can_mask = 0x0C\ncan_value = 0x04\ntimeout_ms = 1000",
        )
        .expect("drop-in should parse");
        assert_eq!(section.source, ReverseGearSource::Can);
        assert_eq!(section.can_interface, "vcan0");
        assert_eq!(section.can_id, Some(0x123));
        assert_eq!(section.can_mask, Some(0x0C));
        assert_eq!(section.can_value, Some(0x04));
        assert_eq!(section.timeout_ms, 1000);
        assert!(!section.can_extended);
        assert!(section.validate().is_ok());
    }

    #[test]
    fn a_power_supply_drop_in_without_the_key_shuts_down_on_poweroff() {
        // carnine-pc's 20-power-supply.toml only says `enabled = true`.
        let section: super::PowerSupplyConfig =
            toml::from_str("enabled = true").expect("drop-in should parse");
        assert!(section.shutdown_on_poweroff);
        assert!(super::PowerSupplyConfig::default().shutdown_on_poweroff);

        let bench: super::PowerSupplyConfig =
            toml::from_str("enabled = true\nshutdown_on_poweroff = false")
                .expect("drop-in should parse");
        assert!(!bench.shutdown_on_poweroff);
    }

    #[test]
    fn the_amplifier_relay_is_switched_unless_turned_off() {
        let section: super::PowerSupplyConfig =
            toml::from_str("enabled = true").expect("drop-in should parse");
        assert!(section.amplifier_relay);
        assert!(super::PowerSupplyConfig::default().amplifier_relay);

        let other_use: super::PowerSupplyConfig =
            toml::from_str("enabled = true\namplifier_relay = false")
                .expect("drop-in should parse");
        assert!(!other_use.amplifier_relay);
    }

    #[test]
    fn camera_defaults_to_ntsc_on_video0_and_checks_its_values() {
        let (mut config, _) =
            Config::load_with_env(|_| None).expect("repository config should load");
        assert_eq!(config.camera.device, "/dev/video0");
        assert_eq!(config.camera.norm, super::CameraNormSetting::Ntsc);
        assert_eq!(config.camera.input, 0);
        assert_eq!(config.camera.width, 360);

        config.camera.width = 720;
        assert!(config.validate().is_ok());
        config.camera.width = 640;
        assert!(config.validate().is_err());
        config.camera.width = 360;

        config.camera.device = "/dev/v4l/by-id/usb-grabber-video-index0".to_string();
        config.camera.input = super::MAX_CAMERA_INPUT;
        assert!(config.validate().is_ok());
        config.camera.input = super::MAX_CAMERA_INPUT + 1;
        assert!(config.validate().is_err());
        config.camera.input = 0;
        for device in [
            "/dev/sda",
            "/dev/video",
            "/dev/videoX",
            "/dev/v4l/",
            "/dev/v4l/../sda",
        ] {
            config.camera.device = device.to_string();
            assert!(config.validate().is_err(), "{device}");
        }
    }

    #[test]
    fn a_camera_drop_in_sets_the_norm() {
        let path = configuration_in("camera");
        write_drop_in(
            &path,
            "30-camera.toml",
            "[camera]\nnorm = \"pal\"\ninput = 4\n",
        );

        let config = load_from(&path).expect("config with a camera drop-in should load");
        assert_eq!(config.camera.norm, super::CameraNormSetting::Pal);
        assert_eq!(config.camera.input, 4);
        assert_eq!(config.camera.device, "/dev/video0", "default kept");

        write_drop_in(&path, "30-camera.toml", "[camera]\nnorm = \"secam\"\n");
        let config = load_from(&path).expect("starts without it (#410)");
        assert_eq!(
            left_out_names(&config),
            ["30-camera.toml"],
            "unknown norm refused"
        );
        assert_eq!(config.camera.norm, super::CameraNormSetting::default());
    }

    #[test]
    fn a_configuration_with_the_old_navigation_interrupt_still_loads() {
        // Removed 2026-10-10: it was never evaluated (the music goes down to
        // [voice] music_under_percent), but devices and images up to 0.15.0
        // still carry it.
        let path = configuration_in("navigation-interrupt");
        write_drop_in(
            &path,
            "50-audio.toml",
            "[audio]\nnavigation_interrupt = \"pause_music\"\n",
        );

        let config = load_from(&path).expect("config with the old key should load");
        assert_eq!(
            config.audio.volume_state_path,
            std::path::PathBuf::from("/var/lib/carnine/audio-volume")
        );
    }

    /// A copy of the repository configuration in its own directory, so a test
    /// can put drop-ins beside it.
    fn configuration_in(name: &str) -> std::path::PathBuf {
        let directory =
            std::env::temp_dir().join(format!("carnine-drop-in-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("test directory should be created");
        let path = directory.join("config.toml");
        std::fs::copy("../../resources/config/carnine.toml", &path)
            .expect("repository config should be copied");
        path
    }

    fn write_drop_in(path: &std::path::Path, name: &str, content: &str) {
        let directory = path.with_extension("d");
        std::fs::create_dir_all(&directory).expect("drop-in directory should be created");
        std::fs::write(directory.join(name), content).expect("drop-in should be written");
    }

    fn load_from(path: &std::path::Path) -> anyhow::Result<Config> {
        let path = path.as_os_str().to_owned();
        Config::load_with_env(|key| (key == "CARNINE_CONFIG").then(|| path.clone()))
            .map(|(config, _)| config)
    }

    #[test]
    fn the_image_switches_updates_on_with_the_stock_source_and_keys() {
        // Every drop-in the image installs (resources/config/config.d).
        let path = configuration_in("image-update");
        let mut names: Vec<_> = std::fs::read_dir("../../resources/config/config.d")
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".toml"))
            .collect();
        names.sort();
        assert!(names.contains(&"30-update.toml".to_owned()), "{names:?}");
        for name in &names {
            let content =
                std::fs::read_to_string(format!("../../resources/config/config.d/{name}")).unwrap();
            write_drop_in(&path, name, &content);
        }
        let config = load_from(&path).expect("the image configuration should load");
        assert!(config.update.enabled);
        let stock = super::UpdateConfig::default();
        assert_eq!(config.update.source, stock.source);
        assert_eq!(config.update.keys_dir, stock.keys_dir);
        assert_eq!(config.update.cache_dir, stock.cache_dir);
    }

    #[test]
    fn the_trade_fair_drop_in_switches_to_its_tour_and_keeps_the_map_setup() {
        let path = configuration_in("messe");
        for (name, source) in [
            (
                "10-navigation.toml",
                "../../resources/config/config.d/10-navigation.toml",
            ),
            (
                "90-messe.toml",
                "../../resources/config/messe/90-messe.toml",
            ),
        ] {
            let content = std::fs::read_to_string(source).expect("shipped drop-in");
            write_drop_in(&path, name, &content);
        }

        let config = load_from(&path).expect("the trade fair setup should load");
        let navigation = &config.navigation;
        assert_eq!(
            navigation.position_source,
            super::PositionSourceSetting::Replay
        );
        assert_eq!(
            navigation.replay_file.as_deref(),
            Some(std::path::Path::new(
                "/var/lib/carnine/maps/messe-tour.nmea"
            ))
        );
        assert!(navigation.replay_loop);
        assert!(navigation.demo_mode);
        assert_eq!(
            navigation.replay_destination_name.as_deref(),
            Some("Montez")
        );
        assert_eq!(config.media.resume_mode, "auto-play");
        // The map setup still comes from 10-navigation.toml.
        assert_eq!(
            navigation.names_database.as_deref(),
            Some(std::path::Path::new(
                "/var/lib/carnine/maps/germany_names.db"
            ))
        );
        assert_eq!(navigation.valhalla_url, "http://127.0.0.1:8002");
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    #[test]
    fn without_the_trade_fair_drop_in_nothing_changes() {
        let path = configuration_in("ohne-messe");
        let content = std::fs::read_to_string("../../resources/config/config.d/10-navigation.toml")
            .expect("shipped drop-in");
        write_drop_in(&path, "10-navigation.toml", &content);
        let config = load_from(&path).expect("config should load");
        assert!(!config.navigation.demo_mode);
        assert_eq!(config.navigation.replay_destination_name, None);
        assert_eq!(config.media.resume_mode, "restore_paused");
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    #[test]
    fn a_drop_in_adds_a_section_and_changes_single_values() {
        let path = configuration_in("merge");
        write_drop_in(
            &path,
            "10-navigation.toml",
            "[navigation]\nposition_source = \"replay\"\nreplay_file = \"/var/lib/carnine/maps/tour.txt\"\nmap_region = \"hessen\"\n",
        );
        write_drop_in(&path, "20-logging.toml", "[logging]\nlevel = \"debug\"\n");

        let config = load_from(&path).expect("config with drop-ins should load");
        assert_eq!(
            config.navigation.position_source,
            super::PositionSourceSetting::Replay
        );
        assert_eq!(config.navigation.map_region, "hessen");
        assert_eq!(config.logging.level, "debug");
        // The rest of [logging] still comes from the main file.
        assert_eq!(
            config.logging.directory,
            std::path::PathBuf::from("/var/log/carnine")
        );
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    #[test]
    fn later_drop_ins_win_and_other_files_are_ignored() {
        let path = configuration_in("order");
        write_drop_in(&path, "20-late.toml", "[logging]\nlevel = \"warn\"\n");
        write_drop_in(&path, "10-early.toml", "[logging]\nlevel = \"debug\"\n");
        write_drop_in(
            &path,
            "30-left.toml.dpkg-old",
            "[logging]\nlevel = \"trace\"\n",
        );

        assert_eq!(
            Config::drop_in_files(&path)
                .expect("drop-ins should be listed")
                .iter()
                .map(|file| file.file_name().expect("file name").to_owned())
                .collect::<Vec<_>>(),
            vec!["10-early.toml", "20-late.toml"]
        );
        assert_eq!(
            load_from(&path).expect("config should load").logging.level,
            "warn"
        );
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    #[test]
    fn no_drop_in_directory_means_the_main_file_alone() {
        let path = configuration_in("none");
        assert!(Config::drop_in_files(&path)
            .expect("a missing directory is not an error")
            .is_empty());
        assert_eq!(
            load_from(&path).expect("config should load").logging.level,
            "info"
        );
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    #[test]
    fn a_broken_drop_in_names_itself_and_is_still_validated() {
        let path = configuration_in("broken");
        write_drop_in(&path, "10-broken.toml", "[navigation\n");
        // Left out since #410, with its name in the reason.
        let config = load_from(&path).expect("starts without it");
        assert_eq!(left_out_names(&config), ["10-broken.toml"]);
        let error = &config.left_out[0].error;
        assert!(error.contains("10-broken.toml"), "{error}");
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));

        let path = configuration_in("invalid");
        write_drop_in(
            &path,
            "10-navigation.toml",
            "[navigation]\nposition_source = \"replay\"\n",
        );
        let config = load_from(&path).expect("starts without it");
        let error = &config.left_out[0].error;
        assert!(error.contains("replay_file"), "{error}");
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    #[test]
    fn an_invalid_expert_page_file_is_left_out_and_never_locks_out() {
        // Valid with it: used, no error.
        let path = configuration_in("ui-valid");
        write_drop_in(&path, "99-ui.toml", "[logging]\nlevel = \"debug\"\n");
        let config = load_from(&path).expect("a valid 99-ui.toml applies");
        assert_eq!(config.logging.level, "debug");
        assert_eq!(config.ui_drop_in_error, None);
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));

        // Invalid with it, valid without: it is left out, the rest applies.
        for (name, content, expected) in [
            (
                "ui-invalid",
                "[reverse_gear]\nsource = \"gpio\"\n",
                "gpio_line",
            ),
            ("ui-broken", "[audio\n", "99-ui.toml"),
        ] {
            let path = configuration_in(name);
            write_drop_in(&path, "10-logging.toml", "[logging]\nlevel = \"warn\"\n");
            write_drop_in(&path, "99-ui.toml", content);
            let config = load_from(&path).expect("the backend starts without the page's file");
            assert_eq!(config.logging.level, "warn", "{name}");
            assert_eq!(
                config.reverse_gear.source,
                super::ReverseGearSource::None,
                "{name}"
            );
            let error = config.ui_drop_in_error.expect("says why it was left out");
            assert!(error.contains(expected), "{name}: {error}");
            let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
        }

        // Another drop-in invalid: since #410 that one is left out, not the
        // page's file, and the backend starts.
        let path = configuration_in("ui-other");
        write_drop_in(
            &path,
            "10-navigation.toml",
            "[navigation]\nposition_source = \"replay\"\n",
        );
        write_drop_in(&path, "99-ui.toml", "[audio]\nrear_percent = 50\n");
        let config = load_from(&path).expect("starts without the broken drop-in");
        assert_eq!(
            config.audio.rear_percent,
            Some(50),
            "the page's file applies"
        );
        assert_eq!(config.ui_drop_in_error, None);
        assert_eq!(left_out_names(&config), ["10-navigation.toml"]);
        assert!(config.left_out[0].error.contains("replay_file"));
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    fn left_out_names(config: &Config) -> Vec<String> {
        config
            .left_out
            .iter()
            .map(|left| {
                left.file
                    .file_name()
                    .expect("a file")
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }

    /// #410: a drop-in that makes the configuration invalid, or cannot be
    /// read, is left out; the backend starts with the rest and says why.
    #[test]
    fn a_broken_drop_in_is_left_out_and_the_rest_applies() {
        let path = configuration_in("left-out");
        write_drop_in(&path, "10-logging.toml", "[logging]\nlevel = \"warn\"\n");
        write_drop_in(&path, "20-gear.toml", "[reverse_gear]\nsource = \"gpio\"\n");
        write_drop_in(&path, "30-typo.toml", "[audio\n");
        write_drop_in(&path, "40-audio.toml", "[audio]\nrear_percent = 40\n");
        let config = load_from(&path).expect("starts without the broken files");
        assert_eq!(config.logging.level, "warn");
        assert_eq!(
            config.audio.rear_percent,
            Some(40),
            "later files still apply"
        );
        assert_eq!(config.reverse_gear.source, super::ReverseGearSource::None);
        assert_eq!(left_out_names(&config), ["20-gear.toml", "30-typo.toml"]);
        assert!(
            config.left_out[0].error.contains("gpio_line"),
            "{:?}",
            config.left_out
        );
        assert!(
            config.left_out[1].error.contains("30-typo.toml"),
            "{:?}",
            config.left_out
        );
        assert!(!config.safe_mode);
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    /// #410: a drop-in that is only valid together with a later one is kept
    /// when something else is left out.
    #[test]
    fn a_drop_in_that_needs_a_later_one_is_kept() {
        let path = configuration_in("needs-later");
        write_drop_in(
            &path,
            "10-navigation.toml",
            "[navigation]\nposition_source = \"replay\"\n",
        );
        write_drop_in(
            &path,
            "20-tour.toml",
            "[navigation]\nreplay_file = \"/tmp/tour.nmea\"\n",
        );
        write_drop_in(&path, "30-gear.toml", "[reverse_gear]\nsource = \"gpio\"\n");
        let config = load_from(&path).expect("starts");
        assert_eq!(
            config.navigation.position_source,
            super::PositionSourceSetting::Replay
        );
        assert_eq!(left_out_names(&config), ["30-gear.toml"]);
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    /// #410: config.toml itself unusable (syntax or values): the built-in
    /// defaults instead, the drop-ins over them, and it says so.
    #[test]
    fn a_broken_config_toml_runs_on_the_built_in_defaults() {
        let repository = std::fs::read_to_string("../../resources/config/carnine.toml").unwrap();
        let without_socket = repository.replace(
            "socket_path = \"/run/carnine/carnine.sock\"",
            "socket_path = \"\"",
        );
        assert_ne!(
            without_socket, repository,
            "the test changes the socket path"
        );
        for (name, content, expected) in [
            ("main-typo", "[server\n".to_owned(), "config.toml"),
            ("main-invalid", without_socket, "socket_path"),
        ] {
            let path = configuration_in(name);
            std::fs::write(&path, content).unwrap();
            write_drop_in(&path, "10-logging.toml", "[logging]\nlevel = \"warn\"\n");
            let config = load_from(&path).expect("starts on the built-in defaults");
            assert!(config.safe_mode, "{name}");
            assert_eq!(config.logging.level, "warn", "{name}: drop-ins still apply");
            assert_eq!(
                config.server.socket_path,
                std::path::PathBuf::from("/run/carnine/carnine.sock"),
                "{name}"
            );
            assert_eq!(left_out_names(&config), ["config.toml"], "{name}");
            assert!(
                config.left_out[0].error.contains(expected),
                "{name}: {:?}",
                config.left_out
            );
            let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
        }
    }

    /// #410: the expert page checks its values against what is active, so a
    /// broken other drop-in does not block saving there.
    #[test]
    fn the_expert_page_check_leaves_out_a_broken_other_drop_in() {
        let path = configuration_in("ui-check");
        write_drop_in(&path, "20-gear.toml", "[reverse_gear]\nsource = \"gpio\"\n");
        let mut ui = toml::Table::new();
        ui.insert(
            "logging".into(),
            toml::Value::Table(toml::toml! { level = "debug" }),
        );
        let config = Config::with_ui_drop_in(&path, &ui, |_| None).expect("checks the page alone");
        assert_eq!(config.logging.level, "debug");
        let _ = std::fs::remove_dir_all(path.parent().expect("test directory"));
    }

    #[test]
    fn parses_the_navigation_section() {
        let config: Config = toml::from_str(&format!(
            "{}\n[navigation]\nposition_source = \"replay\"\nreplay_file = \"/tmp/tour.nmea\"\nreplay_loop = false\nmap_region = \"hessen\"\n",
            std::fs::read_to_string("../../resources/config/carnine.toml")
                .expect("repository config should be readable")
        ))
        .expect("a navigation section must parse");
        assert_eq!(
            config.navigation.position_source,
            super::PositionSourceSetting::Replay
        );
        assert!(!config.navigation.replay_loop);
        assert_eq!(config.navigation.map_region, "hessen");
    }

    #[test]
    fn the_environment_moves_the_log_directory_and_the_database() {
        let (config, _) = Config::load_with_env(|key| match key {
            "CARNINE_LOG_DIRECTORY" => Some(OsString::from("/tmp/carnine-dev-logs")),
            "CARNINE_DATABASE_PATH" => Some(OsString::from("/tmp/carnine-dev.sqlite3")),
            _ => None,
        })
        .expect("overridden config should load");

        assert_eq!(
            config.logging.directory,
            std::path::PathBuf::from("/tmp/carnine-dev-logs")
        );
        assert_eq!(
            config.media.database_path,
            std::path::PathBuf::from("/tmp/carnine-dev.sqlite3")
        );
    }

    /// Socket mode and TCP address are text; bytes that are no UTF-8 are an
    /// error naming the variable, not a silent default.
    #[test]
    fn environment_values_that_are_not_utf8_are_refused() {
        use std::os::unix::ffi::OsStringExt;
        for variable in ["CARNINE_SOCKET_MODE", "CARNINE_TCP_ADDRESS"] {
            let error = Config::load_with_env(|key| {
                (key == variable).then(|| OsString::from_vec(vec![b'0', 0xff, b'6']))
            })
            .expect_err("no UTF-8, no configuration");

            assert!(
                error.to_string().contains(variable),
                "{variable}: {error:#}"
            );
        }
    }

    #[test]
    fn a_socket_mode_beyond_the_permission_bits_is_refused() {
        let server = super::ServerConfig {
            socket_path: std::path::PathBuf::from("/run/carnine/carnine.sock"),
            tcp_address: None,
            socket_mode: Some("1660".to_string()),
        };

        let error = server
            .socket_permissions()
            .expect_err("sticky bit is no permission");

        assert!(
            error.to_string().contains("outside the permission bits"),
            "{error}"
        );
    }

    #[test]
    fn an_empty_disk_path_is_refused() {
        let path = configuration_in("empty-disk-path");
        write_drop_in(
            &path,
            "50-disks.toml",
            "[system]\ndisk_paths = [\"/\", \"\"]\n",
        );

        let config = load_from(&path).expect("starts without it (#410)");

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        assert_eq!(left_out_names(&config), ["50-disks.toml"]);
        assert!(
            config.left_out[0]
                .error
                .contains("disk_paths contains an empty path"),
            "{:?}",
            config.left_out
        );
    }

    /// A `config.d` that is a file, not a directory, is an error: silently
    /// leaving out the drop-ins would start the device without its setup.
    #[test]
    fn a_drop_in_path_that_is_no_directory_is_an_error() {
        let path = configuration_in("drop-in-file");
        std::fs::write(path.with_extension("d"), "not a directory").unwrap();

        let error = Config::drop_in_files(&path).expect_err("config.d is a file");
        let loaded = load_from(&path);

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        assert!(
            error
                .to_string()
                .contains("failed to read configuration drop-ins"),
            "{error}"
        );
        assert!(loaded.is_err(), "the configuration does not load either");
    }

    #[test]
    fn a_missing_configuration_file_names_its_path() {
        let path = std::path::Path::new("/nonexistent/carnine/config.toml");

        let error = Config::layers(path).expect_err("no file, no layers");

        assert!(
            error
                .to_string()
                .contains("failed to read configuration /nonexistent/carnine/config.toml"),
            "{error}"
        );
    }
}
