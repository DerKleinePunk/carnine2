use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{bail, Result};
use tokio::sync::{broadcast, mpsc, oneshot};

use super::*;
use crate::bluetooth::api::{AdapterInfo, AgentRequest, Bluez, BluezSignal, DeviceInfo};

const PHONE: &str = "AA:BB:CC:DD:EE:01";
const OTHER: &str = "AA:BB:CC:DD:EE:02";

#[derive(Default)]
struct FakeState {
    adapter: bool,
    powered: bool,
    alias: String,
    window_open: bool,
    agent: bool,
    devices: Vec<DeviceInfo>,
    calls: Vec<String>,
    /// A call whose name starts with this never answers.
    hang: Option<&'static str>,
    /// A call whose name starts with this fails.
    fail: Option<&'static str>,
    /// The next this many calls to power the adapter fail "Busy", as right
    /// after bluetoothd started (seen on carnine-pc).
    busy: u32,
    /// A call whose name starts with the prefix fails this many times.
    fail_times: Option<(&'static str, u32)>,
    /// RegisterAgent goes through but RequestDefaultAgent fails (#367).
    half_register: bool,
}

#[derive(Clone, Default)]
pub(crate) struct FakeBluez(Arc<Mutex<FakeState>>);

impl FakeBluez {
    fn with_adapter() -> Self {
        let fake = Self::default();
        fake.0.lock().unwrap().adapter = true;
        fake
    }

    fn state(&self) -> std::sync::MutexGuard<'_, FakeState> {
        self.0.lock().unwrap()
    }

    pub(crate) fn add_device(&self, address: &str, name: &str, paired: bool) {
        self.state().devices.push(DeviceInfo {
            address: address.to_owned(),
            name: name.to_owned(),
            paired,
            trusted: paired,
            connected: false,
        });
    }

    fn set_connected(&self, address: &str, connected: bool) {
        self.state()
            .devices
            .iter_mut()
            .filter(|device| device.address == address)
            .for_each(|device| device.connected = connected);
    }

    fn calls(&self) -> Vec<String> {
        self.state().calls.clone()
    }

    async fn enter(&self, call: String) -> Result<()> {
        let (hang, fail) = {
            let mut state = self.state();
            state.calls.push(call.clone());
            let busy = call.starts_with("powered") && state.busy > 0;
            if busy {
                state.busy -= 1;
            }
            let failing = match &mut state.fail_times {
                Some((prefix, times)) if *times > 0 && call.starts_with(*prefix) => {
                    *times -= 1;
                    true
                }
                _ => false,
            };
            let busy = busy || failing;
            (
                state.hang.is_some_and(|prefix| call.starts_with(prefix)),
                busy || state.fail.is_some_and(|prefix| call.starts_with(prefix)),
            )
        };
        if hang {
            std::future::pending::<()>().await;
        }
        if fail {
            bail!("refused");
        }
        Ok(())
    }
}

impl Bluez for FakeBluez {
    async fn adapter(&self) -> Result<Option<AdapterInfo>> {
        self.enter("adapter".into()).await?;
        let state = self.state();
        Ok(state.adapter.then(|| AdapterInfo {
            address: "00:11:22:33:44:55".into(),
            powered: state.powered,
        }))
    }
    async fn set_powered(&self, on: bool) -> Result<()> {
        self.enter(format!("powered {on}")).await?;
        self.state().powered = on;
        Ok(())
    }
    async fn set_alias(&self, name: &str) -> Result<()> {
        self.enter(format!("alias {name}")).await?;
        self.state().alias = name.to_owned();
        Ok(())
    }
    async fn set_pairing_window(&self, open: bool, seconds: u32) -> Result<()> {
        self.enter(format!("window {open} {seconds}")).await?;
        // Like BlueZ: Discoverable and Pairable need a powered adapter
        // (org.bluez.Error.Failed "Not Powered", seen on carnine-pc).
        if !self.state().powered {
            bail!("Not Powered");
        }
        self.state().window_open = open;
        Ok(())
    }
    async fn register_agent(&self) -> Result<()> {
        self.enter("register agent".into()).await?;
        let mut state = self.state();
        // Like BlueZ: one registration per agent path.
        if state.agent {
            bail!("org.bluez.Error.AlreadyExists");
        }
        state.agent = true;
        if state.half_register {
            bail!("RequestDefaultAgent failed");
        }
        Ok(())
    }
    async fn unregister_agent(&self) -> Result<()> {
        self.enter("unregister agent".into()).await?;
        let mut state = self.state();
        if !state.agent {
            bail!("org.bluez.Error.DoesNotExist");
        }
        state.agent = false;
        Ok(())
    }
    async fn devices(&self) -> Result<Vec<DeviceInfo>> {
        self.enter("devices".into()).await?;
        Ok(self.state().devices.clone())
    }
    async fn set_trusted(&self, address: &str, trusted: bool) -> Result<()> {
        self.enter(format!("trusted {address} {trusted}")).await?;
        for device in &mut self.state().devices {
            if device.address == address {
                device.trusted = trusted;
            }
        }
        Ok(())
    }
    async fn remove_device(&self, address: &str) -> Result<()> {
        self.enter(format!("remove {address}")).await?;
        self.state()
            .devices
            .retain(|device| device.address != address);
        Ok(())
    }
    async fn connect(&self, address: &str) -> Result<()> {
        self.enter(format!("connect {address}")).await
    }
}

pub(crate) struct Rig {
    pub(crate) fake: FakeBluez,
    pub(crate) handle: BluetoothHandle,
    events: broadcast::Receiver<BluetoothEvent>,
    agent: mpsc::Sender<AgentRequest>,
    signals: mpsc::Sender<BluezSignal>,
    saved: Arc<Mutex<Vec<Saved>>>,
    /// What the start reported.
    start_events: Vec<BluetoothEvent>,
}

fn settings() -> Settings {
    Settings {
        name: "carnine".into(),
        pairing_window: Duration::from_secs(120),
        max_paired_devices: 2,
        call_timeout: Duration::from_secs(5),
        connect_timeout: Duration::from_secs(15),
    }
}

/// The agent's answer to BlueZ. A request nobody answers fails the test
/// instead of hanging it; the limit is beyond the pairing window.
async fn answered(answer: oneshot::Receiver<bool>) -> bool {
    tokio::time::timeout(Duration::from_secs(600), answer)
        .await
        .expect("BlueZ got no answer")
        .expect("the answer was dropped")
}

async fn rig_with(fake: FakeBluez, enabled: bool, saved: Saved) -> Rig {
    let (agent, agent_receiver) = mpsc::channel(4);
    let (signals, signal_receiver) = mpsc::channel(4);
    let saves = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&saves);
    let handle = spawn(
        Arc::new(fake.clone()),
        settings(),
        enabled,
        saved,
        Box::new(move |saved: &Saved| sink.lock().unwrap().push(saved.clone())),
        agent_receiver,
        signal_receiver,
    );
    let mut events = handle.subscribe();
    // Let the start finish before the test acts.
    handle.status().await.unwrap();
    let mut start_events = Vec::new();
    while let Ok(event) = events.try_recv() {
        start_events.push(event);
    }
    Rig {
        fake,
        handle,
        events,
        agent,
        signals,
        saved: saves,
        start_events,
    }
}

pub(crate) async fn rig() -> Rig {
    rig_with(FakeBluez::with_adapter(), true, Saved::default()).await
}

impl Rig {
    fn drain(&mut self) -> Vec<BluetoothEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            events.push(event);
        }
        events
    }

    pub(crate) async fn confirm_request(
        &self,
        address: &str,
        passkey: u32,
    ) -> oneshot::Receiver<bool> {
        let (reply, answer) = oneshot::channel();
        self.agent
            .send(AgentRequest::Confirm {
                address: address.into(),
                passkey,
                reply,
            })
            .await
            .unwrap();
        // The request is handled before the next command.
        self.handle.status().await.unwrap();
        answer
    }

    async fn authorize(&self, address: &str, uuid: &str) -> bool {
        let (reply, answer) = oneshot::channel();
        self.agent
            .send(AgentRequest::AuthorizeService {
                address: address.into(),
                uuid: uuid.into(),
                reply,
            })
            .await
            .unwrap();
        answered(answer).await
    }

    async fn signal(&self, signal: BluezSignal) {
        self.signals.send(signal).await.unwrap();
        self.handle.status().await.unwrap();
    }
}

#[tokio::test(start_paused = true)]
async fn start_switches_the_adapter_on_named_and_closed() {
    let rig = rig().await;
    assert_eq!(rig.start_events, [BluetoothEvent::AdapterAvailable]);
    let state = rig.fake.state();
    assert!(state.powered);
    assert_eq!(state.alias, "carnine");
    assert!(!state.window_open);
    assert!(!state.agent, "the agent only exists in the window");
    // Powered first (BlueZ refuses the window on an adapter that is off,
    // as the fake does), then closed, whatever a crash left open.
    assert_eq!(
        state.calls[..4],
        [
            "adapter".to_string(),
            "powered true".to_string(),
            "window false 0".to_string(),
            "alias carnine".to_string()
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn switched_off_by_default_the_radio_stays_off() {
    let rig = rig_with(FakeBluez::with_adapter(), false, Saved::default()).await;
    assert!(!rig.fake.state().powered);
    assert!(!rig
        .fake
        .calls()
        .iter()
        .any(|call| call.starts_with("alias")));
    assert_eq!(
        rig.handle.start_pairing().await,
        Err(BluetoothError::Disabled)
    );
    assert!(!rig.handle.status().await.unwrap().enabled);
}

#[tokio::test(start_paused = true)]
async fn what_the_driver_switched_wins_over_the_default() {
    let saved = Saved {
        enabled: Some(true),
        last_device: None,
    };
    let rig = rig_with(FakeBluez::with_adapter(), false, saved).await;
    assert!(rig.fake.state().powered);
}

#[tokio::test(start_paused = true)]
async fn switching_on_and_off_is_saved_and_applied() {
    let mut rig = rig_with(FakeBluez::with_adapter(), false, Saved::default()).await;
    let status = rig.handle.set_enabled(true).await.unwrap();
    assert!(status.enabled);
    assert!(rig.fake.state().powered);
    rig.handle.set_enabled(false).await.unwrap();
    assert!(!rig.fake.state().powered);
    let saved: Vec<_> = rig
        .saved
        .lock()
        .unwrap()
        .iter()
        .map(|saved| saved.enabled)
        .collect();
    assert_eq!(saved, [Some(true), Some(false)]);
    let switched: Vec<_> = rig
        .drain()
        .into_iter()
        .filter(|event| matches!(event, BluetoothEvent::EnabledChanged { .. }))
        .collect();
    assert_eq!(
        switched,
        [
            BluetoothEvent::EnabledChanged { enabled: true },
            BluetoothEvent::EnabledChanged { enabled: false }
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn the_last_phone_is_reconnected_at_start() {
    let saved = Saved {
        enabled: None,
        last_device: Some(PHONE.into()),
    };
    let rig = rig_with(FakeBluez::with_adapter(), true, saved).await;
    tokio::task::yield_now().await;
    assert!(rig.fake.calls().contains(&format!("connect {PHONE}")));
}

/// As on carnine-pc after a backend restart: the phone stayed connected,
/// BlueZ sends no Connected for it.
#[tokio::test(start_paused = true)]
async fn a_phone_still_connected_at_start_counts_as_connected() {
    let fake = FakeBluez::with_adapter();
    fake.add_device("00:11:22:33:44:55", "Kopfhörer", false);
    fake.add_device(PHONE, "Galaxy A55 5G", true);
    fake.state().devices[0].connected = true;
    fake.state().devices[1].connected = true;
    let saved = Saved {
        enabled: None,
        last_device: Some(PHONE.into()),
    };
    let rig = rig_with(fake, true, saved).await;
    tokio::task::yield_now().await;
    assert_eq!(
        rig.handle
            .status()
            .await
            .unwrap()
            .connected_device
            .as_deref(),
        Some("Galaxy A55 5G"),
        "the paired one, not the unpaired one"
    );
    assert!(rig.start_events.contains(&BluetoothEvent::DeviceConnected {
        device: "Galaxy A55 5G".into()
    }));
    // Nothing to reconnect.
    assert!(!rig.fake.calls().contains(&format!("connect {PHONE}")));
}

#[tokio::test(start_paused = true)]
async fn switched_off_nothing_counts_as_connected() {
    let fake = FakeBluez::with_adapter();
    fake.add_device(PHONE, "Galaxy A55 5G", true);
    fake.state().devices[0].connected = true;
    let rig = rig_with(fake, false, Saved::default()).await;
    assert_eq!(rig.handle.status().await.unwrap().connected_device, None);
}

#[tokio::test(start_paused = true)]
async fn a_phone_that_does_not_answer_does_not_hold_up_the_rest() {
    let fake = FakeBluez::with_adapter();
    fake.state().hang = Some("connect");
    let saved = Saved {
        enabled: None,
        last_device: Some(PHONE.into()),
    };
    let rig = rig_with(fake, true, saved).await;
    // Commands are answered while the connect hangs.
    assert!(rig.handle.status().await.unwrap().enabled);
    rig.handle.start_pairing().await.unwrap();
}

/// As with a new phone on carnine-pc: connected while pairing, with no
/// Connected signal afterwards.
#[tokio::test(start_paused = true)]
async fn a_phone_connected_while_pairing_counts_as_connected() {
    let mut rig = rig().await;
    rig.fake.add_device(PHONE, "Galaxy A55 5G", false);
    rig.fake.state().devices[0].connected = true;
    rig.handle.start_pairing().await.unwrap();
    let answer = rig.confirm_request(PHONE, 375_029).await;
    rig.handle.confirm_pairing(true).await.unwrap();
    assert!(answered(answer).await);
    rig.fake.state().devices[0].paired = true;
    rig.signal(BluezSignal::Paired {
        address: PHONE.into(),
    })
    .await;
    let status = rig.handle.status().await.unwrap();
    assert_eq!(status.connected_device.as_deref(), Some("Galaxy A55 5G"));
    let events = rig.drain();
    assert_eq!(
        events.last(),
        Some(&BluetoothEvent::DeviceConnected {
            device: "Galaxy A55 5G".into()
        })
    );
    // A Connected signal coming after all the same does not report twice.
    rig.signal(BluezSignal::Connected {
        address: PHONE.into(),
    })
    .await;
    assert_eq!(rig.drain(), [], "reported once");
}

#[tokio::test(start_paused = true)]
async fn the_passkey_confirmed_on_the_screen_pairs_the_phone() {
    let mut rig = rig().await;
    rig.fake.add_device(PHONE, "A55 von Michael", false);
    rig.handle.start_pairing().await.unwrap();
    assert!(rig.fake.state().window_open);
    assert!(rig.fake.state().agent);
    assert!(rig.fake.calls().contains(&"window true 120".to_string()));

    let answer = rig.confirm_request(PHONE, 30525).await;
    rig.handle.confirm_pairing(true).await.unwrap();
    assert!(answered(answer).await, "BlueZ gets the yes");

    rig.fake.state().devices[0].paired = true;
    rig.signal(BluezSignal::Paired {
        address: PHONE.into(),
    })
    .await;

    assert_eq!(
        rig.drain(),
        [
            BluetoothEvent::PairingWindowOpened { seconds: 120 },
            BluetoothEvent::ConfirmPasskey {
                passkey: "030525".into(),
                device: "A55 von Michael".into()
            },
            BluetoothEvent::Paired {
                device: "A55 von Michael".into()
            },
            BluetoothEvent::PairingWindowClosed,
        ]
    );
    let state = rig.fake.state();
    assert!(state.devices[0].trusted, "a paired phone is trusted");
    assert!(!state.window_open);
    assert!(!state.agent);
    drop(state);
    assert_eq!(
        rig.saved
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .last_device
            .as_deref(),
        Some(PHONE)
    );
}

#[tokio::test(start_paused = true)]
async fn codes_that_do_not_match_refuse_and_close() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    let answer = rig.confirm_request(PHONE, 111_111).await;
    rig.handle.confirm_pairing(false).await.unwrap();
    assert!(!answered(answer).await);
    let events = rig.drain();
    assert_eq!(
        events[events.len() - 2..],
        [
            BluetoothEvent::PairingFailed {
                reason: FailReason::Rejected
            },
            BluetoothEvent::PairingWindowClosed
        ]
    );
    assert!(!rig.fake.state().window_open);
}

#[tokio::test(start_paused = true)]
async fn a_pairing_outside_the_window_is_refused() {
    let mut rig = rig().await;
    let answer = rig.confirm_request(PHONE, 123_456).await;
    assert!(!answered(answer).await);
    assert!(rig
        .drain()
        .iter()
        .all(|event| !matches!(event, BluetoothEvent::ConfirmPasskey { .. })));
}

#[tokio::test(start_paused = true)]
async fn a_second_pairing_at_the_same_time_is_refused() {
    let rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    let first = rig.confirm_request(PHONE, 1).await;
    let second = rig.confirm_request(OTHER, 2).await;
    assert!(!answered(second).await);
    rig.handle.confirm_pairing(true).await.unwrap();
    assert!(answered(first).await);
}

#[tokio::test(start_paused = true)]
async fn the_window_runs_out_and_refuses_what_waits() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    let answer = rig.confirm_request(PHONE, 42).await;
    tokio::time::sleep(Duration::from_secs(121)).await;
    assert!(!answered(answer).await);
    let events = rig.drain();
    assert_eq!(
        events[events.len() - 2..],
        [
            BluetoothEvent::PairingFailed {
                reason: FailReason::Timeout
            },
            BluetoothEvent::PairingWindowClosed
        ]
    );
    assert!(!rig.fake.state().window_open);
    assert!(!rig.fake.state().agent);
}

#[tokio::test(start_paused = true)]
async fn an_unused_window_just_closes() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert_eq!(rig.handle.status().await.unwrap().pairing_seconds_left, 60);
    tokio::time::sleep(Duration::from_secs(61)).await;
    assert_eq!(rig.handle.status().await.unwrap().pairing_seconds_left, 0);
    assert_eq!(
        rig.drain(),
        [
            BluetoothEvent::PairingWindowOpened { seconds: 120 },
            BluetoothEvent::PairingWindowClosed
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn a_second_tap_keeps_the_open_window() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    tokio::time::sleep(Duration::from_secs(30)).await;
    rig.handle.start_pairing().await.unwrap();
    assert_eq!(
        rig.drain(),
        [
            BluetoothEvent::PairingWindowOpened { seconds: 120 },
            BluetoothEvent::PairingWindowOpened { seconds: 90 }
        ]
    );
    assert_eq!(
        rig.fake
            .calls()
            .iter()
            .filter(|call| *call == "register agent")
            .count(),
        1
    );
}

#[tokio::test(start_paused = true)]
async fn cancel_on_the_screen_closes_without_a_failure() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    let answer = rig.confirm_request(PHONE, 7).await;
    rig.handle.cancel_pairing().await.unwrap();
    assert!(!answered(answer).await);
    let events = rig.drain();
    assert_eq!(events.last(), Some(&BluetoothEvent::PairingWindowClosed));
    assert!(!events
        .iter()
        .any(|event| matches!(event, BluetoothEvent::PairingFailed { .. })));
    assert_eq!(
        rig.handle.confirm_pairing(true).await,
        Err(BluetoothError::NothingToConfirm)
    );
}

#[tokio::test(start_paused = true)]
async fn the_phone_cancelling_fails_but_keeps_the_window() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    let _answer = rig.confirm_request(PHONE, 7).await;
    rig.agent.send(AgentRequest::Cancel).await.unwrap();
    rig.handle.status().await.unwrap();
    assert_eq!(
        rig.drain().last(),
        Some(&BluetoothEvent::PairingFailed {
            reason: FailReason::Cancelled
        })
    );
    assert!(rig.fake.state().window_open, "the driver may try again");
    assert_eq!(
        rig.handle.confirm_pairing(true).await,
        Err(BluetoothError::NothingToConfirm)
    );
}

#[tokio::test(start_paused = true)]
async fn the_paired_list_is_limited() {
    let rig = rig().await;
    rig.fake.add_device(PHONE, "one", true);
    rig.fake.add_device(OTHER, "two", true);
    rig.fake
        .add_device("AA:BB:CC:DD:EE:03", "seen, not paired", false);
    assert_eq!(
        rig.handle.start_pairing().await,
        Err(BluetoothError::Limit(2))
    );
    assert!(!rig.fake.state().window_open);
    assert_eq!(rig.handle.paired_devices().await.unwrap().len(), 2);
    rig.handle.remove_device(OTHER).await.unwrap();
    rig.handle.start_pairing().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn removing_forgets_the_last_phone() {
    let saved = Saved {
        enabled: None,
        last_device: Some(PHONE.into()),
    };
    let rig = rig_with(FakeBluez::with_adapter(), true, saved).await;
    rig.fake.add_device(PHONE, "one", true);
    rig.handle.remove_device(PHONE).await.unwrap();
    assert_eq!(rig.saved.lock().unwrap().last().unwrap().last_device, None);
    assert_eq!(
        rig.handle.remove_device(PHONE).await,
        Err(BluetoothError::NotFound(PHONE.into()))
    );
}

#[tokio::test(start_paused = true)]
async fn only_audio_and_remote_control_for_paired_phones() {
    let rig = rig().await;
    rig.fake.add_device(PHONE, "one", true);
    rig.fake.add_device(OTHER, "stranger", false);
    for uuid in ALLOWED_SERVICES {
        assert!(rig.authorize(PHONE, uuid).await, "{uuid}");
    }
    assert!(
        rig.authorize(PHONE, "0000110B-0000-1000-8000-00805F9B34FB")
            .await
    );
    for refused in [
        "0000112d-0000-1000-8000-00805f9b34fb", // SIM access
        "0000112f-0000-1000-8000-00805f9b34fb", // phone book
        "00001105-0000-1000-8000-00805f9b34fb", // OBEX files
        "00001115-0000-1000-8000-00805f9b34fb", // network
        "0000111e-0000-1000-8000-00805f9b34fb", // hands-free
    ] {
        assert!(!rig.authorize(PHONE, refused).await, "{refused}");
    }
    assert!(
        !rig.authorize(OTHER, ALLOWED_SERVICES[0]).await,
        "not paired"
    );
}

#[tokio::test(start_paused = true)]
async fn connected_phones_are_reported_and_remembered() {
    let mut rig = rig().await;
    rig.fake.add_device(PHONE, "A55", true);
    rig.signal(BluezSignal::Connected {
        address: PHONE.into(),
    })
    .await;
    assert_eq!(
        rig.handle
            .status()
            .await
            .unwrap()
            .connected_device
            .as_deref(),
        Some("A55")
    );
    assert_eq!(
        rig.saved
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .last_device
            .as_deref(),
        Some(PHONE)
    );
    rig.signal(BluezSignal::Disconnected {
        address: PHONE.into(),
    })
    .await;
    assert_eq!(rig.handle.status().await.unwrap().connected_device, None);
    let events = rig.drain();
    assert!(events.contains(&BluetoothEvent::DeviceConnected {
        device: "A55".into()
    }));
    assert!(events.contains(&BluetoothEvent::DeviceDisconnected {
        device: "A55".into()
    }));
}

impl Rig {
    async fn shown(&self) -> Option<String> {
        self.handle.status().await.unwrap().connected_device
    }

    fn last_saved(&self) -> Option<String> {
        self.saved
            .lock()
            .unwrap()
            .last()
            .and_then(|saved| saved.last_device.clone())
    }

    async fn phone_comes(&self, address: &str) {
        self.fake.set_connected(address, true);
        self.signal(BluezSignal::Connected {
            address: address.into(),
        })
        .await;
    }

    async fn phone_goes(&self, address: &str) {
        self.fake.set_connected(address, false);
        self.signal(BluezSignal::Disconnected {
            address: address.into(),
        })
        .await;
    }
}

/// #365: two paired phones, the second leaves; the first one still plays
/// and is shown and remembered again.
#[tokio::test(start_paused = true)]
async fn a_second_phone_leaving_shows_the_first_again() {
    let mut rig = rig().await;
    rig.fake.add_device(PHONE, "A55", true);
    rig.fake.add_device(OTHER, "Pixel", true);
    rig.phone_comes(PHONE).await;
    rig.phone_comes(OTHER).await;
    assert_eq!(rig.shown().await.as_deref(), Some("Pixel"));
    assert_eq!(rig.last_saved().as_deref(), Some(OTHER));
    rig.drain();

    rig.phone_goes(OTHER).await;
    assert_eq!(rig.shown().await.as_deref(), Some("A55"));
    assert_eq!(rig.last_saved().as_deref(), Some(PHONE));
    assert_eq!(
        rig.drain(),
        [
            BluetoothEvent::DeviceDisconnected {
                device: "Pixel".into()
            },
            BluetoothEvent::DeviceConnected {
                device: "A55".into()
            },
        ]
    );
}

/// #365: the phone not shown leaving changes nothing on the screen.
#[tokio::test(start_paused = true)]
async fn a_phone_not_shown_leaving_keeps_the_shown_one() {
    let mut rig = rig().await;
    rig.fake.add_device(PHONE, "A55", true);
    rig.fake.add_device(OTHER, "Pixel", true);
    rig.phone_comes(PHONE).await;
    rig.phone_comes(OTHER).await;
    rig.drain();

    rig.phone_goes(PHONE).await;
    assert_eq!(rig.shown().await.as_deref(), Some("Pixel"));
    assert_eq!(rig.last_saved().as_deref(), Some(OTHER));
    assert_eq!(rig.drain(), []);
}

/// #365: a device BlueZ knows but that is not paired sets nothing.
#[tokio::test(start_paused = true)]
async fn a_device_that_is_not_paired_is_no_connected_phone() {
    let mut rig = rig().await;
    rig.fake.add_device(OTHER, "Fremd", false);
    let saves = rig.saved.lock().unwrap().len();
    rig.phone_comes(OTHER).await;
    assert_eq!(rig.shown().await, None);
    rig.phone_goes(OTHER).await;
    assert_eq!(rig.drain(), []);
    assert_eq!(rig.saved.lock().unwrap().len(), saves, "nothing saved");
}

/// #365: a stranger does not replace the phone shown.
#[tokio::test(start_paused = true)]
async fn a_device_that_is_not_paired_does_not_replace_the_phone() {
    let mut rig = rig().await;
    rig.fake.add_device(PHONE, "A55", true);
    rig.fake.add_device(OTHER, "Fremd", false);
    rig.phone_comes(PHONE).await;
    rig.drain();
    rig.phone_comes(OTHER).await;
    rig.phone_goes(OTHER).await;
    assert_eq!(rig.shown().await.as_deref(), Some("A55"));
    assert_eq!(rig.last_saved().as_deref(), Some(PHONE));
    assert_eq!(rig.drain(), []);
}

#[tokio::test(start_paused = true)]
async fn without_an_adapter_nothing_breaks() {
    let mut rig = rig_with(FakeBluez::default(), true, Saved::default()).await;
    let status = rig.handle.status().await.unwrap();
    assert!(status.enabled);
    assert!(!status.available);
    assert_eq!(
        rig.handle.start_pairing().await,
        Err(BluetoothError::Unavailable)
    );
    assert_eq!(
        rig.handle.paired_devices().await,
        Err(BluetoothError::Unavailable)
    );
    assert_eq!(
        rig.handle.remove_device(PHONE).await,
        Err(BluetoothError::Unavailable)
    );
    // Switching works and is saved; it applies when an adapter comes.
    rig.handle.set_enabled(true).await.unwrap();
    assert!(!rig
        .fake
        .calls()
        .iter()
        .any(|call| call.starts_with("powered")));
    rig.fake.state().adapter = true;
    rig.signal(BluezSignal::AdapterAdded).await;
    assert!(rig.handle.status().await.unwrap().available);
    assert!(rig.fake.state().powered);
    assert_eq!(rig.start_events, [BluetoothEvent::AdapterUnavailable]);
    assert_eq!(
        rig.drain(),
        [
            BluetoothEvent::EnabledChanged { enabled: true },
            BluetoothEvent::AdapterAvailable
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn bluetoothd_going_away_closes_the_window_and_refuses_what_waits() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    let answer = rig.confirm_request(PHONE, 5).await;
    rig.drain();
    let calls_before = rig.fake.calls().len();
    rig.signal(BluezSignal::AdapterRemoved).await;
    // bluetoothd going away is reported twice by BlueZ (seen on carnine-pc).
    rig.signal(BluezSignal::AdapterRemoved).await;
    assert!(!answered(answer).await);
    assert_eq!(
        rig.drain(),
        [
            BluetoothEvent::PairingWindowClosed,
            BluetoothEvent::AdapterUnavailable
        ]
    );
    // No BlueZ calls into a gone adapter.
    assert_eq!(rig.fake.calls().len(), calls_before);
    assert_eq!(rig.handle.status().await.unwrap().pairing_seconds_left, 0);
    // The old window's end passes without a second close.
    tokio::time::sleep(Duration::from_secs(200)).await;
    rig.handle.status().await.unwrap();
    assert!(rig.drain().is_empty());
    assert_eq!(rig.fake.calls().len(), calls_before);
    assert_eq!(
        rig.handle.start_pairing().await,
        Err(BluetoothError::Unavailable)
    );
    rig.signal(BluezSignal::AdapterAdded).await;
    rig.handle.start_pairing().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn a_hanging_bluetoothd_gets_an_error_in_time() {
    let rig = rig().await;
    rig.fake.state().hang = Some("register agent");
    let result = rig.handle.start_pairing().await;
    match result {
        Err(BluetoothError::Bluez(error)) => {
            assert!(error.contains("no answer within 5000 ms"), "{error}")
        }
        other => panic!("{other:?}"),
    }
    assert!(!rig.fake.state().window_open);
    // The manager still answers.
    rig.handle.status().await.unwrap();
}

/// #367: the adapter goes away with the window open while bluetoothd
/// stays; the agent stays registered there.
#[tokio::test(start_paused = true)]
async fn pairing_opens_again_after_the_adapter_left_with_the_window_open() {
    let rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    rig.signal(BluezSignal::AdapterRemoved).await;
    assert!(rig.fake.state().agent, "still registered in bluetoothd");
    rig.signal(BluezSignal::AdapterAdded).await;
    rig.handle.start_pairing().await.unwrap();
    assert!(rig.fake.state().agent);
}

/// #367: RegisterAgent went through, RequestDefaultAgent did not.
#[tokio::test(start_paused = true)]
async fn a_half_registered_agent_does_not_block_the_next_window() {
    let rig = rig().await;
    rig.fake.state().half_register = true;
    assert!(rig.handle.start_pairing().await.is_err());
    assert!(!rig.fake.state().agent, "unregistered on the error path");
    rig.fake.state().half_register = false;
    rig.handle.start_pairing().await.unwrap();
}

/// #367: unregistering failed when the window closed.
#[tokio::test(start_paused = true)]
async fn a_failed_unregister_does_not_block_the_next_window() {
    let rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    rig.fake.state().fail = Some("unregister agent");
    rig.handle.cancel_pairing().await.unwrap();
    assert!(rig.fake.state().agent);
    rig.fake.state().fail = None;
    rig.handle.start_pairing().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn a_refused_window_unregisters_the_agent_again() {
    let rig = rig().await;
    rig.fake.state().fail = Some("window true");
    assert!(matches!(
        rig.handle.start_pairing().await,
        Err(BluetoothError::Bluez(_))
    ));
    assert!(!rig.fake.state().agent);
    assert_eq!(rig.handle.status().await.unwrap().pairing_seconds_left, 0);
}

impl Rig {
    fn trusted(&self, address: &str) -> bool {
        self.fake
            .state()
            .devices
            .iter()
            .any(|device| device.address == address && device.trusted)
    }

    fn known(&self, address: &str) -> bool {
        self.fake
            .state()
            .devices
            .iter()
            .any(|device| device.address == address)
    }
}

/// #366: confirmed on the screen shortly before the end, the phone
/// confirms after it; the pairing still counts.
#[tokio::test(start_paused = true)]
async fn a_pairing_confirmed_just_before_the_end_still_completes() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    tokio::time::sleep(Duration::from_secs(115)).await;
    rig.fake.add_device(PHONE, "A55", false);
    let answer = rig.confirm_request(PHONE, 123_456).await;
    rig.handle.confirm_pairing(true).await.unwrap();
    assert!(answered(answer).await);
    tokio::time::sleep(Duration::from_secs(10)).await;
    assert!(rig.handle.status().await.unwrap().pairing_seconds_left > 0);
    rig.drain();

    rig.fake.state().devices[0].paired = true;
    rig.signal(BluezSignal::Paired {
        address: PHONE.into(),
    })
    .await;
    assert!(rig.trusted(PHONE));
    assert_eq!(
        rig.saved
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .last_device
            .as_deref(),
        Some(PHONE)
    );
    let events = rig.drain();
    assert!(
        events.contains(&BluetoothEvent::Paired {
            device: "A55".into()
        }),
        "{events:?}"
    );
    assert!(!events
        .iter()
        .any(|event| matches!(event, BluetoothEvent::PairingFailed { .. })));
    assert!(!rig.fake.state().agent);
}

/// #366: a pairing confirmed on the screen that never completes fails
/// with a timeout instead of ending silently.
#[tokio::test(start_paused = true)]
async fn a_confirmed_pairing_that_never_completes_times_out() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    tokio::time::sleep(Duration::from_secs(115)).await;
    let answer = rig.confirm_request(PHONE, 123_456).await;
    rig.handle.confirm_pairing(true).await.unwrap();
    assert!(answered(answer).await);
    rig.drain();
    tokio::time::sleep(Duration::from_secs(60)).await;
    rig.handle.status().await.unwrap();
    assert_eq!(
        rig.drain(),
        [
            BluetoothEvent::PairingFailed {
                reason: FailReason::Timeout
            },
            BluetoothEvent::PairingWindowClosed
        ]
    );
    assert!(!rig.fake.state().agent);
}

/// #366: only the phone confirmed on the screen is trusted; anything else
/// that reports Paired meanwhile is removed.
#[tokio::test(start_paused = true)]
async fn only_the_phone_confirmed_on_the_screen_is_trusted() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    rig.fake.add_device(PHONE, "A55", false);
    rig.fake.add_device(OTHER, "Fremd", true);
    let answer = rig.confirm_request(PHONE, 123_456).await;
    rig.handle.confirm_pairing(true).await.unwrap();
    assert!(answered(answer).await);
    rig.drain();

    rig.signal(BluezSignal::Paired {
        address: OTHER.into(),
    })
    .await;
    assert!(!rig.known(OTHER), "removed");
    assert!(rig.drain().is_empty());
    assert!(rig.handle.status().await.unwrap().pairing_seconds_left > 0);

    rig.signal(BluezSignal::Paired {
        address: PHONE.into(),
    })
    .await;
    assert!(rig.trusted(PHONE));
}

/// #366: a second phone asking after the first was confirmed is refused.
#[tokio::test(start_paused = true)]
async fn a_second_phone_after_a_confirmation_is_refused() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    let answer = rig.confirm_request(PHONE, 123_456).await;
    rig.handle.confirm_pairing(true).await.unwrap();
    assert!(answered(answer).await);
    rig.drain();
    let started = tokio::time::Instant::now();
    let second = rig.confirm_request(OTHER, 654_321).await;
    assert!(!answered(second).await);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "refused at once"
    );
    assert!(rig.drain().is_empty(), "no code on the screen for it");
}

/// #366: trusting is tried again; for good failing it removes the phone
/// and says so, rather than leaving it paired but untrusted.
#[tokio::test(start_paused = true)]
async fn trusting_the_new_phone_is_retried_and_a_failure_is_not_silent() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    rig.fake.add_device(PHONE, "A55", false);
    let answer = rig.confirm_request(PHONE, 123_456).await;
    rig.handle.confirm_pairing(true).await.unwrap();
    assert!(answered(answer).await);
    rig.fake.state().fail_times = Some(("trusted", 2));
    rig.signal(BluezSignal::Paired {
        address: PHONE.into(),
    })
    .await;
    // The tries wait a second each.
    tokio::time::sleep(Duration::from_secs(5)).await;
    rig.handle.status().await.unwrap();
    assert!(rig.trusted(PHONE), "third try");

    rig.handle.start_pairing().await.unwrap();
    rig.fake.add_device(OTHER, "Pixel", false);
    let answer = rig.confirm_request(OTHER, 111_111).await;
    rig.handle.confirm_pairing(true).await.unwrap();
    assert!(answered(answer).await);
    rig.fake.state().fail_times = Some(("trusted", 10));
    rig.drain();
    rig.signal(BluezSignal::Paired {
        address: OTHER.into(),
    })
    .await;
    tokio::time::sleep(Duration::from_secs(5)).await;
    rig.handle.status().await.unwrap();
    assert!(!rig.known(OTHER), "removed again");
    assert_eq!(
        rig.drain(),
        [
            BluetoothEvent::PairingFailed {
                reason: FailReason::Cancelled
            },
            BluetoothEvent::PairingWindowClosed
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn a_pairing_outside_the_window_is_not_trusted() {
    let rig = rig().await;
    rig.fake.add_device(PHONE, "one", true);
    rig.fake.state().devices[0].trusted = false;
    rig.signal(BluezSignal::Paired {
        address: PHONE.into(),
    })
    .await;
    assert!(!rig.fake.state().devices[0].trusted);
}

#[tokio::test(start_paused = true)]
async fn switching_off_closes_an_open_window() {
    let mut rig = rig().await;
    rig.handle.start_pairing().await.unwrap();
    rig.handle.set_enabled(false).await.unwrap();
    assert!(!rig.fake.state().window_open);
    assert!(!rig.fake.state().powered);
    assert!(rig.drain().contains(&BluetoothEvent::PairingWindowClosed));
}

#[tokio::test(start_paused = true)]
async fn a_busy_adapter_right_after_bluetoothd_started_is_set_up_again() {
    for enabled in [true, false] {
        let fake = FakeBluez::with_adapter();
        fake.state().busy = 2;
        // Switched off: bluetoothd powered the adapter on by itself.
        fake.state().powered = !enabled;
        let rig = rig_with(fake, enabled, Saved::default()).await;
        assert_eq!(rig.fake.state().powered, enabled, "enabled {enabled}");
        let tries = rig
            .fake
            .calls()
            .iter()
            .filter(|call| call.starts_with("powered"))
            .count();
        assert_eq!(tries, 3, "enabled {enabled}");
    }
}

#[tokio::test(start_paused = true)]
async fn an_adapter_that_stays_busy_is_given_up_on_and_nothing_hangs() {
    let fake = FakeBluez::with_adapter();
    fake.state().busy = 100;
    let rig = rig_with(fake, true, Saved::default()).await;
    assert!(!rig.fake.state().powered);
    assert_eq!(rig.start_events, [BluetoothEvent::AdapterAvailable]);
    rig.handle.status().await.unwrap();
}
