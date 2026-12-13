//! Discovery configs here are made up, shaped like what Tasmota,
//! Zigbee2MQTT and camper controls send; no real device's data.

use super::*;

/// Short keys and `~`, as Tasmota writes them.
const SHORT_SWITCH: &str = r#"{
    "name": "Aussenlicht", "~": "beispiel/aussen/",
    "uniq_id": "beispiel_aussenlicht",
    "cmd_t": "~cmnd/POWER", "stat_t": "~tele/STATE",
    "val_tpl": "{{ value_json.POWER }}",
    "pl_on": "ON", "pl_off": "OFF",
    "avty_t": "~tele/LWT", "pl_avail": "Online", "pl_not_avail": "Offline"
}"#;

/// A light with the json schema, as Zigbee2MQTT writes it.
const JSON_LIGHT: &str = r#"{
    "name": "Deckenlicht", "unique_id": "0x0000beispiel_light",
    "schema": "json", "brightness": true, "brightness_scale": 254,
    "command_topic": "z2m/decke/set", "state_topic": "z2m/decke",
    "availability": [{"topic": "z2m/bridge/state", "value_template": "{{ value_json.state }}"}]
}"#;

/// A light with the default schema and its own brightness topics.
const PLAIN_LIGHT: &str = r#"{
    "name": "Leselicht", "unique_id": "lese",
    "command_topic": "womo/lese/set", "state_topic": "womo/lese/state",
    "brightness_command_topic": "womo/lese/bri/set",
    "brightness_state_topic": "womo/lese/bri", "brightness_scale": 100
}"#;

const NUMBER: &str = r#"{
    "name": "Heizung", "unique_id": "heizung_soll",
    "command_topic": "womo/heizung/soll/set", "state_topic": "womo/heizung/soll",
    "min": 5, "max": 30, "step": 0.5
}"#;

#[test]
fn config_topics_are_recognised_with_and_without_node() {
    assert_eq!(
        config_topic("homeassistant", "homeassistant/switch/aussen/config"),
        Some(("switch", "aussen"))
    );
    assert_eq!(
        config_topic("homeassistant", "homeassistant/light/node1/decke/config"),
        Some(("light", "decke"))
    );
    for other in [
        "homeassistant/switch/aussen/state",
        "homeassistant/switch/config",
        "ha/switch/aussen/config",
        "homeassistantx/switch/aussen/config",
        "homeassistant/a/b/c/d/config",
    ] {
        assert_eq!(config_topic("homeassistant", other), None, "{other}");
    }
    assert_eq!(
        config_filters("ha"),
        ["ha/+/+/config".to_owned(), "ha/+/+/+/config".to_owned()]
    );
}

#[test]
fn simple_templates_become_paths_others_are_refused() {
    assert_eq!(
        template_path("{{ value_json.POWER }}").as_deref(),
        Some("POWER")
    );
    assert_eq!(
        template_path("{{value_json.Status.Alarm}}").as_deref(),
        Some("Status.Alarm")
    );
    assert_eq!(
        template_path("{{ value_json['a b'].c }}").as_deref(),
        Some("a b.c")
    );
    assert_eq!(
        template_path("{{ value_json[\"x\"] }}").as_deref(),
        Some("x")
    );
    assert_eq!(template_path("{{ value }}").as_deref(), Some(""));
    for complex in [
        "{{ value_json.POWER | lower }}",
        "{% if value == '1' %}ON{% endif %}",
        "{{ value_json }}",
        "{{ value_json. }}",
        "{{ value_json['a.b'] }}",
        "value_json.POWER",
    ] {
        assert_eq!(template_path(complex), None, "{complex}");
    }
}

#[test]
fn values_are_picked_from_json_by_path() {
    let payload = r#"{"POWER":"ON","Status":{"Alarm":1,"List":[true,false]}}"#;
    assert_eq!(pick(payload, Some("POWER")).as_deref(), Some("ON"));
    assert_eq!(pick(payload, Some("Status.Alarm")).as_deref(), Some("1"));
    assert_eq!(
        pick(payload, Some("Status.List.1")).as_deref(),
        Some("false")
    );
    assert_eq!(pick(payload, Some("Status.Missing")), None);
    assert_eq!(pick(payload, Some("Status")), None, "an object is no value");
    assert_eq!(pick(" ON ", None).as_deref(), Some("ON"));
    assert_eq!(pick("ON", Some("")).as_deref(), Some("ON"));
    assert_eq!(pick("not json", Some("POWER")), None);
}

#[test]
fn a_tasmota_style_switch_is_read_with_short_keys_and_base_topic() {
    let device = Device::parse("switch", SHORT_SWITCH, Kind::Switch, None).unwrap();
    assert_eq!(device.command_topic, "beispiel/aussen/cmnd/POWER");
    assert_eq!(
        device.state_topic.as_deref(),
        Some("beispiel/aussen/tele/STATE")
    );
    assert_eq!(device.state_path.as_deref(), Some("POWER"));
    assert_eq!(device.availability.len(), 1);
    assert_eq!(device.availability[0].topic, "beispiel/aussen/tele/LWT");
    assert_eq!(device.availability[0].available, "Online");
    assert_eq!(
        Device::unique_id(SHORT_SWITCH).as_deref(),
        Some("beispiel_aussenlicht")
    );
    assert_eq!(
        device.topics(),
        ["beispiel/aussen/tele/LWT", "beispiel/aussen/tele/STATE"]
    );
    assert_eq!(
        device.commands(Value::On(true)),
        [("beispiel/aussen/cmnd/POWER".to_owned(), "ON".to_owned())]
    );

    let last = Last::default();
    let next = device
        .report(
            "beispiel/aussen/tele/STATE",
            r#"{"POWER":"ON","Wifi":{}}"#,
            Kind::Switch,
            &last,
        )
        .unwrap();
    assert_eq!(device.value(Kind::Switch, &next), Some(Value::On(true)));
    assert_eq!(
        device.report(
            "beispiel/aussen/tele/STATE",
            r#"{"Wifi":{}}"#,
            Kind::Switch,
            &next
        ),
        None,
        "a telemetry message without POWER says nothing"
    );
    assert!(!device.available(&[]));
    assert!(device.available(&[("beispiel/aussen/tele/LWT".into(), "Online".into())]));
    assert!(!device.available(&[("beispiel/aussen/tele/LWT".into(), "Offline".into())]));
}

#[test]
fn state_path_from_the_configuration_wins_and_complex_templates_need_it() {
    let complex = SHORT_SWITCH.replace("{{ value_json.POWER }}", "{{ value_json.POWER | lower }}");
    let refusal = Device::parse("switch", &complex, Kind::Switch, None).unwrap_err();
    assert!(refusal.contains("state_path"), "{refusal}");
    let device = Device::parse("switch", &complex, Kind::Switch, Some("POWER")).unwrap();
    assert_eq!(device.state_path.as_deref(), Some("POWER"));
}

#[test]
fn kinds_must_fit_the_component() {
    assert!(Device::parse("switch", SHORT_SWITCH, Kind::Slider, None)
        .unwrap_err()
        .contains("not a slider"));
    assert!(Device::parse("number", NUMBER, Kind::Switch, None)
        .unwrap_err()
        .contains("not a switch"));
    assert!(Device::parse("sensor", NUMBER, Kind::Switch, None).is_err());
    let no_brightness = r#"{"command_topic":"a/set"}"#;
    assert!(Device::parse("light", no_brightness, Kind::Slider, None)
        .unwrap_err()
        .contains("brightness"));
    assert!(Device::parse("light", no_brightness, Kind::Switch, None).is_ok());
    assert!(
        Device::parse("switch", r#"{"state_topic":"a"}"#, Kind::Switch, None)
            .unwrap_err()
            .contains("command_topic")
    );
    assert!(Device::parse("switch", "[1]", Kind::Switch, None).is_err());
    assert!(Device::parse("switch", "{", Kind::Switch, None).is_err());
}

#[test]
fn a_json_light_dims_with_json_commands_and_reads_its_json_state() {
    let device = Device::parse("light", JSON_LIGHT, Kind::Slider, None).unwrap();
    assert!(device.json_schema);
    let commands = device.commands(Value::Level(50));
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].0, "z2m/decke/set");
    let sent: Json = serde_json::from_str(&commands[0].1).unwrap();
    assert_eq!(sent, serde_json::json!({"state": "ON", "brightness": 127}));
    let off: Json = serde_json::from_str(&device.commands(Value::Level(0))[0].1).unwrap();
    assert_eq!(off, serde_json::json!({"state": "OFF"}));

    let last = device
        .report(
            "z2m/decke",
            r#"{"state":"ON","brightness":254}"#,
            Kind::Slider,
            &Last::default(),
        )
        .unwrap();
    assert_eq!(device.value(Kind::Slider, &last), Some(Value::Level(100)));
    let last = device
        .report(
            "z2m/decke",
            r#"{"state":"OFF","brightness":254}"#,
            Kind::Slider,
            &last,
        )
        .unwrap();
    assert_eq!(
        device.value(Kind::Slider, &last),
        Some(Value::Level(0)),
        "off is 0"
    );

    assert!(device.available(&[("z2m/bridge/state".into(), r#"{"state":"online"}"#.into())]));
    assert!(!device.available(&[("z2m/bridge/state".into(), r#"{"state":"offline"}"#.into())]));

    let switch = Device::parse("light", JSON_LIGHT, Kind::Switch, None).unwrap();
    let on: Json = serde_json::from_str(&switch.commands(Value::On(true))[0].1).unwrap();
    assert_eq!(on, serde_json::json!({"state": "ON"}));
}

#[test]
fn a_plain_light_dims_on_its_brightness_topic() {
    let device = Device::parse("light", PLAIN_LIGHT, Kind::Slider, None).unwrap();
    assert_eq!(
        device.commands(Value::Level(40)),
        [("womo/lese/bri/set".to_owned(), "40".to_owned())]
    );
    assert_eq!(
        device.commands(Value::Level(0)),
        [("womo/lese/set".to_owned(), "OFF".to_owned())]
    );
    assert_eq!(
        device.commands(Value::Level(1)),
        [("womo/lese/bri/set".to_owned(), "1".to_owned())]
    );
    assert_eq!(device.topics(), ["womo/lese/bri", "womo/lese/state"]);
    let last = device
        .report("womo/lese/state", "ON", Kind::Slider, &Last::default())
        .unwrap();
    assert_eq!(
        device.value(Kind::Slider, &last),
        Some(Value::Level(100)),
        "on without a brightness yet"
    );
    let last = device
        .report("womo/lese/bri", "30", Kind::Slider, &last)
        .unwrap();
    assert_eq!(device.value(Kind::Slider, &last), Some(Value::Level(30)));
    assert!(device.available(&[]), "no availability topics: available");
}

#[test]
fn a_number_maps_0_to_100_onto_min_to_max() {
    let device = Device::parse("number", NUMBER, Kind::Slider, None).unwrap();
    assert_eq!(
        device.commands(Value::Level(0)),
        [("womo/heizung/soll/set".to_owned(), "5".to_owned())]
    );
    assert_eq!(device.commands(Value::Level(100))[0].1, "30");
    assert_eq!(device.commands(Value::Level(50))[0].1, "17.5");
    assert_eq!(
        device.commands(Value::Level(51))[0].1,
        "18",
        "17.75 is not a step of 0.5 from 5: to the nearest, halves up"
    );
    assert_eq!(device.commands(Value::Level(52))[0].1, "18");
    assert_eq!(device.commands(Value::Level(54))[0].1, "18.5");
    let no_step = Device::parse(
        "number",
        &NUMBER.replace(", \"step\": 0.5", ""),
        Kind::Slider,
        None,
    )
    .unwrap();
    assert_eq!(no_step.commands(Value::Level(51))[0].1, "17.75");
    let last = device
        .report("womo/heizung/soll", "17.5", Kind::Slider, &Last::default())
        .unwrap();
    assert_eq!(device.value(Kind::Slider, &last), Some(Value::Level(50)));
    let last = device
        .report("womo/heizung/soll", "99", Kind::Slider, &last)
        .unwrap();
    assert_eq!(
        device.value(Kind::Slider, &last),
        Some(Value::Level(100)),
        "kept to 0-100"
    );
    assert_eq!(
        device.report("womo/heizung/soll", "warm", Kind::Slider, &last),
        None
    );
    assert!(Device::parse(
        "number",
        r#"{"command_topic":"a","min":5,"max":5}"#,
        Kind::Slider,
        None
    )
    .is_err());
}

#[test]
fn availability_modes_all_any_and_latest() {
    let config = |mode: &str| {
        format!(
            r#"{{"command_topic":"a/set","availability_mode":"{mode}",
                "availability":[{{"topic":"a/one"}},{{"topic":"a/two","payload_available":"1","payload_not_available":"0"}}]}}"#
        )
    };
    let one_up = [("a/one".to_owned(), "online".to_owned())];
    let both = [
        ("a/one".to_owned(), "online".to_owned()),
        ("a/two".to_owned(), "1".to_owned()),
    ];
    let two_down_last = [
        ("a/one".to_owned(), "online".to_owned()),
        ("a/two".to_owned(), "0".to_owned()),
    ];
    let all = Device::parse("switch", &config("all"), Kind::Switch, None).unwrap();
    assert!(!all.available(&one_up));
    assert!(all.available(&both));
    let any = Device::parse("switch", &config("any"), Kind::Switch, None).unwrap();
    assert!(any.available(&one_up));
    assert!(any.available(&two_down_last));
    let latest = Device::parse("switch", &config("latest"), Kind::Switch, None).unwrap();
    assert!(latest.available(&both));
    assert!(!latest.available(&two_down_last));
    assert!(!latest.available(&[]));
}
