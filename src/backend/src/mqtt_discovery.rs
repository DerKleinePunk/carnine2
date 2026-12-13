//! Our own controls at the broker (#134 B): what Home Assistant MQTT
//! discovery needs to know about them, where their state goes and how a
//! command for them reads. Only the names and payloads live here; the
//! connection (`crate::mqtt`) sends them and hands the commands to the
//! [`crate::controls::ControlHub`], the same way a touch on the page does.
//!
//! Per control `<base>/<id>/set` takes commands, `<base>/<id>/state` and
//! `<base>/<id>/availability` carry its state (retained); the device as a
//! whole is `<base>/availability`, which the broker turns "offline" through
//! the last will when the backend goes away without saying so.

use serde_json::json;

use crate::config::MqttConfig;
use crate::controls::{Control, Kind, Value, LEVEL_MAX, LEVEL_MIN};

pub const ONLINE: &str = "online";
pub const OFFLINE: &str = "offline";
const ON: &str = "ON";
const OFF: &str = "OFF";
const DEFAULT_DISCOVERY_PREFIX: &str = "homeassistant";

/// The client id as a topic level and discovery node id: lower case
/// a-z, 0-9 and `_`, everything else as `_`.
pub fn node_id(client_id: &str) -> String {
    let node: String = client_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if node.is_empty() {
        "carnine".to_owned()
    } else {
        node
    }
}

/// Whether a control goes to the broker: not the hidden ones (backlight),
/// not those that already are someone else's device at the broker, and
/// only with an id that works as a topic level and discovery object id.
pub fn announced(control: &Control) -> bool {
    !control.hidden && !control.binding.is_mqtt() && usable_id(&control.id)
}

/// An id discovery accepts as object id: a-z, A-Z, 0-9, `_` and `-`.
pub fn usable_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The topics and payloads of our controls for one broker connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcer {
    base: String,
    discovery_prefix: String,
    node: String,
    version: String,
}

impl Announcer {
    pub fn new(config: &MqttConfig, client_id: &str, version: &str) -> Self {
        let node = node_id(client_id);
        Self {
            base: config
                .base_topic
                .clone()
                .unwrap_or_else(|| format!("carnine/{node}")),
            discovery_prefix: config
                .discovery_prefix
                .clone()
                .unwrap_or_else(|| DEFAULT_DISCOVERY_PREFIX.to_owned()),
            node,
            version: version.to_owned(),
        }
    }

    /// The device's own availability, also the last will.
    pub fn device_availability(&self) -> String {
        format!("{}/availability", self.base)
    }

    pub fn command_topic(&self, id: &str) -> String {
        format!("{}/{id}/set", self.base)
    }

    pub fn state_topic(&self, id: &str) -> String {
        format!("{}/{id}/state", self.base)
    }

    pub fn availability_topic(&self, id: &str) -> String {
        format!("{}/{id}/availability", self.base)
    }

    /// Where the discovery config of `control` goes (retained).
    pub fn config_topic(&self, control: &Control) -> String {
        let component = match control.kind {
            Kind::Switch => "switch",
            Kind::Slider => "number",
        };
        format!(
            "{}/{component}/{}/{}/config",
            self.discovery_prefix, self.node, control.id
        )
    }

    /// The discovery config of `control`: a switch with ON/OFF, a slider a
    /// number 0-100 in steps of 1. Available only while both the device and
    /// the control say so.
    pub fn config_payload(&self, control: &Control) -> String {
        let id = &control.id;
        let mut config = json!({
            "name": control.name,
            "unique_id": format!("{}_{id}", self.node),
            "object_id": format!("{}_{id}", self.node),
            "command_topic": self.command_topic(id),
            "state_topic": self.state_topic(id),
            "availability": [
                {"topic": self.device_availability()},
                {"topic": self.availability_topic(id)},
            ],
            "availability_mode": "all",
            "payload_available": ONLINE,
            "payload_not_available": OFFLINE,
            "qos": 1,
            "device": {
                "identifiers": [self.node],
                "name": "CarNine",
                "manufacturer": "CarNine",
                "model": "CarNine",
                "sw_version": self.version,
            },
            "origin": {"name": "CarNine", "sw": self.version, "url": "https://www.carnine.de"},
        });
        let fields = config.as_object_mut().expect("an object");
        match control.kind {
            Kind::Switch => {
                fields.insert("payload_on".into(), ON.into());
                fields.insert("payload_off".into(), OFF.into());
                fields.insert("state_on".into(), ON.into());
                fields.insert("state_off".into(), OFF.into());
            }
            Kind::Slider => {
                fields.insert("min".into(), LEVEL_MIN.into());
                fields.insert("max".into(), LEVEL_MAX.into());
                fields.insert("step".into(), 1.into());
                fields.insert("mode".into(), "slider".into());
                fields.insert("unit_of_measurement".into(), "%".into());
            }
        }
        config.to_string()
    }

    /// The control a command topic belongs to, if it is one of ours.
    pub fn command_for<'a>(&self, topic: &str, controls: &'a [Control]) -> Option<&'a Control> {
        let id = topic
            .strip_prefix(self.base.as_str())?
            .strip_prefix('/')?
            .strip_suffix("/set")?;
        controls
            .iter()
            .find(|control| control.id == id && announced(control))
    }
}

/// What a state topic carries: ON/OFF for a switch, the level for a slider.
pub fn state_payload(value: Value) -> String {
    match value {
        Value::On(true) => ON.to_owned(),
        Value::On(false) => OFF.to_owned(),
        Value::Level(level) => level.to_string(),
    }
}

pub fn availability_payload(available: bool) -> &'static str {
    if available {
        ONLINE
    } else {
        OFFLINE
    }
}

/// Reads a command for `kind`: a switch takes ON/OFF (also 1/0, true/false,
/// case ignored), a slider a number 0-100 (rounded; Home Assistant may send
/// "42.0"). Anything else, and a number out of range, is `None`.
pub fn command_value(kind: Kind, payload: &[u8]) -> Option<Value> {
    let payload = std::str::from_utf8(payload).ok()?.trim();
    match kind {
        Kind::Switch => match payload.to_ascii_lowercase().as_str() {
            "on" | "1" | "true" => Some(Value::On(true)),
            "off" | "0" | "false" => Some(Value::On(false)),
            _ => None,
        },
        Kind::Slider => payload
            .parse::<f64>()
            .ok()
            .filter(|level| level.is_finite())
            .map(f64::round)
            .filter(|level| (f64::from(LEVEL_MIN)..=f64::from(LEVEL_MAX)).contains(level))
            .map(|level| Value::Level(level as u32)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ControlConfig;

    fn control(id: &str, kind: &str, chip: &str) -> Control {
        let entry: ControlConfig = toml::from_str(&format!(
            "id = \"{id}\"\nname = \"Name {id}\"\ntype = \"{kind}\"\nchip = \"{chip}\"\npin = 1\ntopic = \"x/y\"\n"
        ))
        .unwrap();
        Control::from_config(&entry).unwrap()
    }

    fn announcer(config: &str) -> Announcer {
        let config: MqttConfig = toml::from_str(config).unwrap();
        Announcer::new(&config, "carnine-Jeep.pi", "0.24.0")
    }

    #[test]
    fn node_ids_are_plain_lower_case() {
        assert_eq!(node_id("carnine-Jeep.pi"), "carnine_jeep_pi");
        assert_eq!(node_id("abc_9"), "abc_9");
        assert_eq!(node_id(""), "carnine");
    }

    #[test]
    fn topics_sit_under_the_base_topic() {
        let default = announcer("");
        assert_eq!(
            default.device_availability(),
            "carnine/carnine_jeep_pi/availability"
        );
        assert_eq!(
            default.command_topic("licht"),
            "carnine/carnine_jeep_pi/licht/set"
        );
        assert_eq!(
            default.state_topic("licht"),
            "carnine/carnine_jeep_pi/licht/state"
        );
        assert_eq!(
            default.availability_topic("licht"),
            "carnine/carnine_jeep_pi/licht/availability"
        );
        let own = announcer("base_topic = \"womo/car\"\ndiscovery_prefix = \"ha\"");
        assert_eq!(own.command_topic("licht"), "womo/car/licht/set");
        assert_eq!(
            own.config_topic(&control("licht", "switch", "demo")),
            "ha/switch/carnine_jeep_pi/licht/config"
        );
        assert_eq!(
            default.config_topic(&control("fan", "slider", "demo")),
            "homeassistant/number/carnine_jeep_pi/fan/config"
        );
    }

    #[test]
    fn only_our_own_visible_controls_with_plain_ids_are_announced() {
        assert!(announced(&control("relay_1", "switch", "mcp23017")));
        assert!(announced(&control("fan-2", "slider", "demo")));
        assert!(
            !announced(&control("awning", "switch", "mqtt")),
            "someone else's"
        );
        let discovered: ControlConfig = toml::from_str(
            "id = \"aussen\"\nname = \"A\"\ntype = \"switch\"\nchip = \"mqtt\"\ndiscovery_id = \"x\"\n",
        )
        .unwrap();
        assert!(
            !announced(&Control::from_config(&discovered).unwrap()),
            "a discovered device is someone else's too"
        );
        assert!(!announced(&control("mit leer", "switch", "demo")));
        assert!(!announced(&control("a/b", "switch", "demo")));
        let mut hidden = control("backlight", "slider", "demo");
        hidden.hidden = true;
        assert!(!announced(&hidden));
    }

    #[test]
    fn a_switch_is_announced_with_on_off_and_both_availabilities() {
        let announcer = announcer("");
        let config: serde_json::Value =
            serde_json::from_str(&announcer.config_payload(&control("licht", "switch", "demo")))
                .unwrap();
        assert_eq!(config["name"], "Name licht");
        assert_eq!(config["unique_id"], "carnine_jeep_pi_licht");
        assert_eq!(config["command_topic"], "carnine/carnine_jeep_pi/licht/set");
        assert_eq!(config["state_topic"], "carnine/carnine_jeep_pi/licht/state");
        assert_eq!(config["payload_on"], "ON");
        assert_eq!(config["state_off"], "OFF");
        assert_eq!(config["availability_mode"], "all");
        assert_eq!(
            config["availability"][0]["topic"],
            "carnine/carnine_jeep_pi/availability"
        );
        assert_eq!(
            config["availability"][1]["topic"],
            "carnine/carnine_jeep_pi/licht/availability"
        );
        assert_eq!(config["device"]["identifiers"][0], "carnine_jeep_pi");
        assert_eq!(config["device"]["sw_version"], "0.24.0");
        assert!(config.get("min").is_none());
    }

    #[test]
    fn a_slider_is_announced_as_a_number_from_0_to_100() {
        let config: serde_json::Value =
            serde_json::from_str(&announcer("").config_payload(&control("fan", "slider", "demo")))
                .unwrap();
        assert_eq!(config["min"], 0);
        assert_eq!(config["max"], 100);
        assert_eq!(config["step"], 1);
        assert_eq!(config["mode"], "slider");
        assert_eq!(config["unit_of_measurement"], "%");
        assert!(config.get("payload_on").is_none());
    }

    #[test]
    fn commands_find_only_our_announced_controls() {
        let controls = vec![
            control("licht", "switch", "demo"),
            control("awning", "switch", "mqtt"),
        ];
        let announcer = announcer("");
        assert_eq!(
            announcer
                .command_for("carnine/carnine_jeep_pi/licht/set", &controls)
                .map(|control| control.id.as_str()),
            Some("licht")
        );
        for topic in [
            "carnine/carnine_jeep_pi/awning/set",
            "carnine/carnine_jeep_pi/licht/state",
            "carnine/carnine_jeep_pi/nothing/set",
            "carnine/other/licht/set",
            "carnine/carnine_jeep_pilicht/set",
        ] {
            assert!(announcer.command_for(topic, &controls).is_none(), "{topic}");
        }
    }

    #[test]
    fn commands_are_read_by_kind() {
        for (payload, value) in [
            ("ON", true),
            ("on", true),
            (" 1 ", true),
            ("true", true),
            ("OFF", false),
            ("0", false),
            ("False", false),
        ] {
            assert_eq!(
                command_value(Kind::Switch, payload.as_bytes()),
                Some(Value::On(value)),
                "{payload}"
            );
        }
        assert_eq!(command_value(Kind::Switch, b"toggle"), None);
        assert_eq!(command_value(Kind::Switch, b"\xff"), None);
        assert_eq!(command_value(Kind::Slider, b"42"), Some(Value::Level(42)));
        assert_eq!(command_value(Kind::Slider, b"42.6"), Some(Value::Level(43)));
        assert_eq!(command_value(Kind::Slider, b"100"), Some(Value::Level(100)));
        for broken in ["101", "-1", "NaN", "inf", "ON", ""] {
            assert_eq!(
                command_value(Kind::Slider, broken.as_bytes()),
                None,
                "{broken}"
            );
        }
    }

    #[test]
    fn states_and_availability_read_like_the_announcement() {
        assert_eq!(state_payload(Value::On(true)), "ON");
        assert_eq!(state_payload(Value::On(false)), "OFF");
        assert_eq!(state_payload(Value::Level(7)), "7");
        assert_eq!(availability_payload(true), "online");
        assert_eq!(availability_payload(false), "offline");
    }
}
