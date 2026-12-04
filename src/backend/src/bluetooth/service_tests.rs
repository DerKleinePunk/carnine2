use std::time::Duration;

use tokio_stream::StreamExt;
use tonic::{Code, Request};

use super::*;
use crate::bluetooth::manager::tests::rig;
use proto::bluetooth_service_server::BluetoothService;

const PHONE: &str = "AA:BB:CC:DD:EE:01";

fn without_bluetooth() -> BluetoothServiceImpl {
    BluetoothServiceImpl::new(None, 5)
}

#[tokio::test]
async fn without_bluetooth_it_answers_and_says_so() {
    let service = without_bluetooth();
    let status = service
        .get_bluetooth_status(Request::new(proto::Empty {}))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(status, proto::BluetoothStatus::default());
    let list = service
        .list_paired_devices(Request::new(proto::Empty {}))
        .await
        .unwrap()
        .into_inner();
    assert!(list.devices.is_empty());
    assert_eq!(list.max_devices, 5);
    for result in [
        service
            .start_pairing(Request::new(proto::Empty {}))
            .await
            .map(|_| ()),
        service
            .cancel_pairing(Request::new(proto::Empty {}))
            .await
            .map(|_| ()),
        service
            .confirm_pairing(Request::new(proto::ConfirmPairingRequest { accept: true }))
            .await
            .map(|_| ()),
        service
            .set_bluetooth_enabled(Request::new(proto::SetBluetoothEnabledRequest {
                enabled: true,
            }))
            .await
            .map(|_| ()),
        service
            .remove_paired_device(Request::new(proto::RemovePairedDeviceRequest {
                address: PHONE.into(),
            }))
            .await
            .map(|_| ()),
    ] {
        assert_eq!(result.unwrap_err().code(), Code::FailedPrecondition);
    }
    let events: Vec<_> = service
        .stream_bluetooth_events(Request::new(proto::Empty {}))
        .await
        .unwrap()
        .into_inner()
        .collect()
        .await;
    assert_eq!(events.len(), 1, "only the snapshot");
    let snapshot = events[0].as_ref().unwrap();
    assert_eq!(
        snapshot.event,
        proto::BluetoothEventType::BluetoothStatusSnapshot as i32
    );
    assert!(!snapshot.status.as_ref().unwrap().available);
}

#[test]
fn errors_become_grpc_codes() {
    let cases = [
        (BluetoothError::Disabled, Code::FailedPrecondition),
        (BluetoothError::Unavailable, Code::FailedPrecondition),
        (BluetoothError::Limit(5), Code::ResourceExhausted),
        (BluetoothError::NothingToConfirm, Code::FailedPrecondition),
        (BluetoothError::NotFound(PHONE.into()), Code::NotFound),
        (BluetoothError::Bluez("timeout".into()), Code::Unavailable),
    ];
    for (error, code) in cases {
        assert_eq!(error_to_status(error).code(), code);
    }
    assert!(error_to_status(BluetoothError::Limit(5))
        .message()
        .contains('5'));
}

#[test]
fn every_event_keeps_its_details() {
    let status = proto::BluetoothStatus {
        enabled: true,
        available: true,
        pairing_seconds_left: 90,
        connected_device: String::new(),
    };
    let event = event_to_proto(
        &BluetoothEvent::ConfirmPasskey {
            passkey: "053052".into(),
            device: "Pixel".into(),
        },
        status.clone(),
    );
    assert_eq!(
        event.event,
        proto::BluetoothEventType::BluetoothConfirmPasskey as i32
    );
    assert_eq!(
        (event.passkey.as_str(), event.device.as_str()),
        ("053052", "Pixel")
    );
    assert_eq!(event.status, Some(status.clone()));
    let failed = event_to_proto(
        &BluetoothEvent::PairingFailed {
            reason: FailReason::Timeout,
        },
        status.clone(),
    );
    assert_eq!(failed.failure, proto::PairingFailure::Timeout as i32);
    let opened = event_to_proto(
        &BluetoothEvent::PairingWindowOpened { seconds: 120 },
        status.clone(),
    );
    assert_eq!(opened.seconds, 120);
    for (event, kind) in [
        (
            BluetoothEvent::Paired {
                device: "Pixel".into(),
            },
            proto::BluetoothEventType::BluetoothPaired,
        ),
        (
            BluetoothEvent::PairingWindowClosed,
            proto::BluetoothEventType::BluetoothPairingWindowClosed,
        ),
        (
            BluetoothEvent::DeviceConnected {
                device: "Pixel".into(),
            },
            proto::BluetoothEventType::BluetoothDeviceConnected,
        ),
        (
            BluetoothEvent::DeviceDisconnected {
                device: "Pixel".into(),
            },
            proto::BluetoothEventType::BluetoothDeviceDisconnected,
        ),
        (
            BluetoothEvent::AdapterUnavailable,
            proto::BluetoothEventType::BluetoothAdapterUnavailable,
        ),
        (
            BluetoothEvent::AdapterAvailable,
            proto::BluetoothEventType::BluetoothAdapterAvailable,
        ),
        (
            BluetoothEvent::EnabledChanged { enabled: false },
            proto::BluetoothEventType::BluetoothEnabledChanged,
        ),
    ] {
        assert_eq!(
            event_to_proto(&event, status.clone()).event,
            kind as i32,
            "{event:?}"
        );
    }
}

/// The next event on the stream within a few seconds.
async fn next(stream: &mut EventStream) -> proto::BluetoothEvent {
    tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .expect("an event came")
        .expect("the stream is open")
        .expect("no error")
}

#[tokio::test]
async fn a_phone_is_paired_through_the_service() {
    let rig = rig().await;
    rig.fake.add_device(PHONE, "Pixel", false);
    let service = BluetoothServiceImpl::new(Some(rig.handle.clone()), 2);
    let mut events = service
        .stream_bluetooth_events(Request::new(proto::Empty {}))
        .await
        .unwrap()
        .into_inner();
    let snapshot = next(&mut events).await;
    assert_eq!(
        snapshot.event,
        proto::BluetoothEventType::BluetoothStatusSnapshot as i32
    );
    assert!(snapshot.status.unwrap().available);

    service
        .start_pairing(Request::new(proto::Empty {}))
        .await
        .unwrap();
    let opened = next(&mut events).await;
    assert_eq!(
        opened.event,
        proto::BluetoothEventType::BluetoothPairingWindowOpened as i32
    );
    assert_eq!(opened.seconds, 120);
    assert!(opened.status.unwrap().pairing_seconds_left > 0);

    let answer = rig.confirm_request(PHONE, 53_052).await;
    let code = next(&mut events).await;
    assert_eq!(
        code.event,
        proto::BluetoothEventType::BluetoothConfirmPasskey as i32
    );
    assert_eq!(code.passkey, "053052");
    service
        .confirm_pairing(Request::new(proto::ConfirmPairingRequest { accept: true }))
        .await
        .unwrap();
    assert!(answer.await.unwrap(), "BlueZ got the yes");
    // Nothing waits any more.
    let again = service
        .confirm_pairing(Request::new(proto::ConfirmPairingRequest { accept: true }))
        .await
        .unwrap_err();
    assert_eq!(again.code(), Code::FailedPrecondition);
}

#[tokio::test]
async fn switching_off_is_reported_and_stops_pairing() {
    let rig = rig().await;
    let service = BluetoothServiceImpl::new(Some(rig.handle.clone()), 2);
    let status = service
        .set_bluetooth_enabled(Request::new(proto::SetBluetoothEnabledRequest {
            enabled: false,
        }))
        .await
        .unwrap()
        .into_inner();
    assert!(!status.enabled);
    let error = service
        .start_pairing(Request::new(proto::Empty {}))
        .await
        .unwrap_err();
    assert_eq!(error.code(), Code::FailedPrecondition);
}

#[tokio::test]
async fn the_paired_list_and_removing_go_through() {
    let rig = rig().await;
    rig.fake.add_device(PHONE, "Pixel", true);
    let service = BluetoothServiceImpl::new(Some(rig.handle.clone()), 2);
    let list = service
        .list_paired_devices(Request::new(proto::Empty {}))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(list.max_devices, 2);
    assert_eq!(
        list.devices,
        [proto::BluetoothDevice {
            address: PHONE.into(),
            name: "Pixel".into(),
            connected: false
        }]
    );
    let empty = service
        .remove_paired_device(Request::new(proto::RemovePairedDeviceRequest {
            address: "  ".into(),
        }))
        .await
        .unwrap_err();
    assert_eq!(empty.code(), Code::InvalidArgument);
    service
        .remove_paired_device(Request::new(proto::RemovePairedDeviceRequest {
            address: format!(" {PHONE} "),
        }))
        .await
        .unwrap();
    let list = service
        .list_paired_devices(Request::new(proto::Empty {}))
        .await
        .unwrap()
        .into_inner();
    assert!(list.devices.is_empty());
}
