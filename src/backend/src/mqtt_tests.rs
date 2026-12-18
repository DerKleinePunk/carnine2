use std::sync::Arc;
use std::time::Duration;

use bytes::BytesMut;
use rumqttc::{ConnAck, ConnectReturnCode, PubAck, Publish, SubAck, SubscribeReasonCode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::*;
use crate::config::ControlConfig;
use crate::controls::Value;

#[test]
fn broker_addresses_are_read_with_1883_as_the_default() {
    for (text, host, port) in [
        ("192.168.2.47", "192.168.2.47", 1883),
        ("mqtt://192.168.2.47:1884", "192.168.2.47", 1884),
        ("tcp://broker.local/", "broker.local", 1883),
        (" broker:1883 ", "broker", 1883),
        ("mqtt://[fd00::1]:1885", "fd00::1", 1885),
        ("[fd00::1]", "fd00::1", 1883),
    ] {
        assert_eq!(broker_address(text), Ok((host.to_owned(), port)), "{text}");
    }
    for (text, reason) in [
        ("mqtts://broker", "only mqtt://"),
        ("ws://broker", "only mqtt://"),
        ("", "no host"),
        ("mqtt://:1883", "no host"),
        ("broker:0", "not 1-65535"),
        ("broker:http", "not 1-65535"),
        ("user@broker", "not a host"),
        ("a:b:1883", "not a host"),
        ("[fd00::1", "without ]"),
    ] {
        let error = broker_address(text).unwrap_err();
        assert!(error.contains(reason), "{text}: {error:?}");
    }
}

#[test]
fn the_client_id_is_the_configured_one_or_carnine_with_the_host() {
    let config = MqttConfig {
        client_id: Some("auto-1".into()),
        ..MqttConfig::default()
    };
    assert_eq!(client_id(&config), "auto-1");
    assert!(client_id(&MqttConfig::default()).starts_with("carnine"));
}

#[test]
fn the_password_stays_out_of_logs_and_written_configuration() {
    let config = MqttConfig {
        broker: Some("broker".into()),
        username: Some("car".into()),
        password: Some("geheim-123".into()),
        ..MqttConfig::default()
    };
    assert!(!format!("{config:?}").contains("geheim-123"));
    let written = toml::to_string(&config).unwrap();
    assert!(!written.contains("geheim-123"), "{written}");
    assert!(written.contains("car"));
}

/// One client connection to [`FakeBroker`], speaking MQTT 3.1.1.
struct Peer {
    stream: TcpStream,
    buffer: BytesMut,
}

impl Peer {
    async fn read(&mut self) -> Packet {
        loop {
            match Packet::read(&mut self.buffer, MAX_PACKET) {
                Ok(packet) => return packet,
                Err(rumqttc::Error::InsufficientBytes(_)) => {
                    let read = tokio::time::timeout(
                        Duration::from_secs(5),
                        self.stream.read_buf(&mut self.buffer),
                    )
                    .await
                    .expect("the client says something within 5 s")
                    .unwrap();
                    assert!(read > 0, "the client closed the connection");
                }
                Err(error) => panic!("not an MQTT packet: {error:?}"),
            }
        }
    }

    async fn write(&mut self, packet: Packet) {
        let mut bytes = BytesMut::new();
        packet.write(&mut bytes, MAX_PACKET).unwrap();
        self.stream.write_all(&bytes).await.unwrap();
    }

    /// Next packet that is not a ping (answered on the way).
    async fn next(&mut self) -> Packet {
        loop {
            match self.read().await {
                Packet::PingReq => self.write(Packet::PingResp).await,
                packet => return packet,
            }
        }
    }

    /// CONNECT → CONNACK, then SUBSCRIBE → SUBACK; the topics subscribed.
    async fn accept_session(&mut self, client_id: &str) -> Vec<String> {
        match self.next().await {
            Packet::Connect(connect) => assert_eq!(connect.client_id, client_id),
            other => panic!("expected CONNECT, got {other:?}"),
        }
        self.write(Packet::ConnAck(ConnAck::new(
            ConnectReturnCode::Success,
            false,
        )))
        .await;
        match self.next().await {
            Packet::Subscribe(subscribe) => {
                let codes = subscribe
                    .filters
                    .iter()
                    .map(|filter| SubscribeReasonCode::Success(filter.qos))
                    .collect();
                self.write(Packet::SubAck(SubAck::new(subscribe.pkid, codes)))
                    .await;
                subscribe
                    .filters
                    .into_iter()
                    .map(|filter| filter.path)
                    .collect()
            }
            other => panic!("expected SUBSCRIBE, got {other:?}"),
        }
    }

    /// The next PUBLISH from the client, acknowledged: topic and payload.
    async fn published(&mut self) -> (String, String) {
        match self.next().await {
            Packet::Publish(publish) => {
                if publish.qos != QoS::AtMostOnce {
                    self.write(Packet::PubAck(PubAck::new(publish.pkid))).await;
                }
                (
                    publish.topic,
                    String::from_utf8(publish.payload.to_vec()).unwrap(),
                )
            }
            other => panic!("expected PUBLISH, got {other:?}"),
        }
    }

    async fn report(&mut self, topic: &str, payload: &str) {
        self.write(Packet::Publish(Publish::new(
            topic,
            QoS::AtMostOnce,
            payload,
        )))
        .await;
    }
}

/// A broker that is only as smart as the test needs.
struct FakeBroker {
    listener: TcpListener,
}

impl FakeBroker {
    async fn bind() -> Self {
        Self {
            listener: TcpListener::bind("127.0.0.1:0").await.unwrap(),
        }
    }

    fn address(&self) -> String {
        format!("mqtt://{}", self.listener.local_addr().unwrap())
    }

    async fn accept(&self) -> Peer {
        let (stream, _) = tokio::time::timeout(Duration::from_secs(5), self.listener.accept())
            .await
            .expect("the client connects within 5 s")
            .unwrap();
        Peer {
            stream,
            buffer: BytesMut::new(),
        }
    }
}

fn entry(id: &str, kind: &str, topic: &str, state_topic: Option<&str>) -> ControlConfig {
    ControlConfig {
        id: id.into(),
        name: id.into(),
        kind: kind.into(),
        chip: "mqtt".into(),
        topic: Some(topic.into()),
        state_topic: state_topic.map(str::to_owned),
        ..ControlConfig::default()
    }
}

fn hub(entries: &[ControlConfig]) -> Arc<ControlHub> {
    Arc::new(ControlHub::new(
        entries,
        Box::new(|_| Err(io::Error::other("no bus in this test"))),
        Box::new(|_, _| Err(io::Error::other("no GPIO in this test"))),
        None,
    ))
}

/// Waits until `check` holds for the hub, at most 5 s.
async fn until(hub: &ControlHub, what: &str, check: impl Fn(&ControlHub) -> bool) {
    let start = std::time::Instant::now();
    while !check(hub) {
        assert!(start.elapsed() < Duration::from_secs(5), "{what}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

const QUICK: Retry = Retry {
    first: Duration::from_millis(20),
    longest: Duration::from_millis(100),
};

#[tokio::test]
async fn controls_switch_over_the_broker_follow_reports_and_survive_a_lost_connection() {
    let broker = FakeBroker::bind().await;
    let hub = hub(&[
        entry("light", "switch", "car/light/set", Some("car/light")),
        entry("fan", "slider", "car/fan/set", None),
    ]);
    let config = MqttConfig {
        broker: Some(broker.address()),
        client_id: Some("carnine-test".into()),
        ..MqttConfig::default()
    };
    let task = start(&config, Arc::clone(&hub), QUICK).expect("mqtt controls connect");

    let mut peer = broker.accept().await;
    assert_eq!(peer.accept_session("carnine-test").await, ["car/light"]);
    until(&hub, "available once connected", |hub| {
        hub.states().iter().all(|state| state.available)
    })
    .await;

    hub.set("light", Value::On(true)).unwrap();
    assert_eq!(
        peer.published().await,
        ("car/light/set".into(), "ON".into())
    );
    hub.set("fan", Value::Level(35)).unwrap();
    assert_eq!(peer.published().await, ("car/fan/set".into(), "35".into()));

    peer.report("car/light", "OFF").await;
    until(&hub, "the report is the state", |hub| {
        hub.state("light").unwrap().value == Value::On(false)
    })
    .await;

    // The broker goes away: greyed out, then back with the subscription
    // renewed and without anything sent on the reconnect.
    drop(peer);
    until(&hub, "unavailable without the broker", |hub| {
        !hub.state("light").unwrap().available
    })
    .await;
    assert!(hub.set("light", Value::On(true)).is_err());
    let mut peer = broker.accept().await;
    assert_eq!(peer.accept_session("carnine-test").await, ["car/light"]);
    until(&hub, "available again", |hub| {
        hub.state("light").unwrap().available
    })
    .await;
    peer.report("car/light", "ON").await;
    until(&hub, "reports after the reconnect", |hub| {
        hub.state("light").unwrap().value == Value::On(true)
    })
    .await;
    hub.set("fan", Value::Level(0)).unwrap();
    assert_eq!(
        peer.published().await,
        ("car/fan/set".into(), "0".into()),
        "the first thing sent after the reconnect is what was set"
    );
    task.abort();
}

#[tokio::test]
async fn without_mqtt_controls_or_without_a_broker_nothing_connects() {
    let broker = FakeBroker::bind().await;
    let none = hub(&[ControlConfig {
        id: "demo".into(),
        name: "demo".into(),
        kind: "switch".into(),
        chip: "demo".into(),
        ..ControlConfig::default()
    }]);
    let config = MqttConfig {
        broker: Some(broker.address()),
        ..MqttConfig::default()
    };
    assert!(start(&config, none, QUICK).is_none());

    let unconfigured = hub(&[entry("light", "switch", "car/light/set", None)]);
    assert!(start(&MqttConfig::default(), Arc::clone(&unconfigured), QUICK).is_none());
    assert!(!unconfigured.state("light").unwrap().available);
    assert!(
        tokio::time::timeout(Duration::from_millis(200), broker.listener.accept())
            .await
            .is_err(),
        "nobody connected"
    );
}

fn demo(id: &str, kind: &str) -> ControlConfig {
    ControlConfig {
        id: id.into(),
        name: format!("Name {id}"),
        kind: kind.into(),
        chip: "demo".into(),
        ..ControlConfig::default()
    }
}

impl Peer {
    /// CONNECT (returned) → CONNACK.
    async fn accept_connect(&mut self) -> rumqttc::Connect {
        let connect = match self.next().await {
            Packet::Connect(connect) => connect,
            other => panic!("expected CONNECT, got {other:?}"),
        };
        self.write(Packet::ConnAck(ConnAck::new(
            ConnectReturnCode::Success,
            false,
        )))
        .await;
        connect
    }

    /// SUBSCRIBE → SUBACK; the topics, sorted.
    async fn accept_subscribe(&mut self) -> Vec<String> {
        match self.next().await {
            Packet::Subscribe(subscribe) => {
                let codes = subscribe
                    .filters
                    .iter()
                    .map(|filter| SubscribeReasonCode::Success(filter.qos))
                    .collect();
                self.write(Packet::SubAck(SubAck::new(subscribe.pkid, codes)))
                    .await;
                let mut topics: Vec<String> = subscribe
                    .filters
                    .into_iter()
                    .map(|filter| filter.path)
                    .collect();
                topics.sort();
                topics
            }
            other => panic!("expected SUBSCRIBE, got {other:?}"),
        }
    }

    /// The next PUBLISH, acknowledged: topic, payload and retain flag.
    async fn published_retained(&mut self) -> (String, String, bool) {
        match self.next().await {
            Packet::Publish(publish) => {
                if publish.qos != QoS::AtMostOnce {
                    self.write(Packet::PubAck(PubAck::new(publish.pkid))).await;
                }
                (
                    publish.topic,
                    String::from_utf8(publish.payload.to_vec()).unwrap(),
                    publish.retain,
                )
            }
            other => panic!("expected PUBLISH, got {other:?}"),
        }
    }

    /// PUBLISHes until `topic` comes, all retained; topic → payload.
    async fn published_until(&mut self, topic: &str) -> Vec<(String, String)> {
        let mut seen = Vec::new();
        loop {
            let (got, payload, retain) = self.published_retained().await;
            assert!(retain, "{got} is retained");
            let last = got == topic;
            seen.push((got, payload));
            if last {
                return seen;
            }
        }
    }

    async fn command(&mut self, topic: &str, payload: &str, retain: bool) {
        let mut publish = Publish::new(topic, QoS::AtMostOnce, payload);
        publish.retain = retain;
        self.write(Packet::Publish(publish)).await;
    }
}

#[tokio::test]
async fn own_controls_are_announced_follow_commands_and_go_offline() {
    let broker = FakeBroker::bind().await;
    let hub = hub(&[
        demo("licht", "switch"),
        demo("fan", "slider"),
        entry("awning", "switch", "car/awning/set", Some("car/awning")),
        demo("mit leer", "switch"),
    ]);
    let config = MqttConfig {
        broker: Some(broker.address()),
        client_id: Some("jeep".into()),
        publish_controls: true,
        base_topic: Some("test/car".into()),
        ..MqttConfig::default()
    };
    let mqtt = start(&config, Arc::clone(&hub), QUICK).expect("publish_controls connects");

    let mut peer = broker.accept().await;
    let connect = peer.accept_connect().await;
    let will = connect.last_will.expect("a last will");
    assert_eq!(will.topic, "test/car/availability");
    assert_eq!(will.message.as_ref(), b"offline");
    assert!(will.retain);
    assert_eq!(
        peer.accept_subscribe().await,
        ["car/awning", "test/car/fan/set", "test/car/licht/set"],
        "the state topic of the mqtt control and our command topics"
    );
    let announced = peer.published_until("test/car/availability").await;
    let topics: Vec<&str> = announced.iter().map(|(topic, _)| topic.as_str()).collect();
    assert_eq!(
        topics,
        [
            "homeassistant/switch/jeep/licht/config",
            "test/car/licht/state",
            "test/car/licht/availability",
            "homeassistant/number/jeep/fan/config",
            "test/car/fan/state",
            "test/car/fan/availability",
            "test/car/availability",
        ],
        "neither the mqtt control nor the one with a space in its id"
    );
    let payload = |topic: &str| {
        announced
            .iter()
            .find(|(seen, _)| seen == topic)
            .map(|(_, payload)| payload.clone())
            .unwrap()
    };
    assert_eq!(payload("test/car/licht/state"), "OFF");
    assert_eq!(payload("test/car/fan/availability"), "online");
    assert_eq!(payload("test/car/availability"), "online");
    let config: serde_json::Value =
        serde_json::from_str(&payload("homeassistant/switch/jeep/licht/config")).unwrap();
    assert_eq!(config["command_topic"], "test/car/licht/set");

    // A command goes through the hub like a touch, and its state comes back.
    peer.command("test/car/licht/set", "ON", false).await;
    until(&hub, "the command switches", |hub| {
        hub.state("licht").unwrap().value == Value::On(true)
    })
    .await;
    assert_eq!(
        peer.published_until("test/car/licht/availability").await,
        [
            ("test/car/licht/state".to_owned(), "ON".to_owned()),
            (
                "test/car/licht/availability".to_owned(),
                "online".to_owned()
            ),
        ]
    );

    // Retained and unreadable commands are not followed: the next thing
    // published is the slider's state, nothing for the switch before it.
    peer.command("test/car/licht/set", "OFF", true).await;
    peer.command("test/car/licht/set", "toggle", false).await;
    peer.command("test/car/fan/set", "42.0", false).await;
    assert_eq!(
        peer.published_retained().await,
        ("test/car/fan/state".into(), "42".into(), true)
    );
    assert_eq!(hub.state("licht").unwrap().value, Value::On(true));
    assert_eq!(hub.state("fan").unwrap().value, Value::Level(42));
    peer.published_until("test/car/fan/availability").await;

    // A touch on the page shows at the broker as well.
    hub.set("licht", Value::On(false)).unwrap();
    assert_eq!(
        peer.published_retained().await,
        ("test/car/licht/state".into(), "OFF".into(), true)
    );
    peer.published_until("test/car/licht/availability").await;

    // Goodbye: offline (retained), then DISCONNECT.
    mqtt.go_offline();
    assert_eq!(
        peer.published_retained().await,
        ("test/car/availability".into(), "offline".into(), true)
    );
    match peer.next().await {
        Packet::Disconnect => {}
        other => panic!("expected DISCONNECT, got {other:?}"),
    }
    drop(peer);
    assert!(
        tokio::time::timeout(Duration::from_millis(300), broker.listener.accept())
            .await
            .is_err(),
        "no reconnect after going offline"
    );
    mqtt.abort();
}

#[tokio::test]
async fn announced_controls_are_announced_again_after_a_reconnect() {
    let broker = FakeBroker::bind().await;
    let hub = hub(&[demo("licht", "switch")]);
    let config = MqttConfig {
        broker: Some(broker.address()),
        client_id: Some("jeep".into()),
        publish_controls: true,
        ..MqttConfig::default()
    };
    let mqtt = start(&config, Arc::clone(&hub), QUICK).expect("connects");
    let mut peer = broker.accept().await;
    peer.accept_connect().await;
    assert_eq!(peer.accept_subscribe().await, ["carnine/jeep/licht/set"]);
    peer.published_until("carnine/jeep/availability").await;

    // Set while the broker is gone: the state at the reconnect is the new one.
    drop(peer);
    tokio::time::sleep(Duration::from_millis(50)).await;
    hub.set("licht", Value::On(true)).unwrap();
    let mut peer = broker.accept().await;
    peer.accept_connect().await;
    peer.accept_subscribe().await;
    let again = peer.published_until("carnine/jeep/availability").await;
    assert!(
        again.contains(&("carnine/jeep/licht/state".into(), "ON".into())),
        "{again:?}"
    );
    assert!(again
        .iter()
        .any(|(topic, _)| topic == "homeassistant/switch/jeep/licht/config"));
    mqtt.abort();
}

/// Made up, shaped like Tasmota (short keys, `~`) and Zigbee2MQTT (json).
const FOREIGN_SWITCH: &str = r#"{"name":"Aussenlicht","~":"beispiel/aussen/","uniq_id":"beispiel_aussenlicht",
    "cmd_t":"~cmnd/POWER","stat_t":"~tele/STATE","val_tpl":"{{ value_json.POWER }}",
    "avty_t":"~tele/LWT","pl_avail":"Online","pl_not_avail":"Offline"}"#;
const FOREIGN_LIGHT: &str = r#"{"name":"Decke","unique_id":"beispiel_decke","schema":"json",
    "brightness":true,"brightness_scale":254,"command_topic":"z2m/decke/set","state_topic":"z2m/decke"}"#;

fn discovered(id: &str, kind: &str, discovery_id: &str) -> ControlConfig {
    ControlConfig {
        id: id.into(),
        name: id.into(),
        kind: kind.into(),
        chip: "mqtt".into(),
        discovery_id: Some(discovery_id.into()),
        ..ControlConfig::default()
    }
}

#[tokio::test]
async fn discovered_devices_are_taken_from_their_config_and_switch_on_their_report() {
    let broker = FakeBroker::bind().await;
    let hub = hub(&[
        discovered("aussen", "switch", "beispiel_aussenlicht"),
        discovered("decke", "slider", "beispiel_decke"),
    ]);
    let config = MqttConfig {
        broker: Some(broker.address()),
        client_id: Some("jeep".into()),
        ..MqttConfig::default()
    };
    let mqtt = start(&config, Arc::clone(&hub), QUICK).expect("discovery controls connect");
    let mut peer = broker.accept().await;
    peer.accept_connect().await;
    assert_eq!(
        peer.accept_subscribe().await,
        ["homeassistant/+/+/+/config", "homeassistant/+/+/config"]
    );
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!hub.state("aussen").unwrap().available, "no config yet");
    assert!(hub.set("aussen", Value::On(true)).is_err());

    // The config comes: its topics are subscribed to.
    peer.report("homeassistant/switch/node/aussen/config", FOREIGN_SWITCH)
        .await;
    assert_eq!(
        peer.accept_subscribe().await,
        ["beispiel/aussen/tele/LWT", "beispiel/aussen/tele/STATE"]
    );
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(
        !hub.state("aussen").unwrap().available,
        "config, but its availability has not said online yet"
    );
    peer.report("beispiel/aussen/tele/LWT", "Online").await;
    until(&hub, "available once the device says online", |hub| {
        hub.state("aussen").unwrap().available
    })
    .await;
    assert_eq!(
        hub.state("aussen").unwrap().value,
        Value::On(false),
        "no report yet: the last known value (none saved: off)"
    );
    peer.report("beispiel/aussen/tele/STATE", r#"{"POWER":"OFF"}"#)
        .await;

    // Tapping sends; the state follows the device's report only.
    let answer = hub.set("aussen", Value::On(true)).unwrap();
    assert_eq!(
        answer.value,
        Value::On(false),
        "not switched before the report"
    );
    assert_eq!(
        peer.published().await,
        ("beispiel/aussen/cmnd/POWER".into(), "ON".into())
    );
    assert_eq!(hub.state("aussen").unwrap().value, Value::On(false));
    peer.report("beispiel/aussen/tele/STATE", r#"{"POWER":"ON"}"#)
        .await;
    until(&hub, "switched by the report", |hub| {
        hub.state("aussen").unwrap().value == Value::On(true)
    })
    .await;

    // Its availability says no: greyed out and refused.
    peer.report("beispiel/aussen/tele/LWT", "Offline").await;
    until(&hub, "unavailable when the device is offline", |hub| {
        !hub.state("aussen").unwrap().available
    })
    .await;
    assert!(hub.set("aussen", Value::On(false)).is_err());
    peer.report("beispiel/aussen/tele/LWT", "Online").await;
    until(&hub, "back", |hub| hub.state("aussen").unwrap().available).await;

    // A json light as slider: brightness both ways.
    peer.report("homeassistant/light/decke/config", FOREIGN_LIGHT)
        .await;
    assert_eq!(peer.accept_subscribe().await, ["z2m/decke"]);
    peer.report("z2m/decke", r#"{"state":"ON","brightness":127}"#)
        .await;
    until(&hub, "the light's brightness is the level", |hub| {
        hub.state("decke").unwrap().value == Value::Level(50)
    })
    .await;
    hub.set("decke", Value::Level(100)).unwrap();
    let (topic, payload) = peer.published().await;
    assert_eq!(topic, "z2m/decke/set");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&payload).unwrap(),
        serde_json::json!({"state": "ON", "brightness": 254})
    );

    // After a reconnect the discovered topics are subscribed at once.
    drop(peer);
    until(&hub, "unavailable without the broker", |hub| {
        !hub.state("aussen").unwrap().available
    })
    .await;
    let mut peer = broker.accept().await;
    peer.accept_connect().await;
    assert_eq!(
        peer.accept_subscribe().await,
        [
            "beispiel/aussen/tele/LWT",
            "beispiel/aussen/tele/STATE",
            "homeassistant/+/+/+/config",
            "homeassistant/+/+/config",
            "z2m/decke",
        ]
    );
    until(&hub, "available again with what was seen", |hub| {
        hub.state("aussen").unwrap().available
    })
    .await;

    // An empty config removes the device.
    peer.report("homeassistant/switch/node/aussen/config", "")
        .await;
    until(&hub, "removed device is unavailable", |hub| {
        !hub.state("aussen").unwrap().available
    })
    .await;
    assert!(hub.set("aussen", Value::On(true)).is_err());
    assert!(hub.state("decke").unwrap().available, "the other one stays");
    mqtt.abort();
}

#[tokio::test]
async fn a_config_that_does_not_fit_leaves_the_control_unavailable() {
    let broker = FakeBroker::bind().await;
    let hub = hub(&[discovered("aussen", "slider", "beispiel_aussenlicht")]);
    let config = MqttConfig {
        broker: Some(broker.address()),
        discovery_prefix: Some("carnine/test/ha".into()),
        ..MqttConfig::default()
    };
    let mqtt = start(&config, Arc::clone(&hub), QUICK).expect("connects");
    let mut peer = broker.accept().await;
    peer.accept_connect().await;
    assert_eq!(
        peer.accept_subscribe().await,
        ["carnine/test/ha/+/+/+/config", "carnine/test/ha/+/+/config"]
    );
    // A switch for a slider control: nothing to subscribe, stays grey.
    peer.report("carnine/test/ha/switch/aussen/config", FOREIGN_SWITCH)
        .await;
    peer.report("carnine/test/ha/switch/aussen/config", "{")
        .await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!hub.state("aussen").unwrap().available);
    assert!(hub.set("aussen", Value::Level(10)).is_err());
    mqtt.abort();
}

#[test]
fn discovery_controls_are_checked() {
    use crate::controls::{Binding, Control};
    let mut given = discovered("aussen", "switch", " beispiel_aussenlicht ");
    given.state_path = Some("POWER".into());
    assert_eq!(
        Control::from_config(&given).unwrap().binding,
        Binding::Discovered {
            discovery_id: "beispiel_aussenlicht".into(),
            state_path: Some("POWER".into()),
        }
    );
    assert!(
        !Control::from_config(&given).unwrap().restore,
        "never restored"
    );
    let broken = |change: fn(&mut ControlConfig), says: &str| {
        let mut entry = discovered("aussen", "switch", "beispiel_aussenlicht");
        change(&mut entry);
        let error = Control::from_config(&entry).unwrap_err();
        assert!(error.contains(says), "{error}");
    };
    broken(
        |entry| entry.topic = Some("a/set".into()),
        "come from the device",
    );
    broken(
        |entry| entry.payload_on = Some("1".into()),
        "come from the device",
    );
    broken(|entry| entry.restore = Some(true), "restore");
    broken(
        |entry| entry.discovery_id = Some(" ".into()),
        "discovery_id",
    );
    broken(
        |entry| entry.discovery_id = Some("a/b".into()),
        "discovery_id",
    );
    let mut by_hand = entry("licht", "switch", "car/light/set", None);
    by_hand.state_path = Some("POWER".into());
    assert!(Control::from_config(&by_hand)
        .unwrap_err()
        .contains("only for controls with discovery_id"));
}

/// Michael 13.12. ("Weg 2"): a discovered device is available while it says
/// online, shows its last known value until it reports, and a cleared
/// retained state keeps that value instead of greying it out.
#[test]
fn discovered_devices_show_the_last_known_value_until_they_report() {
    let path = std::env::temp_dir().join(format!(
        "carnine-mqtt-discovered-{}.sqlite3",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let entries = [discovered("aussen", "switch", "beispiel_aussenlicht")];
    let config_topic = "homeassistant/switch/node/aussen/config";
    let open = || {
        ControlHub::new(
            &entries,
            Box::new(|_| Err(io::Error::other("no bus in this test"))),
            Box::new(|_, _| Err(io::Error::other("no GPIO in this test"))),
            Some(path.clone()),
        )
    };
    {
        let hub = open();
        hub.mqtt_connected(true);
        hub.mqtt_discovery_config(config_topic, "switch", "aussen", FOREIGN_SWITCH.as_bytes());
        hub.mqtt_message("beispiel/aussen/tele/LWT", b"Online");
        hub.mqtt_message("beispiel/aussen/tele/STATE", br#"{"POWER":"ON"}"#);
        assert_eq!(hub.state("aussen").unwrap().value, Value::On(true));
        // The device clears its retained state: the value stays, still available.
        hub.mqtt_message("beispiel/aussen/tele/STATE", b"");
        let state = hub.state("aussen").unwrap();
        assert_eq!(state.value, Value::On(true));
        assert!(state.available);
        hub.mqtt_message("beispiel/aussen/tele/LWT", b"Offline");
        assert!(
            !hub.state("aussen").unwrap().available,
            "offline greys it out"
        );
    }
    // A restart shows the reported value before any report, nothing sent.
    let hub = open();
    assert_eq!(hub.state("aussen").unwrap().value, Value::On(true));
    hub.mqtt_connected(true);
    assert!(!hub.state("aussen").unwrap().available, "no config yet");
    hub.mqtt_discovery_config(config_topic, "switch", "aussen", FOREIGN_SWITCH.as_bytes());
    hub.mqtt_message("beispiel/aussen/tele/LWT", b"Online");
    let state = hub.state("aussen").unwrap();
    assert!(state.available, "online is enough, no report needed");
    assert_eq!(state.value, Value::On(true));
    let _ = std::fs::remove_file(&path);
}
