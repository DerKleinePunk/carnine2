//! The phone's sound as bluealsa offers it (#225). bluealsa 4.x exports
//! each audio stream as an `org.bluealsa.PCM1` object through the standard
//! ObjectManager at `/org/bluealsa` (the plan's `PCMAdded` is the 3.x
//! name). For music from the phone that is transport `A2DP-sink`, mode
//! `source`: bluealsa produces it, the backend captures it from the ALSA
//! device named by [`alsa_device`].

use std::collections::HashMap;

use anyhow::Result;
use futures_util::StreamExt;
use tokio::sync::mpsc;
use tracing::{debug, info, warn};
use zbus::fdo::ObjectManagerProxy;
use zbus::message::Type;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};
use zbus::{Connection, MatchRule, MessageStream};

use super::dbus::address_from_path;

const SERVICE: &str = "org.bluealsa";
const ROOT: &str = "/org/bluealsa";
const PCM: &str = "org.bluealsa.PCM1";

type Properties = HashMap<String, OwnedValue>;

/// A phone's music stream bluealsa has ready.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhonePcm {
    /// bluealsa's object path, which [`PcmEvent::Removed`] names.
    pub path: String,
    /// The phone's Bluetooth address.
    pub address: String,
    /// Samples per second, 44100 or 48000 with SBC.
    pub rate: u32,
    pub channels: u8,
    /// Sound is flowing: the phone plays. A connected phone has its PCM
    /// all the time; only a running one is music.
    pub running: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PcmEvent {
    Added(PhonePcm),
    Removed {
        path: String,
    },
    /// The phone started or stopped sending sound.
    Running {
        path: String,
        running: bool,
    },
    /// bluealsa left the bus: every stream is gone.
    AllRemoved,
}

/// The ALSA device to capture `pcm` from (libasound2-plugin-bluez).
pub fn alsa_device(pcm: &PhonePcm) -> String {
    format!("bluealsa:DEV={},PROFILE=a2dp,SRV={SERVICE}", pcm.address)
}

fn string(properties: &Properties, name: &str) -> Option<String> {
    properties
        .get(name)
        .and_then(|value| String::try_from(value.try_clone().ok()?).ok())
}

/// A PCM1 object's properties as a phone stream, `None` for anything that
/// is not music coming from a phone.
pub(crate) fn phone_pcm(path: &str, properties: &Properties) -> Option<PhonePcm> {
    if string(properties, "Transport")?.as_str() != "A2DP-sink"
        || string(properties, "Mode")?.as_str() != "source"
    {
        return None;
    }
    let device = properties
        .get("Device")
        .and_then(|value| OwnedObjectPath::try_from(value.try_clone().ok()?).ok())?;
    let address = address_from_path(device.as_str())?;
    let rate = properties
        .get("Sampling")
        .and_then(|value| u32::try_from(value).ok())?;
    let channels = properties
        .get("Channels")
        .and_then(|value| u8::try_from(value).ok())?;
    (rate > 0 && channels > 0).then(|| PhonePcm {
        path: path.to_owned(),
        address,
        rate,
        channels,
        running: properties
            .get("Running")
            .and_then(|value| bool::try_from(value).ok())
            .unwrap_or(false),
    })
}

/// Phone streams in a `GetManagedObjects` answer.
pub(crate) fn phone_pcms(objects: &HashMap<String, HashMap<String, Properties>>) -> Vec<PhonePcm> {
    let mut pcms: Vec<PhonePcm> = objects
        .iter()
        .filter_map(|(path, interfaces)| phone_pcm(path, interfaces.get(PCM)?))
        .collect();
    pcms.sort_by(|a, b| a.path.cmp(&b.path));
    pcms
}

/// Watches bluealsa and sends its phone streams, the ones already there
/// first. Ends when the bus connection does.
pub fn spawn_watch(connection: Connection, events: mpsc::Sender<PcmEvent>) {
    tokio::spawn(async move {
        if let Err(error) = watch(&connection, &events).await {
            warn!(error = %format!("{error:#}"), "bluetooth: bluealsa watch stopped");
        }
    });
}

async fn watch(connection: &Connection, events: &mpsc::Sender<PcmEvent>) -> Result<()> {
    let object_rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SERVICE)?
        .path(ROOT)?
        .interface("org.freedesktop.DBus.ObjectManager")?
        .build();
    let owner_rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender("org.freedesktop.DBus")?
        .member("NameOwnerChanged")?
        .arg(0, SERVICE)?
        .build();
    let property_rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SERVICE)?
        .path_namespace(ROOT)?
        .interface("org.freedesktop.DBus.Properties")?
        .member("PropertiesChanged")?
        .build();
    // Subscribe before asking, so nothing falls between the two.
    let objects = MessageStream::for_match_rule(object_rule, connection, Some(16)).await?;
    let owner = MessageStream::for_match_rule(owner_rule, connection, Some(8)).await?;
    let properties = MessageStream::for_match_rule(property_rule, connection, Some(32)).await?;
    let mut messages =
        futures_util::stream::select(futures_util::stream::select(objects, owner), properties);
    for pcm in existing(connection).await {
        if events.send(PcmEvent::Added(pcm)).await.is_err() {
            return Ok(());
        }
    }
    info!("bluetooth: watching bluealsa");
    while let Some(message) = messages.next().await {
        for event in translate(&message?) {
            debug!(?event, "bluetooth: bluealsa");
            if events.send(event).await.is_err() {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// What bluealsa has now; nothing when it is not running.
async fn existing(connection: &Connection) -> Vec<PhonePcm> {
    let result = async {
        let manager = ObjectManagerProxy::builder(connection)
            .destination(SERVICE)?
            .path(ROOT)?
            .build()
            .await?;
        let objects = manager.get_managed_objects().await?;
        let objects: HashMap<String, HashMap<String, Properties>> = objects
            .into_iter()
            .map(|(path, interfaces)| {
                let interfaces = interfaces
                    .into_iter()
                    .map(|(name, properties)| (name.to_string(), properties))
                    .collect();
                (path.to_string(), interfaces)
            })
            .collect();
        anyhow::Ok(phone_pcms(&objects))
    }
    .await;
    result.unwrap_or_else(|error| {
        debug!(error = %format!("{error:#}"), "bluetooth: bluealsa not running yet");
        Vec::new()
    })
}

fn translate(message: &zbus::Message) -> Vec<PcmEvent> {
    let header = message.header();
    let Some(member) = header.member() else {
        return Vec::new();
    };
    let body = message.body();
    match member.as_str() {
        "InterfacesAdded" => body
            .deserialize::<(OwnedObjectPath, HashMap<String, Properties>)>()
            .ok()
            .and_then(|(path, interfaces)| phone_pcm(path.as_str(), interfaces.get(PCM)?))
            .map(PcmEvent::Added)
            .into_iter()
            .collect(),
        "InterfacesRemoved" => body
            .deserialize::<(OwnedObjectPath, Vec<String>)>()
            .ok()
            .and_then(|(path, interfaces)| removed(path.as_str(), &interfaces))
            .into_iter()
            .collect(),
        "PropertiesChanged" => {
            let Some(path) = header.path() else {
                return Vec::new();
            };
            body.deserialize::<(String, Properties, Vec<String>)>()
                .ok()
                .and_then(|(interface, changed, _)| {
                    running_changed(path.as_str(), &interface, &changed)
                })
                .into_iter()
                .collect()
        }
        "NameOwnerChanged" => body
            .deserialize::<(String, String, String)>()
            .ok()
            .and_then(|(name, _, new_owner)| {
                (name == SERVICE && new_owner.is_empty()).then_some(PcmEvent::AllRemoved)
            })
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

/// `PropertiesChanged` of a PCM: the phone started or stopped playing.
pub(crate) fn running_changed(
    path: &str,
    interface: &str,
    changed: &Properties,
) -> Option<PcmEvent> {
    if interface != PCM {
        return None;
    }
    let running = changed
        .get("Running")
        .and_then(|value| bool::try_from(value).ok())?;
    Some(PcmEvent::Running {
        path: path.to_owned(),
        running,
    })
}

/// `InterfacesRemoved`: a PCM gone. Which kind it was no longer shows, so
/// every PCM is reported; the receiver ignores paths it does not play.
pub(crate) fn removed(path: &str, interfaces: &[String]) -> Option<PcmEvent> {
    interfaces
        .iter()
        .any(|interface| interface == PCM)
        .then(|| PcmEvent::Removed {
            path: path.to_owned(),
        })
}

#[cfg(test)]
mod tests {
    use zbus::zvariant::{ObjectPath, Value};

    use super::*;

    const PCM_PATH: &str = "/org/bluealsa/hci0/dev_AA_BB_CC_DD_EE_0F/a2dpsnk/source";

    fn props(transport: &str, mode: &str) -> Properties {
        let entries: Vec<(&str, Value<'_>)> = vec![
            (
                "Device",
                Value::from(ObjectPath::try_from("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F").unwrap()),
            ),
            ("Transport", Value::from(transport)),
            ("Mode", Value::from(mode)),
            ("Sampling", Value::from(44_100u32)),
            ("Channels", Value::from(2u8)),
            ("Format", Value::from(0x8210u16)),
        ];
        entries
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value.try_into().unwrap()))
            .collect()
    }

    fn phone() -> PhonePcm {
        PhonePcm {
            path: PCM_PATH.into(),
            address: "AA:BB:CC:DD:EE:0F".into(),
            rate: 44_100,
            channels: 2,
            running: false,
        }
    }

    #[test]
    fn music_from_a_phone_is_a_phone_stream() {
        assert_eq!(
            phone_pcm(PCM_PATH, &props("A2DP-sink", "source")),
            Some(phone())
        );
    }

    #[test]
    fn other_streams_are_not() {
        assert_eq!(phone_pcm(PCM_PATH, &props("A2DP-source", "sink")), None);
        assert_eq!(phone_pcm(PCM_PATH, &props("A2DP-sink", "sink")), None);
        assert_eq!(phone_pcm(PCM_PATH, &props("HFP-AG", "source")), None);
        let mut no_rate = props("A2DP-sink", "source");
        no_rate.remove("Sampling");
        assert_eq!(phone_pcm(PCM_PATH, &no_rate), None);
        let mut zero = props("A2DP-sink", "source");
        zero.insert("Channels".into(), Value::from(0u8).try_into().unwrap());
        assert_eq!(phone_pcm(PCM_PATH, &zero), None);
        let mut no_device = props("A2DP-sink", "source");
        no_device.insert(
            "Device".into(),
            Value::from(ObjectPath::try_from("/org/bluez/hci0").unwrap())
                .try_into()
                .unwrap(),
        );
        assert_eq!(phone_pcm(PCM_PATH, &no_device), None);
    }

    #[test]
    fn the_managed_objects_give_the_phone_streams() {
        let mut objects = HashMap::new();
        objects.insert(
            PCM_PATH.to_string(),
            HashMap::from([(PCM.to_string(), props("A2DP-sink", "source"))]),
        );
        objects.insert(
            "/org/bluealsa/hci0/dev_11_22_33_44_55_66/a2dpsrc/sink".to_string(),
            HashMap::from([(PCM.to_string(), props("A2DP-source", "sink"))]),
        );
        objects.insert(
            "/org/bluealsa".to_string(),
            HashMap::from([("org.bluealsa.Manager1".to_string(), Properties::new())]),
        );
        assert_eq!(phone_pcms(&objects), [phone()]);
    }

    #[test]
    fn a_removed_pcm_is_reported_by_its_path() {
        assert_eq!(
            removed(PCM_PATH, &[PCM.to_string()]),
            Some(PcmEvent::Removed {
                path: PCM_PATH.into()
            })
        );
        assert_eq!(
            removed(PCM_PATH, &["org.bluealsa.RFCOMM1".to_string()]),
            None
        );
    }

    fn changed(name: &str, value: Value<'_>) -> Properties {
        [(name.to_string(), value.try_into().unwrap())]
            .into_iter()
            .collect()
    }

    #[test]
    fn a_playing_phone_is_running() {
        let mut properties = props("A2DP-sink", "source");
        properties.insert("Running".into(), Value::from(true).try_into().unwrap());
        assert!(phone_pcm(PCM_PATH, &properties).unwrap().running);
    }

    #[test]
    fn running_changes_of_a_pcm_are_events() {
        for running in [true, false] {
            assert_eq!(
                running_changed(PCM_PATH, PCM, &changed("Running", Value::from(running))),
                Some(PcmEvent::Running {
                    path: PCM_PATH.into(),
                    running
                })
            );
        }
        let volume = changed("Volume", Value::from(0x7f7fu16));
        assert_eq!(running_changed(PCM_PATH, PCM, &volume), None);
        let elsewhere = changed("Running", Value::from(true));
        assert_eq!(
            running_changed(PCM_PATH, "org.bluealsa.RFCOMM1", &elsewhere),
            None
        );
    }

    #[test]
    fn the_alsa_device_names_the_phone() {
        assert_eq!(
            alsa_device(&phone()),
            "bluealsa:DEV=AA:BB:CC:DD:EE:0F,PROFILE=a2dp,SRV=org.bluealsa"
        );
    }
}
