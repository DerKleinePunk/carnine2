//! The Bluetooth rules of #225: one agent (DisplayYesNo), pairing only in a
//! window the driver opens, the passkey confirmed on the car's screen, at
//! most a few paired phones, the last phone reconnected at start.
//!
//! One task owns the state; the handle sends it commands. BlueZ is behind
//! [`Bluez`], and every call to it has its own time limit, so a hanging
//! bluetoothd never blocks the backend.

use std::fmt;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::time::{sleep, sleep_until, timeout, Instant};
use tracing::{debug, info, warn};

use super::api::{AgentRequest, Bluez, BluezSignal, DeviceInfo};

/// Profiles a paired phone may use: A2DP (audio sink, the distribution
/// protocol) and AVRCP (remote control and its target). No phone book, no
/// files, no network, no SIM access, no calls.
pub const ALLOWED_SERVICES: [&str; 4] = [
    "0000110b-0000-1000-8000-00805f9b34fb",
    "0000110d-0000-1000-8000-00805f9b34fb",
    "0000110c-0000-1000-8000-00805f9b34fb",
    "0000110e-0000-1000-8000-00805f9b34fb",
];

/// How the manager runs; from `[bluetooth]`.
#[derive(Debug, Clone)]
pub struct Settings {
    pub name: String,
    pub pairing_window: Duration,
    pub max_paired_devices: usize,
    /// Limit for each BlueZ call.
    pub call_timeout: Duration,
    /// Limit for connecting the last phone at start.
    pub connect_timeout: Duration,
}

/// What survives a restart. `enabled` is what the driver switched last,
/// over the configuration's default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Saved {
    pub enabled: Option<bool>,
    pub last_device: Option<String>,
}

/// Why a pairing did not happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailReason {
    /// "Abbrechen" on the car's screen, the codes did not match.
    Rejected,
    /// The window ran out before the phone was confirmed.
    Timeout,
    /// The phone or BlueZ gave up.
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BluetoothEvent {
    PairingWindowOpened {
        seconds: u32,
    },
    /// The six digits both sides show, for the driver to compare.
    ConfirmPasskey {
        passkey: String,
        device: String,
    },
    Paired {
        device: String,
    },
    PairingFailed {
        reason: FailReason,
    },
    PairingWindowClosed,
    DeviceConnected {
        device: String,
    },
    DeviceDisconnected {
        device: String,
    },
    AdapterUnavailable,
    AdapterAvailable,
    /// Switched on or off by the driver.
    EnabledChanged {
        enabled: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub enabled: bool,
    pub available: bool,
    /// Seconds the pairing window stays open, 0 when it is closed.
    pub pairing_seconds_left: u32,
    /// Name of the phone connected now.
    pub connected_device: Option<String>,
}

/// Errors the UI can say something about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BluetoothError {
    /// Switched off (`[bluetooth] enabled` or by the driver).
    Disabled,
    /// No adapter, or bluetoothd is not running.
    Unavailable,
    /// The paired list is full; one has to be removed first.
    Limit(usize),
    /// Nothing waits for "Code stimmt".
    NothingToConfirm,
    /// No paired device with that address.
    NotFound(String),
    /// BlueZ refused or did not answer.
    Bluez(String),
}

impl fmt::Display for BluetoothError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disabled => write!(formatter, "Bluetooth is switched off"),
            Self::Unavailable => write!(formatter, "no Bluetooth adapter"),
            Self::Limit(max) => write!(formatter, "already {max} paired phones"),
            Self::NothingToConfirm => write!(formatter, "no pairing waits for confirmation"),
            Self::NotFound(address) => write!(formatter, "no paired device {address}"),
            Self::Bluez(error) => write!(formatter, "bluetoothd: {error}"),
        }
    }
}

impl std::error::Error for BluetoothError {}

impl From<anyhow::Error> for BluetoothError {
    fn from(error: anyhow::Error) -> Self {
        Self::Bluez(format!("{error:#}"))
    }
}

type Reply<T> = oneshot::Sender<Result<T, BluetoothError>>;

// Sent only by the gRPC service, which comes next (#225); remove then.
#[allow(dead_code)]
enum Command {
    Status(oneshot::Sender<Status>),
    SetEnabled(bool, Reply<Status>),
    StartPairing(Reply<()>),
    CancelPairing(oneshot::Sender<()>),
    ConfirmPairing(bool, Reply<()>),
    PairedDevices(Reply<Vec<DeviceInfo>>),
    RemoveDevice(String, Reply<()>),
}

/// What the gRPC service talks to.
#[derive(Clone)]
#[allow(dead_code)] // until the gRPC service (#225)
pub struct BluetoothHandle {
    commands: mpsc::Sender<Command>,
    events: broadcast::Sender<BluetoothEvent>,
}

#[allow(dead_code)] // until the gRPC service (#225)
impl BluetoothHandle {
    pub fn subscribe(&self) -> broadcast::Receiver<BluetoothEvent> {
        self.events.subscribe()
    }

    async fn ask<T>(
        &self,
        make: impl FnOnce(oneshot::Sender<T>) -> Command,
    ) -> Result<T, BluetoothError> {
        let (reply, answer) = oneshot::channel();
        self.commands
            .send(make(reply))
            .await
            .map_err(|_| BluetoothError::Unavailable)?;
        answer.await.map_err(|_| BluetoothError::Unavailable)
    }

    pub async fn status(&self) -> Result<Status, BluetoothError> {
        self.ask(Command::Status).await
    }

    pub async fn set_enabled(&self, enabled: bool) -> Result<Status, BluetoothError> {
        self.ask(|reply| Command::SetEnabled(enabled, reply))
            .await?
    }

    pub async fn start_pairing(&self) -> Result<(), BluetoothError> {
        self.ask(Command::StartPairing).await?
    }

    pub async fn cancel_pairing(&self) -> Result<(), BluetoothError> {
        self.ask(Command::CancelPairing).await
    }

    pub async fn confirm_pairing(&self, accept: bool) -> Result<(), BluetoothError> {
        self.ask(|reply| Command::ConfirmPairing(accept, reply))
            .await?
    }

    pub async fn paired_devices(&self) -> Result<Vec<DeviceInfo>, BluetoothError> {
        self.ask(Command::PairedDevices).await?
    }

    pub async fn remove_device(&self, address: &str) -> Result<(), BluetoothError> {
        let address = address.to_owned();
        self.ask(|reply| Command::RemoveDevice(address, reply))
            .await?
    }
}

/// How often setting the adapter up is tried when it appears.
const BRING_UP_TRIES: u32 = 5;
/// Pause between those tries.
const BRING_UP_RETRY: Duration = Duration::from_secs(1);

/// Where the saved state goes; the database in the backend.
pub type SaveFn = Box<dyn Fn(&Saved) + Send + Sync>;

/// Starts the manager task. `enabled_default` is `[bluetooth] enabled`;
/// `agent` and `signals` come from the D-Bus side.
pub fn spawn<B: Bluez>(
    bluez: Arc<B>,
    settings: Settings,
    enabled_default: bool,
    saved: Saved,
    save: SaveFn,
    agent: mpsc::Receiver<AgentRequest>,
    signals: mpsc::Receiver<BluezSignal>,
) -> BluetoothHandle {
    let (commands, command_receiver) = mpsc::channel(16);
    let (events, _) = broadcast::channel(32);
    let manager = Manager {
        bluez,
        enabled: saved.enabled.unwrap_or(enabled_default),
        settings,
        available: false,
        window: None,
        pending: None,
        accepted: None,
        connected: None,
        saved,
        save,
        events: events.clone(),
    };
    tokio::spawn(manager.run(command_receiver, agent, signals));
    BluetoothHandle { commands, events }
}

struct Window {
    deadline: Instant,
    /// Held past its end for a pairing confirmed on the screen (#366).
    held: bool,
}

/// How long the window stays open past its end for a pairing confirmed on
/// the screen that BlueZ has not finished yet: the phone's user may confirm
/// a little later than the driver (#366).
const CONFIRMED_GRACE: Duration = Duration::from_secs(30);

/// Tries to trust a newly paired phone; untrusted, it gets no audio.
const TRUST_TRIES: u32 = 3;

struct Pending {
    address: String,
    reply: oneshot::Sender<bool>,
}

struct Manager<B> {
    bluez: Arc<B>,
    settings: Settings,
    enabled: bool,
    available: bool,
    window: Option<Window>,
    pending: Option<Pending>,
    /// The phone confirmed on the screen whose pairing BlueZ has not
    /// finished yet; the only one that is trusted (#366).
    accepted: Option<String>,
    /// Address of the phone connected now.
    connected: Option<String>,
    saved: Saved,
    save: SaveFn,
    events: broadcast::Sender<BluetoothEvent>,
}

impl<B: Bluez> Manager<B> {
    /// Trusts a newly paired phone, trying [`TRUST_TRIES`] times.
    async fn trust(&self, address: &str) -> bool {
        for attempt in 1..=TRUST_TRIES {
            match self
                .call("trusting the device", self.bluez.set_trusted(address, true))
                .await
            {
                Ok(()) => return true,
                Err(error) => {
                    warn!(%address, attempt, error = %format!("{error:#}"), "bluetooth: trusting the new phone failed");
                    if attempt < TRUST_TRIES {
                        tokio::time::sleep(Duration::from_secs(1)).await;
                    }
                }
            }
        }
        false
    }

    async fn run(
        mut self,
        mut commands: mpsc::Receiver<Command>,
        mut agent: mpsc::Receiver<AgentRequest>,
        mut signals: mpsc::Receiver<BluezSignal>,
    ) {
        self.start().await;
        loop {
            let deadline = self.window.as_ref().map(|window| window.deadline);
            tokio::select! {
                command = commands.recv() => match command {
                    Some(command) => self.command(command).await,
                    None => break,
                },
                Some(request) = agent.recv() => self.agent(request).await,
                Some(signal) = signals.recv() => self.signal(signal).await,
                () = sleep_until(deadline.unwrap_or_else(Instant::now)), if deadline.is_some() => {
                    self.window_ran_out().await;
                }
            }
        }
        if self.window.is_some() {
            self.close_window(None).await;
        }
    }

    /// The window's end: held once for a pairing confirmed on the screen,
    /// else closed; a request or confirmed pairing still open is a timeout.
    async fn window_ran_out(&mut self) {
        if let Some(window) = self.window.as_mut() {
            if self.accepted.is_some() && !window.held {
                window.deadline = Instant::now() + CONFIRMED_GRACE;
                window.held = true;
                info!("bluetooth: pairing window held for the phone confirmed on the screen");
                return;
            }
        }
        info!("bluetooth: pairing window ran out");
        let open = self.pending.is_some() || self.accepted.is_some();
        self.close_window(open.then_some(FailReason::Timeout)).await;
    }

    fn emit(&self, event: BluetoothEvent) {
        let _ = self.events.send(event);
    }

    fn persist(&self) {
        (self.save)(&self.saved);
    }

    /// A BlueZ call with its time limit.
    async fn call<T>(&self, what: &str, future: impl Future<Output = Result<T>>) -> Result<T> {
        self.call_within(self.settings.call_timeout, what, future)
            .await
    }

    async fn call_within<T>(
        &self,
        limit: Duration,
        what: &str,
        future: impl Future<Output = Result<T>>,
    ) -> Result<T> {
        match timeout(limit, future).await {
            Ok(result) => result.with_context(|| what.to_owned()),
            Err(_) => Err(anyhow!("{what}: no answer within {} ms", limit.as_millis())),
        }
    }

    /// At start and when an adapter appears: switch it as `enabled` says.
    async fn start(&mut self) {
        let adapter = match self.call("reading the adapter", self.bluez.adapter()).await {
            Ok(adapter) => adapter,
            Err(error) => {
                warn!(error = %format!("{error:#}"), "bluetooth: bluetoothd not reachable");
                None
            }
        };
        let Some(adapter) = adapter else {
            if self.available || self.enabled {
                info!("bluetooth: no adapter");
            }
            self.available = false;
            self.emit(BluetoothEvent::AdapterUnavailable);
            return;
        };
        self.available = true;
        // Right after bluetoothd started, BlueZ answers "Busy" for a moment
        // while it sets the adapter up itself (carnine-pc 04.12.2026).
        let mut tries = 1;
        loop {
            match self.bring_up().await {
                Ok(()) => break,
                Err(error) if tries < BRING_UP_TRIES => {
                    debug!(error = %format!("{error:#}"), tries, "bluetooth: adapter not ready, trying again");
                    tries += 1;
                    sleep(BRING_UP_RETRY).await;
                }
                Err(error) => {
                    warn!(error = %format!("{error:#}"), adapter = %adapter.address, "bluetooth: setting up the adapter failed");
                    break;
                }
            }
        }
        self.emit(BluetoothEvent::AdapterAvailable);
    }

    async fn bring_up(&mut self) -> Result<()> {
        if !self.enabled {
            // Switched off the adapter is neither visible nor pairable.
            self.call("switching the adapter off", self.bluez.set_powered(false))
                .await?;
            return Ok(());
        }
        // Power first: BlueZ refuses Discoverable/Pairable on an adapter
        // that is off ("Not Powered", carnine-pc 04.12.2026).
        self.call("switching the adapter on", self.bluez.set_powered(true))
            .await?;
        // Never pairable or visible on its own, whatever a crash left.
        self.call("closing pairing", self.bluez.set_pairing_window(false, 0))
            .await?;
        self.call(
            "setting the name",
            self.bluez.set_alias(&self.settings.name),
        )
        .await?;
        info!(name = %self.settings.name, "bluetooth: adapter on");
        // A phone that stayed connected while the backend restarted sends
        // no Connected; without this it was not shown (carnine-pc
        // 04.12.2026). Not being able to list is no reason to fail here.
        let already = self.devices().await.ok().and_then(|devices| {
            devices
                .into_iter()
                .find(|device| device.paired && device.connected)
        });
        if let Some(device) = already {
            if self.connected.as_deref() != Some(device.address.as_str()) {
                info!(address = %device.address, device = %device.name, "bluetooth: phone already connected");
                self.connected = Some(device.address);
                self.emit(BluetoothEvent::DeviceConnected {
                    device: device.name,
                });
            }
        } else if let Some(address) = self.saved.last_device.clone() {
            self.reconnect(address);
        }
        Ok(())
    }

    /// Connects the last phone in the background; a phone out of range is
    /// normal and only logged.
    fn reconnect(&self, address: String) {
        let bluez = Arc::clone(&self.bluez);
        let limit = self.settings.connect_timeout;
        tokio::spawn(async move {
            match timeout(limit, bluez.connect(&address)).await {
                Ok(Ok(())) => info!(%address, "bluetooth: last phone connected"),
                Ok(Err(error)) => {
                    info!(%address, error = %format!("{error:#}"), "bluetooth: last phone not connected")
                }
                Err(_) => info!(%address, "bluetooth: last phone did not answer"),
            }
        });
    }

    async fn devices(&self) -> Result<Vec<DeviceInfo>> {
        self.call("listing devices", self.bluez.devices()).await
    }

    async fn name_of(&self, address: &str) -> String {
        self.devices()
            .await
            .ok()
            .and_then(|devices| devices.into_iter().find(|device| device.address == address))
            .map(|device| device.name)
            .unwrap_or_else(|| address.to_owned())
    }

    fn status(&self, connected_device: Option<String>) -> Status {
        let pairing_seconds_left = self
            .window
            .as_ref()
            .map(|window| seconds_until(window.deadline))
            .unwrap_or(0);
        Status {
            enabled: self.enabled,
            available: self.available,
            pairing_seconds_left,
            connected_device,
        }
    }

    async fn current_status(&self) -> Status {
        let connected = match &self.connected {
            Some(address) => Some(self.name_of(address).await),
            None => None,
        };
        self.status(connected)
    }

    async fn command(&mut self, command: Command) {
        match command {
            Command::Status(reply) => {
                let _ = reply.send(self.current_status().await);
            }
            Command::SetEnabled(enabled, reply) => {
                let result = self.set_enabled(enabled).await;
                let status = self.current_status().await;
                let _ = reply.send(result.map(|()| status));
            }
            Command::StartPairing(reply) => {
                let _ = reply.send(self.start_pairing().await);
            }
            Command::CancelPairing(reply) => {
                if self.window.is_some() {
                    info!("bluetooth: pairing cancelled on the screen");
                    self.close_window(None).await;
                }
                let _ = reply.send(());
            }
            Command::ConfirmPairing(accept, reply) => {
                let _ = reply.send(self.confirm(accept).await);
            }
            // Without an adapter BlueZ knows no devices; say why.
            Command::PairedDevices(reply) if !self.available => {
                let _ = reply.send(Err(BluetoothError::Unavailable));
            }
            Command::RemoveDevice(_, reply) if !self.available => {
                let _ = reply.send(Err(BluetoothError::Unavailable));
            }
            Command::PairedDevices(reply) => {
                let result = self.paired().await.map_err(BluetoothError::from);
                let _ = reply.send(result);
            }
            Command::RemoveDevice(address, reply) => {
                let _ = reply.send(self.remove(&address).await);
            }
        }
    }

    async fn paired(&self) -> Result<Vec<DeviceInfo>> {
        Ok(self
            .devices()
            .await?
            .into_iter()
            .filter(|device| device.paired)
            .collect())
    }

    async fn set_enabled(&mut self, enabled: bool) -> Result<(), BluetoothError> {
        self.enabled = enabled;
        self.saved.enabled = Some(enabled);
        self.persist();
        info!(enabled, "bluetooth: switched by the driver");
        self.emit(BluetoothEvent::EnabledChanged { enabled });
        if !enabled && self.window.is_some() {
            self.close_window(None).await;
        }
        if !self.available {
            return Ok(());
        }
        self.bring_up().await.map_err(BluetoothError::from)
    }

    async fn start_pairing(&mut self) -> Result<(), BluetoothError> {
        if !self.enabled {
            return Err(BluetoothError::Disabled);
        }
        if !self.available {
            return Err(BluetoothError::Unavailable);
        }
        if let Some(window) = &self.window {
            // A second tap: the window is open already.
            self.emit(BluetoothEvent::PairingWindowOpened {
                seconds: seconds_until(window.deadline),
            });
            return Ok(());
        }
        let paired = self.paired().await?.len();
        if paired >= self.settings.max_paired_devices {
            return Err(BluetoothError::Limit(self.settings.max_paired_devices));
        }
        let seconds = self.settings.pairing_window.as_secs() as u32;
        // A registration left over makes BlueZ refuse a new one
        // (AlreadyExists) until bluetoothd restarts: the adapter went away
        // with the window open, RegisterAgent went through but not
        // RequestDefaultAgent, or unregistering failed. So drop it first;
        // that there is none is the normal case (#367).
        if let Err(error) = self
            .call(
                "unregistering a leftover agent",
                self.bluez.unregister_agent(),
            )
            .await
        {
            debug!(error = %format!("{error:#}"), "bluetooth: no agent left over");
        }
        if let Err(error) = self
            .call("registering the agent", self.bluez.register_agent())
            .await
        {
            let _ = self
                .call("unregistering the agent", self.bluez.unregister_agent())
                .await;
            return Err(error.into());
        }
        if let Err(error) = self
            .call(
                "opening pairing",
                self.bluez.set_pairing_window(true, seconds),
            )
            .await
        {
            let _ = self
                .call("unregistering the agent", self.bluez.unregister_agent())
                .await;
            return Err(error.into());
        }
        self.window = Some(Window {
            deadline: Instant::now() + self.settings.pairing_window,
            held: false,
        });
        info!(seconds, "bluetooth: pairing window open");
        self.emit(BluetoothEvent::PairingWindowOpened { seconds });
        Ok(())
    }

    /// Closes the window: pending request refused, not pairable, agent gone.
    async fn close_window(&mut self, reason: Option<FailReason>) {
        if let Some(pending) = self.pending.take() {
            let _ = pending.reply.send(false);
        }
        self.window = None;
        self.accepted = None;
        if self.available {
            if let Err(error) = self
                .call("closing pairing", self.bluez.set_pairing_window(false, 0))
                .await
            {
                warn!(error = %format!("{error:#}"), "bluetooth: closing the pairing window failed");
            }
            if let Err(error) = self
                .call("unregistering the agent", self.bluez.unregister_agent())
                .await
            {
                warn!(error = %format!("{error:#}"), "bluetooth: unregistering the agent failed");
            }
        }
        if let Some(reason) = reason {
            info!(?reason, "bluetooth: pairing failed");
            self.emit(BluetoothEvent::PairingFailed { reason });
        }
        self.emit(BluetoothEvent::PairingWindowClosed);
    }

    async fn confirm(&mut self, accept: bool) -> Result<(), BluetoothError> {
        let pending = self
            .pending
            .take()
            .ok_or(BluetoothError::NothingToConfirm)?;
        let _ = pending.reply.send(accept);
        if accept {
            info!(address = %pending.address, "bluetooth: passkey confirmed on the screen");
            self.accepted = Some(pending.address);
        } else {
            info!(address = %pending.address, "bluetooth: passkey rejected on the screen");
            self.close_window(Some(FailReason::Rejected)).await;
        }
        Ok(())
    }

    async fn remove(&mut self, address: &str) -> Result<(), BluetoothError> {
        let paired = self.paired().await?;
        if !paired.iter().any(|device| device.address == address) {
            return Err(BluetoothError::NotFound(address.to_owned()));
        }
        self.call("removing the device", self.bluez.remove_device(address))
            .await?;
        info!(%address, "bluetooth: paired device removed");
        if self.saved.last_device.as_deref() == Some(address) {
            self.saved.last_device = None;
            self.persist();
        }
        if self.connected.as_deref() == Some(address) {
            self.connected = None;
        }
        Ok(())
    }

    async fn agent(&mut self, request: AgentRequest) {
        match request {
            AgentRequest::Confirm {
                address,
                passkey,
                reply,
            } => {
                if self.window.is_none() {
                    warn!(%address, "bluetooth: pairing outside the window refused");
                    let _ = reply.send(false);
                    return;
                }
                if self.pending.is_some() || self.accepted.is_some() {
                    warn!(%address, "bluetooth: second pairing at the same time refused");
                    let _ = reply.send(false);
                    return;
                }
                let device = self.name_of(&address).await;
                info!(%address, %device, "bluetooth: passkey to compare");
                self.pending = Some(Pending { address, reply });
                self.emit(BluetoothEvent::ConfirmPasskey {
                    passkey: format!("{:06}", passkey % 1_000_000),
                    device,
                });
            }
            AgentRequest::AuthorizeService {
                address,
                uuid,
                reply,
            } => {
                let allowed = ALLOWED_SERVICES.contains(&uuid.to_ascii_lowercase().as_str());
                let paired = self
                    .devices()
                    .await
                    .map(|devices| {
                        devices
                            .iter()
                            .any(|device| device.address == address && device.paired)
                    })
                    .unwrap_or(false);
                let accept = allowed && paired;
                if !accept {
                    warn!(%address, %uuid, allowed, paired, "bluetooth: service refused");
                }
                let _ = reply.send(accept);
            }
            AgentRequest::Cancel => {
                if self.pending.take().is_some() || self.accepted.take().is_some() {
                    info!("bluetooth: the phone cancelled the pairing");
                    self.emit(BluetoothEvent::PairingFailed {
                        reason: FailReason::Cancelled,
                    });
                    // Held past its end only for that pairing.
                    if self.window.as_ref().is_some_and(|window| window.held) {
                        self.close_window(None).await;
                    }
                }
            }
        }
    }

    async fn signal(&mut self, signal: BluezSignal) {
        match signal {
            BluezSignal::AdapterAdded => {
                if !self.available {
                    info!("bluetooth: adapter back");
                    self.start().await;
                }
            }
            BluezSignal::AdapterRemoved => {
                // bluetoothd going away says so twice: the adapter's
                // InterfacesRemoved and its name leaving the bus.
                if !self.available {
                    return;
                }
                if let Some(pending) = self.pending.take() {
                    let _ = pending.reply.send(false);
                }
                let had_window = self.window.take().is_some();
                self.available = false;
                self.connected = None;
                warn!("bluetooth: adapter gone");
                if had_window {
                    self.emit(BluetoothEvent::PairingWindowClosed);
                }
                self.emit(BluetoothEvent::AdapterUnavailable);
            }
            BluezSignal::Paired { address } => {
                if self.window.is_none() {
                    warn!(%address, "bluetooth: a device paired outside the window");
                    return;
                }
                // Only the phone confirmed on the screen; BlueZ should route
                // every pairing through the agent, this does not rely on it.
                if self.accepted.as_deref() != Some(address.as_str()) {
                    warn!(%address, "bluetooth: a device paired that was not confirmed on the screen, removed");
                    if let Err(error) = self
                        .call("removing the device", self.bluez.remove_device(&address))
                        .await
                    {
                        warn!(%address, error = %format!("{error:#}"), "bluetooth: removing it failed");
                    }
                    return;
                }
                self.accepted = None;
                if !self.trust(&address).await {
                    // Paired but untrusted, music would never work and the
                    // phone would count against the limit: away with it, the
                    // driver pairs again.
                    if let Err(error) = self
                        .call("removing the device", self.bluez.remove_device(&address))
                        .await
                    {
                        warn!(%address, error = %format!("{error:#}"), "bluetooth: removing it failed");
                    }
                    self.close_window(Some(FailReason::Cancelled)).await;
                    return;
                }
                let device = self.name_of(&address).await;
                info!(%address, %device, "bluetooth: paired");
                self.saved.last_device = Some(address.clone());
                self.persist();
                self.emit(BluetoothEvent::Paired {
                    device: device.clone(),
                });
                self.close_window(None).await;
                // A new phone is connected before it is paired: BlueZ
                // reports it as a new device that is already connected, not
                // as a change to Connected (carnine-pc 04.12.2026).
                let connected = self
                    .devices()
                    .await
                    .ok()
                    .and_then(|devices| devices.into_iter().find(|known| known.address == address))
                    .is_some_and(|known| known.connected);
                if connected && self.connected.as_deref() != Some(address.as_str()) {
                    info!(%address, %device, "bluetooth: phone connected");
                    self.connected = Some(address);
                    self.emit(BluetoothEvent::DeviceConnected { device });
                }
            }
            BluezSignal::Connected { address } => {
                if self.connected.as_deref() == Some(address.as_str()) {
                    return;
                }
                // Only a paired phone counts; a device BlueZ merely knows
                // gets no audio and sets nothing (#365).
                let Some(phone) = self.paired_device(&address).await else {
                    debug!(%address, "bluetooth: a device that is not paired connected, ignored");
                    return;
                };
                self.show_connected(phone);
            }
            BluezSignal::Disconnected { address } => {
                // Only the phone shown is reported gone; another one still
                // connected takes its place (#365).
                if self.connected.as_deref() != Some(address.as_str()) {
                    debug!(%address, "bluetooth: a device not shown disconnected");
                    return;
                }
                self.connected = None;
                let devices = self.devices().await.unwrap_or_default();
                let device = devices
                    .iter()
                    .find(|known| known.address == address)
                    .map(|known| known.name.clone())
                    .unwrap_or_else(|| address.clone());
                info!(%address, %device, "bluetooth: phone disconnected");
                self.emit(BluetoothEvent::DeviceDisconnected { device });
                if let Some(still) = devices
                    .into_iter()
                    .find(|known| known.paired && known.connected && known.address != address)
                {
                    self.show_connected(still);
                }
            }
        }
    }
}

impl<B: Bluez> Manager<B> {
    /// The device at `address` if it is paired.
    async fn paired_device(&self, address: &str) -> Option<DeviceInfo> {
        self.devices()
            .await
            .ok()?
            .into_iter()
            .find(|device| device.address == address && device.paired)
    }

    /// Shows `phone` as the connected one and remembers it for the next
    /// start.
    fn show_connected(&mut self, phone: DeviceInfo) {
        info!(address = %phone.address, device = %phone.name, "bluetooth: phone connected");
        self.connected = Some(phone.address.clone());
        if self.saved.last_device.as_deref() != Some(phone.address.as_str()) {
            self.saved.last_device = Some(phone.address);
            self.persist();
        }
        self.emit(BluetoothEvent::DeviceConnected { device: phone.name });
    }
}

fn seconds_until(deadline: Instant) -> u32 {
    deadline
        .saturating_duration_since(Instant::now())
        .as_secs_f64()
        .ceil() as u32
}

#[cfg(test)]
#[path = "manager_tests.rs"]
pub(crate) mod tests;
