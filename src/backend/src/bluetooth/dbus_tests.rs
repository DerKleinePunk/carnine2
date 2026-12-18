use std::collections::HashMap;

use tokio::sync::mpsc;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Str, Value};

use super::*;

const PHONE_PATH: &str = "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F";
const PHONE: &str = "AA:BB:CC:DD:EE:0F";

fn value(value: Value<'_>) -> OwnedValue {
    value.try_into().unwrap()
}

fn props(entries: &[(&str, Value<'_>)]) -> Properties {
    entries
        .iter()
        .map(|(name, entry)| (name.to_string(), value(entry.try_clone().unwrap())))
        .collect()
}

fn path(path: &str) -> OwnedObjectPath {
    OwnedObjectPath::try_from(path).unwrap()
}

#[test]
fn device_paths_become_addresses_and_back() {
    assert_eq!(address_from_path(PHONE_PATH).as_deref(), Some(PHONE));
    assert_eq!(
        address_from_path("/org/bluez/hci0/dev_aa_bb_cc_dd_ee_0f").as_deref(),
        Some(PHONE)
    );
    assert_eq!(device_path("/org/bluez/hci0", PHONE), PHONE_PATH);
    assert_eq!(
        device_path("/org/bluez/hci0", "aa:bb:cc:dd:ee:0f"),
        PHONE_PATH
    );
}

#[test]
fn only_device_paths_have_an_address() {
    for not_a_device in [
        "/org/bluez/hci0",
        "/org/bluez",
        "/",
        "/org/bluez/hci0/dev_AA_BB_CC_DD_EE",
        "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F_11",
        "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_GG",
        "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F/sep1",
        "/org/bluez/hci0/dev_AAB_B_CC_DD_EE_0F",
    ] {
        assert_eq!(address_from_path(not_a_device), None, "{not_a_device}");
    }
}

#[test]
fn a_device_is_named_by_alias_then_name_then_address() {
    let full = props(&[
        ("Alias", Value::from("Jonas' Handy")),
        ("Name", Value::from("SM-A52")),
        ("Paired", Value::from(true)),
        ("Trusted", Value::from(true)),
        ("Connected", Value::from(false)),
    ]);
    assert_eq!(
        device_info(PHONE, &full),
        DeviceInfo {
            address: PHONE.into(),
            name: "Jonas' Handy".into(),
            paired: true,
            trusted: true,
            connected: false,
        }
    );
    let named = props(&[
        ("Name", Value::from("SM-A52")),
        ("Connected", Value::from(true)),
    ]);
    let info = device_info(PHONE, &named);
    assert_eq!(info.name, "SM-A52");
    assert!(info.connected && !info.paired && !info.trusted);
    let empty_alias = props(&[("Alias", Value::from(""))]);
    assert_eq!(device_info(PHONE, &empty_alias).name, PHONE);
    assert_eq!(device_info(PHONE, &Properties::new()).name, PHONE);
}

#[test]
fn properties_of_the_wrong_type_count_as_missing() {
    let wrong = props(&[("Paired", Value::from("yes")), ("Alias", Value::from(7u32))]);
    let info = device_info(PHONE, &wrong);
    assert!(!info.paired);
    assert_eq!(info.name, PHONE);
}

fn objects() -> Objects {
    let mut objects = Objects::new();
    let adapter = |address: &str| {
        HashMap::from([(
            ADAPTER.to_string(),
            props(&[
                ("Address", Value::from(address)),
                ("Powered", Value::from(true)),
            ]),
        )])
    };
    objects.insert(path("/org/bluez/hci1"), adapter("11:11:11:11:11:11"));
    objects.insert(path("/org/bluez/hci0"), adapter("00:00:00:00:00:00"));
    objects.insert(
        path("/org/bluez"),
        HashMap::from([("org.bluez.AgentManager1".to_string(), Properties::new())]),
    );
    let device = |paired: bool| {
        HashMap::from([(
            DEVICE.to_string(),
            props(&[("Paired", Value::from(paired))]),
        )])
    };
    objects.insert(path(PHONE_PATH), device(true));
    objects.insert(path("/org/bluez/hci0/dev_00_11_22_33_44_55"), device(false));
    objects.insert(path("/org/bluez/hci1/dev_99_99_99_99_99_99"), device(true));
    // A media endpoint below the phone is not a device.
    objects.insert(
        path(&format!("{PHONE_PATH}/sep1")),
        HashMap::from([("org.bluez.MediaEndpoint1".to_string(), Properties::new())]),
    );
    objects
}

#[test]
fn the_lowest_adapter_is_used() {
    let objects = objects();
    let (adapter, properties) = first_adapter(&objects).unwrap();
    assert_eq!(adapter.as_str(), "/org/bluez/hci0");
    assert_eq!(
        string_property(properties, "Address").as_deref(),
        Some("00:00:00:00:00:00")
    );
    assert!(first_adapter(&Objects::new()).is_none());
}

#[test]
fn devices_are_the_ones_below_the_adapter() {
    let devices = devices_below(&objects(), "/org/bluez/hci0");
    let addresses: Vec<&str> = devices
        .iter()
        .map(|device| device.address.as_str())
        .collect();
    assert_eq!(addresses, ["00:11:22:33:44:55", PHONE]);
    assert!(devices[1].paired && !devices[0].paired);
    // "/org/bluez/hci0" must not take "/org/bluez/hci01/..." for its own.
    let mut other = Objects::new();
    other.insert(
        path("/org/bluez/hci01/dev_99_99_99_99_99_99"),
        HashMap::from([(DEVICE.to_string(), Properties::new())]),
    );
    assert!(devices_below(&other, "/org/bluez/hci0").is_empty());
}

#[test]
fn adapters_coming_and_going_are_signals_devices_are_not() {
    assert_eq!(
        signal_from_added(&["org.freedesktop.DBus.Properties", ADAPTER]),
        Some(BluezSignal::AdapterAdded)
    );
    assert_eq!(signal_from_added(&[DEVICE]), None);
    assert_eq!(
        signal_from_removed(&[ADAPTER]),
        Some(BluezSignal::AdapterRemoved)
    );
    assert_eq!(
        signal_from_removed(&[DEVICE, "org.bluez.MediaControl1"]),
        None
    );
}

#[test]
fn device_changes_become_paired_connected_disconnected() {
    let changed = props(&[
        ("Paired", Value::from(true)),
        ("Connected", Value::from(true)),
    ]);
    assert_eq!(
        signals_from_changed(PHONE_PATH, DEVICE, &changed),
        [
            BluezSignal::Paired {
                address: PHONE.into()
            },
            BluezSignal::Connected {
                address: PHONE.into()
            },
        ]
    );
    let gone = props(&[("Connected", Value::from(false))]);
    assert_eq!(
        signals_from_changed(PHONE_PATH, DEVICE, &gone),
        [BluezSignal::Disconnected {
            address: PHONE.into()
        }]
    );
    // Unpaired (the phone forgot the car) and other properties say nothing.
    let other = props(&[
        ("Paired", Value::from(false)),
        ("RSSI", Value::from(-60i16)),
    ]);
    assert!(signals_from_changed(PHONE_PATH, DEVICE, &other).is_empty());
}

#[test]
fn changes_elsewhere_are_ignored() {
    let changed = props(&[("Connected", Value::from(true))]);
    assert!(signals_from_changed(PHONE_PATH, "org.bluez.MediaControl1", &changed).is_empty());
    assert!(signals_from_changed("/org/bluez/hci0", DEVICE, &changed).is_empty());
}

#[test]
fn bluetoothd_leaving_the_bus_is_the_adapter_gone() {
    assert_eq!(
        signal_from_owner_change("org.bluez", ""),
        Some(BluezSignal::AdapterRemoved)
    );
    assert_eq!(signal_from_owner_change("org.bluez", ":1.42"), None);
    assert_eq!(signal_from_owner_change("org.other", ""), None);
}

fn device(path: &str) -> ObjectPath<'_> {
    ObjectPath::try_from(path).unwrap()
}

/// Runs an agent call while the "manager" answers the request it sends.
async fn agent_answers(
    call: impl FnOnce(Agent) -> tokio::task::JoinHandle<Result<(), AgentError>>,
    answer: Option<bool>,
) -> (Result<(), AgentError>, AgentRequest) {
    let (requests, mut receiver) = mpsc::channel(4);
    let task = call(Agent::new(requests));
    let mut request = receiver.recv().await.unwrap();
    let reply = match &mut request {
        AgentRequest::Confirm { reply, .. } | AgentRequest::AuthorizeService { reply, .. } => {
            std::mem::replace(reply, tokio::sync::oneshot::channel().0)
        }
        AgentRequest::Cancel => panic!("unexpected cancel"),
    };
    match answer {
        Some(accept) => reply.send(accept).unwrap(),
        None => drop(reply),
    }
    (task.await.unwrap(), request)
}

fn confirm(agent: Agent) -> tokio::task::JoinHandle<Result<(), AgentError>> {
    tokio::spawn(async move { agent.request_confirmation(device(PHONE_PATH), 42).await })
}

#[tokio::test]
async fn the_agent_passes_the_comparison_on_and_answers_as_told() {
    let (result, request) = agent_answers(confirm, Some(true)).await;
    assert!(result.is_ok());
    match request {
        AgentRequest::Confirm {
            address, passkey, ..
        } => {
            assert_eq!(address, PHONE);
            assert_eq!(passkey, 42);
        }
        other => panic!("{other:?}"),
    }
    let (result, _) = agent_answers(confirm, Some(false)).await;
    assert!(matches!(result, Err(AgentError::Rejected(_))));
    let (result, _) = agent_answers(confirm, None).await;
    assert!(matches!(result, Err(AgentError::Canceled(_))));
}

#[tokio::test]
async fn the_agent_passes_services_on() {
    let authorize = |agent: Agent| {
        tokio::spawn(async move {
            agent
                .authorize_service(
                    device(PHONE_PATH),
                    "0000110d-0000-1000-8000-00805f9b34fb".into(),
                )
                .await
        })
    };
    let (result, request) = agent_answers(authorize, Some(true)).await;
    assert!(result.is_ok());
    assert!(matches!(
        request,
        AgentRequest::AuthorizeService { ref address, ref uuid, .. }
            if address == PHONE && uuid == "0000110d-0000-1000-8000-00805f9b34fb"
    ));
    let (result, _) = agent_answers(authorize, Some(false)).await;
    assert!(matches!(result, Err(AgentError::Rejected(_))));
}

#[tokio::test]
async fn the_agent_refuses_every_other_way_of_pairing_itself() {
    let (requests, mut receiver) = mpsc::channel(4);
    let agent = Agent::new(requests);
    let phone = device(PHONE_PATH);
    assert!(matches!(
        agent.request_authorization(phone.clone()).await,
        Err(AgentError::Rejected(_))
    ));
    assert!(matches!(
        agent.request_pin_code(phone.clone()).await,
        Err(AgentError::Rejected(_))
    ));
    assert!(matches!(
        agent.display_pin_code(phone.clone(), "0000".into()).await,
        Err(AgentError::Rejected(_))
    ));
    assert!(matches!(
        agent.request_passkey(phone.clone()).await,
        Err(AgentError::Rejected(_))
    ));
    // A confirmation for something that is not a device never reaches the
    // manager.
    assert!(matches!(
        agent
            .request_confirmation(device("/org/bluez/hci0"), 1)
            .await,
        Err(AgentError::Rejected(_))
    ));
    assert!(receiver.try_recv().is_err(), "nothing was passed on");
}

#[tokio::test]
async fn the_agent_passes_cancel_on_and_refuses_when_the_manager_is_gone() {
    let (requests, mut receiver) = mpsc::channel(4);
    let agent = Agent::new(requests);
    agent.cancel().await;
    assert!(matches!(receiver.recv().await, Some(AgentRequest::Cancel)));
    drop(receiver);
    assert!(matches!(
        agent.request_confirmation(device(PHONE_PATH), 1).await,
        Err(AgentError::Rejected(_))
    ));
}

#[test]
fn a_device_name_may_be_any_string_value() {
    // zvariant hands strings over as Str; both must read.
    let properties = props(&[("Alias", Value::Str(Str::from("Auto")))]);
    assert_eq!(
        string_property(&properties, "Alias").as_deref(),
        Some("Auto")
    );
}
