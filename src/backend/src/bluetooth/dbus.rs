//! BlueZ over D-Bus (#225): the [`Bluez`] trait on the system bus, the
//! pairing agent (`org.bluez.Agent1`) and BlueZ's signals as
//! [`BluezSignal`]s. The rules live in the manager; this file only
//! translates, so the parts that can be tested without bluetoothd (paths,
//! properties, signals, the agent's answers) are plain functions.

use std::collections::HashMap;
use std::sync::Mutex;

use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use tokio::sync::{mpsc, oneshot};
use tracing::{debug, info, warn};
use zbus::fdo::ObjectManagerProxy;
use zbus::message::Type;
use zbus::proxy::CacheProperties;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue};
use zbus::{Connection, MatchRule, MessageStream};

use super::api::{AdapterInfo, AgentRequest, Bluez, BluezSignal, DeviceInfo};

const SERVICE: &str = "org.bluez";
const ADAPTER: &str = "org.bluez.Adapter1";
const DEVICE: &str = "org.bluez.Device1";
/// Where our agent lives on the bus.
pub const AGENT_PATH: &str = "/de/carnine/bluetooth/agent";
/// Six digits shown on both sides, a yes or no on each.
const AGENT_CAPABILITY: &str = "DisplayYesNo";

#[zbus::proxy(interface = "org.bluez.Adapter1", default_service = "org.bluez")]
trait Adapter1 {
    fn remove_device(&self, device: &ObjectPath<'_>) -> zbus::Result<()>;
    #[zbus(property)]
    fn address(&self) -> zbus::Result<String>;
    #[zbus(property)]
    fn powered(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn set_powered(&self, value: bool) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_alias(&self, value: &str) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_pairable(&self, value: bool) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_pairable_timeout(&self, value: u32) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_discoverable(&self, value: bool) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_discoverable_timeout(&self, value: u32) -> zbus::Result<()>;
}

#[zbus::proxy(interface = "org.bluez.Device1", default_service = "org.bluez")]
trait Device1 {
    fn connect(&self) -> zbus::Result<()>;
    #[zbus(property)]
    fn set_trusted(&self, value: bool) -> zbus::Result<()>;
}

#[zbus::proxy(
    interface = "org.bluez.AgentManager1",
    default_service = "org.bluez",
    default_path = "/org/bluez"
)]
trait AgentManager1 {
    fn register_agent(&self, agent: &ObjectPath<'_>, capability: &str) -> zbus::Result<()>;
    fn request_default_agent(&self, agent: &ObjectPath<'_>) -> zbus::Result<()>;
    fn unregister_agent(&self, agent: &ObjectPath<'_>) -> zbus::Result<()>;
}

type Properties = HashMap<String, OwnedValue>;
type Objects = HashMap<OwnedObjectPath, HashMap<String, Properties>>;

/// `/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF` → `AA:BB:CC:DD:EE:FF`; `None`
/// for anything that is not a device.
pub(crate) fn address_from_path(path: &str) -> Option<String> {
    let last = path.rsplit('/').next()?;
    let hex = last.strip_prefix("dev_")?;
    let parts: Vec<&str> = hex.split('_').collect();
    let valid = parts.len() == 6
        && parts
            .iter()
            .all(|part| part.len() == 2 && part.chars().all(|c| c.is_ascii_hexdigit()));
    valid.then(|| parts.join(":").to_ascii_uppercase())
}

/// The device's path below `adapter`.
pub(crate) fn device_path(adapter: &str, address: &str) -> String {
    format!(
        "{adapter}/dev_{}",
        address.to_ascii_uppercase().replace(':', "_")
    )
}

fn bool_property(properties: &Properties, name: &str) -> Option<bool> {
    properties
        .get(name)
        .and_then(|value| bool::try_from(value).ok())
}

fn string_property(properties: &Properties, name: &str) -> Option<String> {
    properties
        .get(name)
        .and_then(|value| String::try_from(value.try_clone().ok()?).ok())
}

/// A Device1's properties as the manager sees them.
pub(crate) fn device_info(address: &str, properties: &Properties) -> DeviceInfo {
    // Alias is the name the phone gave or the user set, else the address.
    let name = string_property(properties, "Alias")
        .or_else(|| string_property(properties, "Name"))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| address.to_owned());
    DeviceInfo {
        address: address.to_owned(),
        name,
        paired: bool_property(properties, "Paired").unwrap_or(false),
        trusted: bool_property(properties, "Trusted").unwrap_or(false),
        connected: bool_property(properties, "Connected").unwrap_or(false),
    }
}

/// The first adapter's path in `GetManagedObjects`, the lowest when there
/// are several (hci0 before hci1).
fn first_adapter(objects: &Objects) -> Option<(&OwnedObjectPath, &Properties)> {
    objects
        .iter()
        .filter_map(|(path, interfaces)| interfaces.get(ADAPTER).map(|props| (path, props)))
        .min_by(|a, b| a.0.as_str().cmp(b.0.as_str()))
}

/// The devices below `adapter`.
fn devices_below(objects: &Objects, adapter: &str) -> Vec<DeviceInfo> {
    let prefix = format!("{adapter}/");
    let mut devices: Vec<DeviceInfo> = objects
        .iter()
        .filter(|(path, _)| path.as_str().starts_with(&prefix))
        .filter_map(|(path, interfaces)| {
            let properties = interfaces.get(DEVICE)?;
            let address = address_from_path(path.as_str())?;
            Some(device_info(&address, properties))
        })
        .collect();
    devices.sort_by(|a, b| a.address.cmp(&b.address));
    devices
}

/// `InterfacesAdded`: an adapter appearing matters, devices do not (they
/// show up while scanning and say nothing yet).
pub(crate) fn signal_from_added(interfaces: &[&str]) -> Option<BluezSignal> {
    interfaces
        .contains(&ADAPTER)
        .then_some(BluezSignal::AdapterAdded)
}

/// `InterfacesRemoved`.
pub(crate) fn signal_from_removed(interfaces: &[&str]) -> Option<BluezSignal> {
    interfaces
        .contains(&ADAPTER)
        .then_some(BluezSignal::AdapterRemoved)
}

/// `PropertiesChanged` on a device: paired, connected, disconnected. One
/// signal can carry several; Paired comes first so the manager trusts the
/// phone before it hears it connected.
pub(crate) fn signals_from_changed(
    path: &str,
    interface: &str,
    changed: &Properties,
) -> Vec<BluezSignal> {
    let mut signals = Vec::new();
    if interface != DEVICE {
        return signals;
    }
    let Some(address) = address_from_path(path) else {
        return signals;
    };
    if bool_property(changed, "Paired") == Some(true) {
        signals.push(BluezSignal::Paired {
            address: address.clone(),
        });
    }
    match bool_property(changed, "Connected") {
        Some(true) => signals.push(BluezSignal::Connected { address }),
        Some(false) => signals.push(BluezSignal::Disconnected { address }),
        None => {}
    }
    signals
}

/// `NameOwnerChanged` of `org.bluez`: bluetoothd gone is the adapter gone.
/// Its return is told by `InterfacesAdded` of the adapter.
pub(crate) fn signal_from_owner_change(name: &str, new_owner: &str) -> Option<BluezSignal> {
    (name == SERVICE && new_owner.is_empty()).then_some(BluezSignal::AdapterRemoved)
}

/// BlueZ on the system bus.
pub struct DbusBluez {
    connection: Connection,
    /// The adapter's path, found by `adapter()`.
    adapter: Mutex<Option<String>>,
}

impl DbusBluez {
    pub fn new(connection: Connection) -> Self {
        Self {
            connection,
            adapter: Mutex::new(None),
        }
    }

    async fn objects(&self) -> Result<Objects> {
        let manager = ObjectManagerProxy::builder(&self.connection)
            .destination(SERVICE)?
            .path("/")?
            .build()
            .await?;
        let objects = manager.get_managed_objects().await?;
        Ok(objects
            .into_iter()
            .map(|(path, interfaces)| {
                let interfaces = interfaces
                    .into_iter()
                    .map(|(name, properties)| (name.to_string(), properties))
                    .collect();
                (path, interfaces)
            })
            .collect())
    }

    fn adapter_path(&self) -> Result<String> {
        self.adapter
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| anyhow!("no Bluetooth adapter"))
    }

    async fn adapter_proxy(&self) -> Result<Adapter1Proxy<'static>> {
        let path = self.adapter_path()?;
        Ok(Adapter1Proxy::builder(&self.connection)
            .path(path)?
            .cache_properties(CacheProperties::No)
            .build()
            .await?)
    }

    async fn device_proxy(&self, address: &str) -> Result<Device1Proxy<'static>> {
        let path = device_path(&self.adapter_path()?, address);
        Ok(Device1Proxy::builder(&self.connection)
            .path(path)?
            .cache_properties(CacheProperties::No)
            .build()
            .await?)
    }

    async fn agent_manager(&self) -> Result<AgentManager1Proxy<'static>> {
        Ok(AgentManager1Proxy::builder(&self.connection)
            .cache_properties(CacheProperties::No)
            .build()
            .await?)
    }
}

impl Bluez for DbusBluez {
    async fn adapter(&self) -> Result<Option<AdapterInfo>> {
        let objects = self.objects().await?;
        let found = first_adapter(&objects).map(|(path, properties)| {
            let info = AdapterInfo {
                address: string_property(properties, "Address").unwrap_or_default(),
                powered: bool_property(properties, "Powered").unwrap_or(false),
            };
            (path.as_str().to_owned(), info)
        });
        let (path, info) = found.unzip();
        *self.adapter.lock().unwrap() = path;
        Ok(info)
    }

    async fn set_powered(&self, on: bool) -> Result<()> {
        Ok(self.adapter_proxy().await?.set_powered(on).await?)
    }

    async fn set_alias(&self, name: &str) -> Result<()> {
        Ok(self.adapter_proxy().await?.set_alias(name).await?)
    }

    async fn set_pairing_window(&self, open: bool, seconds: u32) -> Result<()> {
        let adapter = self.adapter_proxy().await?;
        if open {
            // Timeouts first: BlueZ starts the clock when the switch flips.
            adapter.set_pairable_timeout(seconds).await?;
            adapter.set_discoverable_timeout(seconds).await?;
            adapter.set_pairable(true).await?;
            adapter.set_discoverable(true).await?;
        } else {
            adapter.set_discoverable(false).await?;
            adapter.set_pairable(false).await?;
        }
        Ok(())
    }

    async fn register_agent(&self) -> Result<()> {
        let path = ObjectPath::try_from(AGENT_PATH)?;
        let manager = self.agent_manager().await?;
        manager.register_agent(&path, AGENT_CAPABILITY).await?;
        manager.request_default_agent(&path).await?;
        Ok(())
    }

    async fn unregister_agent(&self) -> Result<()> {
        let path = ObjectPath::try_from(AGENT_PATH)?;
        Ok(self.agent_manager().await?.unregister_agent(&path).await?)
    }

    async fn devices(&self) -> Result<Vec<DeviceInfo>> {
        let objects = self.objects().await?;
        // Asked before the manager read the adapter (the phone's name right
        // after a start, carnine-pc 04.12.2026): find it here.
        let adapter = match self.adapter_path() {
            Ok(adapter) => adapter,
            Err(_) => first_adapter(&objects)
                .map(|(path, _)| path.as_str().to_owned())
                .ok_or_else(|| anyhow!("no Bluetooth adapter"))?,
        };
        Ok(devices_below(&objects, &adapter))
    }

    async fn set_trusted(&self, address: &str, trusted: bool) -> Result<()> {
        Ok(self
            .device_proxy(address)
            .await?
            .set_trusted(trusted)
            .await?)
    }

    async fn remove_device(&self, address: &str) -> Result<()> {
        let path = device_path(&self.adapter_path()?, address);
        let path = ObjectPath::try_from(path.as_str())?;
        Ok(self.adapter_proxy().await?.remove_device(&path).await?)
    }

    async fn connect(&self, address: &str) -> Result<()> {
        Ok(self.device_proxy(address).await?.connect().await?)
    }
}

/// What the agent answers BlueZ with when the answer is no.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.bluez.Error")]
pub enum AgentError {
    #[zbus(error)]
    ZBus(zbus::Error),
    Rejected(String),
    Canceled(String),
}

/// `org.bluez.Agent1`: hands each request to the manager and waits for its
/// answer. Everything that is not a passkey comparison or a service of a
/// known phone is refused here already.
pub struct Agent {
    requests: mpsc::Sender<AgentRequest>,
}

impl Agent {
    pub fn new(requests: mpsc::Sender<AgentRequest>) -> Self {
        Self { requests }
    }

    async fn ask(
        &self,
        request: AgentRequest,
        answer: oneshot::Receiver<bool>,
    ) -> Result<(), AgentError> {
        if self.requests.send(request).await.is_err() {
            return Err(AgentError::Rejected("Bluetooth is shutting down".into()));
        }
        match answer.await {
            Ok(true) => Ok(()),
            Ok(false) => Err(AgentError::Rejected("refused".into())),
            Err(_) => Err(AgentError::Canceled("no answer".into())),
        }
    }
}

fn path_address(device: &ObjectPath<'_>) -> Result<String, AgentError> {
    address_from_path(device.as_str()).ok_or_else(|| AgentError::Rejected("not a device".into()))
}

#[zbus::interface(name = "org.bluez.Agent1")]
impl Agent {
    async fn release(&self) {
        debug!("bluetooth: BlueZ released the agent");
    }

    async fn request_confirmation(
        &self,
        device: ObjectPath<'_>,
        passkey: u32,
    ) -> Result<(), AgentError> {
        let address = path_address(&device)?;
        let (reply, answer) = oneshot::channel();
        self.ask(
            AgentRequest::Confirm {
                address,
                passkey,
                reply,
            },
            answer,
        )
        .await
    }

    async fn authorize_service(
        &self,
        device: ObjectPath<'_>,
        uuid: String,
    ) -> Result<(), AgentError> {
        let address = path_address(&device)?;
        let (reply, answer) = oneshot::channel();
        self.ask(
            AgentRequest::AuthorizeService {
                address,
                uuid,
                reply,
            },
            answer,
        )
        .await
    }

    /// Just Works: pairing without comparing anything is never accepted.
    async fn request_authorization(&self, device: ObjectPath<'_>) -> Result<(), AgentError> {
        info!(device = %device.as_str(), "bluetooth: pairing without a passkey refused");
        Err(AgentError::Rejected("passkey comparison required".into()))
    }

    /// Legacy PIN pairing; Secure Connections only never gets here.
    async fn request_pin_code(&self, device: ObjectPath<'_>) -> Result<String, AgentError> {
        info!(device = %device.as_str(), "bluetooth: PIN pairing refused");
        Err(AgentError::Rejected("PIN pairing not supported".into()))
    }

    async fn display_pin_code(
        &self,
        device: ObjectPath<'_>,
        _pincode: String,
    ) -> Result<(), AgentError> {
        info!(device = %device.as_str(), "bluetooth: PIN pairing refused");
        Err(AgentError::Rejected("PIN pairing not supported".into()))
    }

    /// Typing a passkey on the car is not offered (DisplayYesNo).
    async fn request_passkey(&self, device: ObjectPath<'_>) -> Result<u32, AgentError> {
        info!(device = %device.as_str(), "bluetooth: passkey entry refused");
        Err(AgentError::Rejected("passkey entry not supported".into()))
    }

    async fn display_passkey(&self, _device: ObjectPath<'_>, _passkey: u32, _entered: u16) {}

    async fn cancel(&self) {
        let _ = self.requests.send(AgentRequest::Cancel).await;
    }
}

/// Serves the agent at [`AGENT_PATH`]; the manager registers it with BlueZ
/// only while the pairing window is open.
pub async fn serve_agent(
    connection: &Connection,
    requests: mpsc::Sender<AgentRequest>,
) -> Result<()> {
    connection
        .object_server()
        .at(AGENT_PATH, Agent::new(requests))
        .await
        .context("serving the Bluetooth agent")?;
    Ok(())
}

/// Forwards BlueZ's signals until the bus connection ends.
pub fn spawn_signals(connection: Connection, signals: mpsc::Sender<BluezSignal>) {
    tokio::spawn(async move {
        if let Err(error) = forward_signals(&connection, &signals).await {
            warn!(error = %format!("{error:#}"), "bluetooth: BlueZ signals stopped");
        }
    });
}

async fn forward_signals(
    connection: &Connection,
    signals: &mpsc::Sender<BluezSignal>,
) -> Result<()> {
    let bluez_rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SERVICE)?
        .path_namespace("/org/bluez")?
        .build();
    // The ObjectManager signals come from "/".
    let root_rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SERVICE)?
        .path("/")?
        .interface("org.freedesktop.DBus.ObjectManager")?
        .build();
    let owner_rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender("org.freedesktop.DBus")?
        .member("NameOwnerChanged")?
        .arg(0, SERVICE)?
        .build();
    let bluez = MessageStream::for_match_rule(bluez_rule, connection, Some(64)).await?;
    let root = MessageStream::for_match_rule(root_rule, connection, Some(16)).await?;
    let owner = MessageStream::for_match_rule(owner_rule, connection, Some(8)).await?;
    let mut messages =
        futures_util::stream::select(futures_util::stream::select(bluez, root), owner);
    info!("bluetooth: listening to BlueZ");
    while let Some(message) = messages.next().await {
        let message = message?;
        for signal in translate(&message) {
            debug!(?signal, "bluetooth: BlueZ signal");
            if signals.send(signal).await.is_err() {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// One D-Bus signal as the manager's signals; unreadable ones are skipped.
fn translate(message: &zbus::Message) -> Vec<BluezSignal> {
    let header = message.header();
    let Some(member) = header.member() else {
        return Vec::new();
    };
    let body = message.body();
    match member.as_str() {
        "InterfacesAdded" => body
            .deserialize::<(OwnedObjectPath, HashMap<String, Properties>)>()
            .ok()
            .and_then(|(_, interfaces)| {
                let names: Vec<&str> = interfaces.keys().map(String::as_str).collect();
                signal_from_added(&names)
            })
            .into_iter()
            .collect(),
        "InterfacesRemoved" => body
            .deserialize::<(OwnedObjectPath, Vec<String>)>()
            .ok()
            .and_then(|(_, interfaces)| {
                let names: Vec<&str> = interfaces.iter().map(String::as_str).collect();
                signal_from_removed(&names)
            })
            .into_iter()
            .collect(),
        "PropertiesChanged" => {
            let Some(path) = header.path() else {
                return Vec::new();
            };
            body.deserialize::<(String, Properties, Vec<String>)>()
                .map(|(interface, changed, _)| {
                    signals_from_changed(path.as_str(), &interface, &changed)
                })
                .unwrap_or_default()
        }
        "NameOwnerChanged" => body
            .deserialize::<(String, String, String)>()
            .ok()
            .and_then(|(name, _, new_owner)| signal_from_owner_change(&name, &new_owner))
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "dbus_tests.rs"]
mod tests;
