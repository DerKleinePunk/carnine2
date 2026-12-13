//! Someone else's devices from Home Assistant MQTT discovery (#134 A).
//! A control with chip "mqtt" and `discovery_id` takes its topics and
//! payloads from the discovery config with that `unique_id` (or object id)
//! instead of from `[[controls]]`. Read here: switches, lights (the default
//! schema and "json", with brightness for a slider) and numbers.
//!
//! Home Assistant's templates (Jinja) are not rebuilt: a `value_template`
//! of the plain form `{{ value_json.a.b }}` (or `{{ value }}`) is read as a
//! path, anything else needs `state_path` in the configuration.

use serde_json::{Map, Value as Json};

use crate::controls::{Kind, Value, LEVEL_MAX};

/// Whether a topic is a discovery config under `prefix`:
/// `<prefix>/<component>/[<node>/]<object>/config`. Gives component and
/// object id.
pub fn config_topic<'a>(prefix: &str, topic: &'a str) -> Option<(&'a str, &'a str)> {
    let rest = topic.strip_prefix(prefix)?.strip_prefix('/')?;
    let levels: Vec<&str> = rest.split('/').collect();
    match levels.as_slice() {
        [component, object, "config"] | [component, _, object, "config"] => {
            Some((component, object))
        }
        _ => None,
    }
}

/// The subscriptions for discovery configs under `prefix`.
pub fn config_filters(prefix: &str) -> [String; 2] {
    [
        format!("{prefix}/+/+/config"),
        format!("{prefix}/+/+/+/config"),
    ]
}

#[derive(Debug, Clone, PartialEq)]
pub struct Availability {
    pub topic: String,
    pub available: String,
    pub not_available: String,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvailabilityMode {
    /// Available when every topic says so.
    All,
    /// Available when one topic says so.
    Any,
    /// The topic that spoke last decides.
    Latest,
}

/// How a slider maps onto the device.
#[derive(Debug, Clone, PartialEq)]
pub enum Level {
    /// A light's brightness: 0 → off, else `1..=scale`.
    Brightness {
        command_topic: Option<String>,
        state_topic: Option<String>,
        scale: f64,
        path: Option<String>,
    },
    /// A number entity from `min` to `max`, set in steps of `step` from
    /// `min` when it has one.
    Number {
        min: f64,
        max: f64,
        step: Option<f64>,
    },
}

/// One device as its discovery config describes it.
#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    pub component: String,
    pub command_topic: String,
    pub state_topic: Option<String>,
    pub payload_on: String,
    pub payload_off: String,
    pub state_on: String,
    pub state_off: String,
    /// Path into the state's JSON, from value_template or state_path.
    pub state_path: Option<String>,
    /// Light with schema "json": commands and states are JSON objects.
    pub json_schema: bool,
    pub level: Option<Level>,
    pub availability: Vec<Availability>,
    pub availability_mode: AvailabilityMode,
}

/// Long names for Home Assistant's abbreviated keys (those we read).
const ABBREVIATIONS: &[(&str, &str)] = &[
    ("avty", "availability"),
    ("avty_mode", "availability_mode"),
    ("avty_t", "availability_topic"),
    ("avty_tpl", "availability_template"),
    ("bri_cmd_t", "brightness_command_topic"),
    ("bri_scl", "brightness_scale"),
    ("bri_stat_t", "brightness_state_topic"),
    ("bri_val_tpl", "brightness_value_template"),
    ("cmd_t", "command_topic"),
    ("pl_avail", "payload_available"),
    ("pl_not_avail", "payload_not_available"),
    ("pl_off", "payload_off"),
    ("pl_on", "payload_on"),
    ("stat_off", "state_off"),
    ("stat_on", "state_on"),
    ("stat_t", "state_topic"),
    ("stat_val_tpl", "state_value_template"),
    ("t", "topic"),
    ("uniq_id", "unique_id"),
    ("val_tpl", "value_template"),
];

/// Writes out abbreviated keys and puts the base topic `~` into every
/// topic that starts or ends with it, also inside `availability`.
fn expanded(object: &Map<String, Json>, base: Option<&str>) -> Map<String, Json> {
    let base = object.get("~").and_then(Json::as_str).or(base);
    let mut out = Map::new();
    for (key, value) in object {
        let key = ABBREVIATIONS
            .iter()
            .find(|(short, _)| short == key)
            .map(|(_, long)| (*long).to_owned())
            .unwrap_or_else(|| key.clone());
        let value = match value {
            Json::String(text) if key.ends_with("topic") => match base {
                Some(base) if text.starts_with('~') => {
                    Json::String(format!("{base}{}", &text[1..]))
                }
                Some(base) if text.ends_with('~') => {
                    Json::String(format!("{}{base}", &text[..text.len() - 1]))
                }
                _ => value.clone(),
            },
            Json::Array(items) if key == "availability" => Json::Array(
                items
                    .iter()
                    .map(|item| match item {
                        Json::Object(inner) => Json::Object(expanded(inner, base)),
                        other => other.clone(),
                    })
                    .collect(),
            ),
            _ => value.clone(),
        };
        out.insert(key, value);
    }
    out
}

/// The path of a template that only picks a value: `{{ value_json.a.b }}`,
/// `{{ value_json['a'].b }}` → "a.b", `{{ value }}` → "". `None` for
/// anything more (filters, conditions).
pub fn template_path(template: &str) -> Option<String> {
    let inner = template
        .trim()
        .strip_prefix("{{")?
        .strip_suffix("}}")?
        .trim();
    if inner == "value" {
        return Some(String::new());
    }
    let mut rest = inner.strip_prefix("value_json")?;
    let mut parts = Vec::new();
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('.') {
            let end = after
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(after.len());
            if end == 0 {
                return None;
            }
            parts.push(after[..end].to_owned());
            rest = &after[end..];
        } else {
            let after = rest.strip_prefix('[')?;
            let quote = after.chars().next().filter(|c| *c == '\'' || *c == '"')?;
            let after = &after[1..];
            let end = after.find(quote)?;
            let key = &after[..end];
            if key.is_empty() || key.contains('.') {
                return None;
            }
            parts.push(key.to_owned());
            rest = after[end + 1..].strip_prefix(']')?;
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("."))
    }
}

/// The text at `path` in `payload` (JSON), or the payload itself for an
/// empty path or none. Numbers and booleans as their text.
pub fn pick(payload: &str, path: Option<&str>) -> Option<String> {
    let Some(path) = path.filter(|path| !path.is_empty()) else {
        return Some(payload.trim().to_owned());
    };
    let mut value: Json = serde_json::from_str(payload).ok()?;
    for part in path.split('.') {
        value = match value {
            Json::Object(mut map) => map.remove(part)?,
            Json::Array(mut items) => {
                let index: usize = part.parse().ok()?;
                (index < items.len()).then(|| items.swap_remove(index))?
            }
            _ => return None,
        };
    }
    match value {
        Json::String(text) => Some(text),
        Json::Number(number) => Some(number.to_string()),
        Json::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// Why a discovery config cannot be used for a control.
pub type Refusal = String;

fn text(map: &Map<String, Json>, key: &str) -> Option<String> {
    match map.get(key)? {
        Json::String(text) => Some(text.clone()),
        Json::Number(number) => Some(number.to_string()),
        Json::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn number(map: &Map<String, Json>, key: &str) -> Option<f64> {
    map.get(key)?.as_f64().filter(|value| value.is_finite())
}

/// The path for a template key, a refusal for one we cannot read.
fn path_of(map: &Map<String, Json>, key: &str) -> Result<Option<String>, Refusal> {
    match text(map, key) {
        None => Ok(None),
        Some(template) => template_path(&template)
            .map(Some)
            .ok_or_else(|| format!("{key} {template:?} is more than a path; set state_path")),
    }
}

impl Device {
    /// Reads the discovery config `payload` of `component` for a control of
    /// `kind`. `state_path` from the configuration wins over the template.
    pub fn parse(
        component: &str,
        payload: &str,
        kind: Kind,
        state_path: Option<&str>,
    ) -> Result<Self, Refusal> {
        let raw: Json =
            serde_json::from_str(payload).map_err(|error| format!("not JSON: {error}"))?;
        let Json::Object(raw) = raw else {
            return Err("not a JSON object".to_owned());
        };
        let map = expanded(&raw, None);
        let command_topic = text(&map, "command_topic").ok_or("no command_topic")?;
        let state_topic = text(&map, "state_topic");
        let json_schema = component == "light" && text(&map, "schema").as_deref() == Some("json");
        let payload_on = text(&map, "payload_on").unwrap_or_else(|| "ON".to_owned());
        let payload_off = text(&map, "payload_off").unwrap_or_else(|| "OFF".to_owned());
        let state_on = text(&map, "state_on").unwrap_or_else(|| payload_on.clone());
        let state_off = text(&map, "state_off").unwrap_or_else(|| payload_off.clone());
        let given_path = state_path.map(str::to_owned);
        let template_key = if component == "light" {
            "state_value_template"
        } else {
            "value_template"
        };
        let state_path = match given_path {
            Some(path) => Some(path),
            None if json_schema => Some("state".to_owned()),
            None => path_of(&map, template_key)?,
        };
        let level = match (component, kind) {
            ("switch", Kind::Switch) | ("light", Kind::Switch) => None,
            ("light", Kind::Slider) => {
                let scale = number(&map, "brightness_scale").unwrap_or(255.0);
                if scale < 1.0 {
                    return Err(format!("brightness_scale {scale} is below 1"));
                }
                if json_schema {
                    if map.get("brightness").and_then(Json::as_bool) == Some(false) {
                        return Err("the light has no brightness".to_owned());
                    }
                    Some(Level::Brightness {
                        command_topic: None,
                        state_topic: None,
                        scale,
                        path: Some("brightness".to_owned()),
                    })
                } else {
                    let command = text(&map, "brightness_command_topic")
                        .ok_or("the light has no brightness_command_topic")?;
                    Some(Level::Brightness {
                        command_topic: Some(command),
                        state_topic: text(&map, "brightness_state_topic"),
                        scale,
                        path: path_of(&map, "brightness_value_template")?,
                    })
                }
            }
            ("number", Kind::Slider) => {
                let min = number(&map, "min").unwrap_or(1.0);
                let max = number(&map, "max").unwrap_or(100.0);
                if max <= min {
                    return Err(format!("number from {min} to {max}"));
                }
                let step = number(&map, "step").filter(|step| *step > 0.0);
                Some(Level::Number { min, max, step })
            }
            (component, Kind::Switch) => {
                return Err(format!("a {component} is not a switch"));
            }
            (component, Kind::Slider) => {
                return Err(format!("a {component} is not a slider"));
            }
        };
        let available = text(&map, "payload_available").unwrap_or_else(|| "online".to_owned());
        let not_available =
            text(&map, "payload_not_available").unwrap_or_else(|| "offline".to_owned());
        let mut availability = Vec::new();
        if let Some(topic) = text(&map, "availability_topic") {
            availability.push(Availability {
                topic,
                available: available.clone(),
                not_available: not_available.clone(),
                path: path_of(&map, "availability_template")?,
            });
        }
        if let Some(Json::Array(items)) = map.get("availability") {
            for item in items {
                let Json::Object(item) = item else { continue };
                let Some(topic) = text(item, "topic") else {
                    continue;
                };
                availability.push(Availability {
                    topic,
                    available: text(item, "payload_available").unwrap_or_else(|| available.clone()),
                    not_available: text(item, "payload_not_available")
                        .unwrap_or_else(|| not_available.clone()),
                    path: path_of(item, "value_template")?,
                });
            }
        }
        let availability_mode = match text(&map, "availability_mode").as_deref() {
            Some("any") => AvailabilityMode::Any,
            Some("all") => AvailabilityMode::All,
            _ => AvailabilityMode::Latest,
        };
        Ok(Self {
            component: component.to_owned(),
            command_topic,
            state_topic,
            payload_on,
            payload_off,
            state_on,
            state_off,
            state_path,
            json_schema,
            level,
            availability,
            availability_mode,
        })
    }

    /// The `unique_id` of a discovery config, if it has one.
    pub fn unique_id(payload: &str) -> Option<String> {
        let raw: Json = serde_json::from_str(payload).ok()?;
        let map = raw.as_object()?;
        text(map, "unique_id").or_else(|| text(map, "uniq_id"))
    }

    /// Every topic to subscribe to for this device.
    pub fn topics(&self) -> Vec<String> {
        let mut topics: Vec<String> = self.state_topic.iter().cloned().collect();
        if let Some(Level::Brightness {
            state_topic: Some(topic),
            ..
        }) = &self.level
        {
            topics.push(topic.clone());
        }
        topics.extend(self.availability.iter().map(|entry| entry.topic.clone()));
        topics.sort();
        topics.dedup();
        topics
    }

    /// What to send for `value`: (topic, payload) in order.
    pub fn commands(&self, value: Value) -> Vec<(String, String)> {
        let on_off = |on: bool| {
            if self.json_schema {
                serde_json::json!({"state": if on { "ON" } else { "OFF" }}).to_string()
            } else if on {
                self.payload_on.clone()
            } else {
                self.payload_off.clone()
            }
        };
        match (value, &self.level) {
            (Value::On(on), _) => vec![(self.command_topic.clone(), on_off(on))],
            (Value::Level(0), Some(Level::Brightness { .. })) => {
                vec![(self.command_topic.clone(), on_off(false))]
            }
            (
                Value::Level(level),
                Some(Level::Brightness {
                    command_topic,
                    scale,
                    ..
                }),
            ) => {
                let raw = (f64::from(level) / f64::from(LEVEL_MAX) * scale)
                    .round()
                    .max(1.0);
                if self.json_schema {
                    vec![(
                        self.command_topic.clone(),
                        serde_json::json!({"state": "ON", "brightness": raw as u64}).to_string(),
                    )]
                } else {
                    let topic = command_topic.clone().expect("checked in parse");
                    vec![(topic, format!("{}", raw as u64))]
                }
            }
            (Value::Level(level), Some(Level::Number { min, max, step })) => {
                let mut raw = min + f64::from(level) / f64::from(LEVEL_MAX) * (max - min);
                if let Some(step) = step {
                    // The device takes only its own steps (e.g. 0.5 °C).
                    raw = (min + ((raw - min) / step).round() * step).min(*max);
                }
                vec![(self.command_topic.clone(), format_number(raw))]
            }
            (Value::Level(_), None) => Vec::new(),
        }
    }

    /// The control's value from a message on `topic`, if it says one.
    /// A light's brightness and its on/off come apart: `on` is the light's
    /// last on/off and `level` its last brightness (0-100), both from before.
    pub fn report(&self, topic: &str, payload: &str, kind: Kind, last: &Last) -> Option<Last> {
        let mut next = last.clone();
        let mut understood = false;
        if self.state_topic.as_deref() == Some(topic) {
            if let Some(text) = pick(payload, self.state_path.as_deref()) {
                match (kind, &self.level) {
                    (_, Some(Level::Number { min, max, .. })) => {
                        if let Ok(raw) = text.trim().parse::<f64>() {
                            let level = ((raw - min) / (max - min) * f64::from(LEVEL_MAX))
                                .round()
                                .clamp(0.0, f64::from(LEVEL_MAX));
                            next.level = Some(level as u32);
                            understood = true;
                        }
                    }
                    _ => {
                        if let Some(on) = self.on_off(&text) {
                            next.on = Some(on);
                            understood = true;
                        }
                    }
                }
            }
            if let (true, Some(Level::Brightness { scale, path, .. })) =
                (self.json_schema, &self.level)
            {
                if let Some(raw) =
                    pick(payload, path.as_deref()).and_then(|text| text.trim().parse::<f64>().ok())
                {
                    next.level = Some(brightness_level(raw, *scale));
                    understood = true;
                }
            }
        }
        if let Some(Level::Brightness {
            state_topic: Some(state_topic),
            scale,
            path,
            ..
        }) = &self.level
        {
            if state_topic == topic && !self.json_schema {
                if let Some(raw) =
                    pick(payload, path.as_deref()).and_then(|text| text.trim().parse::<f64>().ok())
                {
                    next.level = Some(brightness_level(raw, *scale));
                    understood = true;
                }
            }
        }
        understood.then_some(next)
    }

    fn on_off(&self, text: &str) -> Option<bool> {
        let text = text.trim();
        if text == self.state_on {
            Some(true)
        } else if text == self.state_off {
            Some(false)
        } else if text.eq_ignore_ascii_case(&self.state_on) {
            Some(true)
        } else if text.eq_ignore_ascii_case(&self.state_off) {
            Some(false)
        } else {
            None
        }
    }

    /// The value for a control of `kind` from what the device said last.
    pub fn value(&self, kind: Kind, last: &Last) -> Option<Value> {
        match (kind, &self.level) {
            (Kind::Switch, _) => last.on.map(Value::On),
            (Kind::Slider, Some(Level::Brightness { .. })) => match (last.on, last.level) {
                (Some(false), _) => Some(Value::Level(0)),
                (_, Some(level)) => Some(Value::Level(level)),
                (Some(true), None) => Some(Value::Level(LEVEL_MAX)),
                (None, None) => None,
            },
            (Kind::Slider, _) => last.level.map(Value::Level),
        }
    }

    /// Whether the availability topics allow the device, given the last
    /// payload seen on each (`seen`, in arrival order, newest last).
    pub fn available(&self, seen: &[(String, String)]) -> bool {
        if self.availability.is_empty() {
            return true;
        }
        let says = |entry: &Availability| -> Option<bool> {
            let payload = seen.iter().rev().find(|(topic, _)| *topic == entry.topic)?;
            let text = pick(&payload.1, entry.path.as_deref())?;
            if text == entry.available {
                Some(true)
            } else if text == entry.not_available {
                Some(false)
            } else {
                None
            }
        };
        match self.availability_mode {
            AvailabilityMode::All => self
                .availability
                .iter()
                .all(|entry| says(entry) == Some(true)),
            AvailabilityMode::Any => self
                .availability
                .iter()
                .any(|entry| says(entry) == Some(true)),
            AvailabilityMode::Latest => seen
                .iter()
                .rev()
                .find_map(|(topic, _)| {
                    self.availability
                        .iter()
                        .find(|entry| entry.topic == *topic)
                        .and_then(says)
                })
                .unwrap_or(false),
        }
    }
}

/// What a device reported last (a light's on/off and brightness apart).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Last {
    pub on: Option<bool>,
    pub level: Option<u32>,
}

fn brightness_level(raw: f64, scale: f64) -> u32 {
    (raw / scale * f64::from(LEVEL_MAX))
        .round()
        .clamp(0.0, f64::from(LEVEL_MAX)) as u32
}

/// A number as text without a needless ".0".
fn format_number(raw: f64) -> String {
    let rounded = (raw * 1000.0).round() / 1000.0;
    if rounded.fract() == 0.0 {
        format!("{}", rounded as i64)
    } else {
        format!("{rounded}")
    }
}

#[cfg(test)]
#[path = "mqtt_foreign_tests.rs"]
mod tests;
