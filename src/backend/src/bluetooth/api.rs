//! What the Bluetooth manager needs from BlueZ, behind a trait so the
//! pairing rules are tested without a radio (#225). The D-Bus side is in
//! `dbus.rs`; tests use a fake.

use std::future::Future;

use anyhow::Result;
use tokio::sync::oneshot;

/// A device BlueZ knows, as far as the manager cares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    /// `AA:BB:CC:DD:EE:FF`.
    pub address: String,
    /// The phone's name, or the address when it has none.
    pub name: String,
    pub paired: bool,
    pub trusted: bool,
    pub connected: bool,
}

/// The adapter, when there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterInfo {
    pub address: String,
    pub powered: bool,
}

/// What BlueZ tells on its own, from its D-Bus signals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BluezSignal {
    /// An adapter appeared (bluetoothd started, USB adapter plugged in).
    AdapterAdded,
    /// The adapter is gone (bluetoothd stopped or crashed).
    AdapterRemoved,
    /// A device finished pairing.
    Paired {
        address: String,
    },
    Connected {
        address: String,
    },
    Disconnected {
        address: String,
    },
}

/// A call of BlueZ on the agent (`org.bluez.Agent1`), with the answer it
/// waits for. `true` accepts, `false` rejects.
#[derive(Debug)]
pub enum AgentRequest {
    /// `RequestConfirmation`: the passkey both sides show.
    Confirm {
        address: String,
        passkey: u32,
        reply: oneshot::Sender<bool>,
    },
    /// `AuthorizeService`: an untrusted device wants a profile.
    AuthorizeService {
        address: String,
        uuid: String,
        reply: oneshot::Sender<bool>,
    },
    /// `Cancel`: BlueZ gave up on the request it sent last.
    Cancel,
}

/// BlueZ, as the manager drives it. Every call may hang when bluetoothd
/// does; the manager puts its own time limit around each one.
pub trait Bluez: Send + Sync + 'static {
    /// The first adapter, `None` without one.
    fn adapter(&self) -> impl Future<Output = Result<Option<AdapterInfo>>> + Send;
    fn set_powered(&self, on: bool) -> impl Future<Output = Result<()>> + Send;
    /// The name phones see.
    fn set_alias(&self, name: &str) -> impl Future<Output = Result<()>> + Send;
    /// Pairable and discoverable for `seconds`, or neither.
    fn set_pairing_window(
        &self,
        open: bool,
        seconds: u32,
    ) -> impl Future<Output = Result<()>> + Send;
    fn register_agent(&self) -> impl Future<Output = Result<()>> + Send;
    fn unregister_agent(&self) -> impl Future<Output = Result<()>> + Send;
    fn devices(&self) -> impl Future<Output = Result<Vec<DeviceInfo>>> + Send;
    fn set_trusted(&self, address: &str, trusted: bool) -> impl Future<Output = Result<()>> + Send;
    fn remove_device(&self, address: &str) -> impl Future<Output = Result<()>> + Send;
    fn connect(&self, address: &str) -> impl Future<Output = Result<()>> + Send;
}
