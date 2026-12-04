//! BluetoothService (#225): the pairing manager over gRPC. Without a
//! system bus there is no manager; the service still answers, with
//! `available = false` and FAILED_PRECONDITION for every action.

use std::pin::Pin;
use std::sync::Arc;

use tokio_stream::{Stream, StreamExt};
use tonic::{Request, Response, Status as GrpcStatus};
use tracing::info;

use super::api::DeviceInfo;
use super::avrcp::{DbusRemote, PhoneCommand, PhoneTrack};
use super::manager::{BluetoothError, BluetoothEvent, BluetoothHandle, FailReason, Status};
use crate::carnine as proto;

/// The address of the phone the player plays, if any.
pub type PlayingPhone = Arc<dyn Fn() -> Option<String> + Send + Sync>;

pub struct BluetoothServiceImpl {
    handle: Option<BluetoothHandle>,
    max_devices: u32,
    remote: Option<DbusRemote>,
    playing_phone: Option<PlayingPhone>,
}

impl BluetoothServiceImpl {
    pub fn new(handle: Option<BluetoothHandle>, max_devices: usize) -> Self {
        Self {
            handle,
            max_devices: u32::try_from(max_devices).unwrap_or(u32::MAX),
            remote: None,
            playing_phone: None,
        }
    }

    /// The phone's remote control (AVRCP), when music from the phone is on.
    pub fn with_phone(mut self, remote: DbusRemote, playing_phone: PlayingPhone) -> Self {
        self.remote = Some(remote);
        self.playing_phone = Some(playing_phone);
        self
    }

    fn remote(&self) -> Result<&DbusRemote, GrpcStatus> {
        self.remote
            .as_ref()
            .ok_or_else(|| GrpcStatus::failed_precondition("music from the phone is off"))
    }

    fn playing_phone(&self) -> Option<String> {
        self.playing_phone.as_ref().and_then(|playing| playing())
    }

    fn handle(&self) -> Result<&BluetoothHandle, GrpcStatus> {
        self.handle.as_ref().ok_or_else(|| {
            GrpcStatus::failed_precondition("Bluetooth is not running on this system")
        })
    }

    async fn status(&self) -> Result<proto::BluetoothStatus, GrpcStatus> {
        match &self.handle {
            Some(handle) => Ok(status_to_proto(
                &handle.status().await.map_err(error_to_status)?,
            )),
            None => Ok(proto::BluetoothStatus::default()),
        }
    }
}

pub(crate) fn status_to_proto(status: &Status) -> proto::BluetoothStatus {
    proto::BluetoothStatus {
        enabled: status.enabled,
        available: status.available,
        pairing_seconds_left: status.pairing_seconds_left,
        connected_device: status.connected_device.clone().unwrap_or_default(),
    }
}

pub(crate) fn error_to_status(error: BluetoothError) -> GrpcStatus {
    match error {
        BluetoothError::Disabled => GrpcStatus::failed_precondition("Bluetooth is switched off"),
        BluetoothError::Unavailable => GrpcStatus::failed_precondition("no Bluetooth adapter"),
        BluetoothError::Limit(max) => GrpcStatus::resource_exhausted(format!(
            "{max} phones are paired already; remove one first"
        )),
        BluetoothError::NothingToConfirm => {
            GrpcStatus::failed_precondition("no code waits for an answer")
        }
        BluetoothError::NotFound(address) => {
            GrpcStatus::not_found(format!("no paired phone {address}"))
        }
        BluetoothError::Bluez(message) => GrpcStatus::unavailable(message),
    }
}

fn failure_to_proto(reason: FailReason) -> proto::PairingFailure {
    match reason {
        FailReason::Rejected => proto::PairingFailure::Rejected,
        FailReason::Timeout => proto::PairingFailure::Timeout,
        FailReason::Cancelled => proto::PairingFailure::Cancelled,
    }
}

/// One manager event with the status after it.
pub(crate) fn event_to_proto(
    event: &BluetoothEvent,
    status: proto::BluetoothStatus,
) -> proto::BluetoothEvent {
    use proto::BluetoothEventType as Type;

    let mut out = proto::BluetoothEvent {
        status: Some(status),
        ..Default::default()
    };
    let kind = match event {
        BluetoothEvent::PairingWindowOpened { seconds } => {
            out.seconds = *seconds;
            Type::BluetoothPairingWindowOpened
        }
        BluetoothEvent::ConfirmPasskey { passkey, device } => {
            out.passkey = passkey.clone();
            out.device = device.clone();
            Type::BluetoothConfirmPasskey
        }
        BluetoothEvent::Paired { device } => {
            out.device = device.clone();
            Type::BluetoothPaired
        }
        BluetoothEvent::PairingFailed { reason } => {
            out.failure = failure_to_proto(*reason) as i32;
            Type::BluetoothPairingFailed
        }
        BluetoothEvent::PairingWindowClosed => Type::BluetoothPairingWindowClosed,
        BluetoothEvent::DeviceConnected { device } => {
            out.device = device.clone();
            Type::BluetoothDeviceConnected
        }
        BluetoothEvent::DeviceDisconnected { device } => {
            out.device = device.clone();
            Type::BluetoothDeviceDisconnected
        }
        BluetoothEvent::AdapterUnavailable => Type::BluetoothAdapterUnavailable,
        BluetoothEvent::AdapterAvailable => Type::BluetoothAdapterAvailable,
        BluetoothEvent::EnabledChanged { .. } => Type::BluetoothEnabledChanged,
    };
    out.event = kind as i32;
    out
}

pub(crate) fn track_to_proto(track: PhoneTrack) -> proto::PhoneTrack {
    proto::PhoneTrack {
        address: track.address,
        title: track.title,
        artist: track.artist,
        album: track.album,
        duration_ms: track.duration_ms,
        position_ms: track.position_ms,
        status: track.status,
    }
}

fn command_from_proto(command: i32) -> Option<PhoneCommand> {
    match proto::PhoneCommand::try_from(command).ok()? {
        proto::PhoneCommand::Play => Some(PhoneCommand::Play),
        proto::PhoneCommand::Pause => Some(PhoneCommand::Pause),
        proto::PhoneCommand::Next => Some(PhoneCommand::Next),
        proto::PhoneCommand::Previous => Some(PhoneCommand::Previous),
        proto::PhoneCommand::Unspecified => None,
    }
}

fn device_to_proto(device: DeviceInfo) -> proto::BluetoothDevice {
    proto::BluetoothDevice {
        address: device.address,
        name: device.name,
        connected: device.connected,
    }
}

fn done(message: &str) -> Response<proto::CommandResponse> {
    Response::new(proto::CommandResponse {
        success: true,
        message: message.to_owned(),
    })
}

type EventStream = Pin<Box<dyn Stream<Item = Result<proto::BluetoothEvent, GrpcStatus>> + Send>>;

#[tonic::async_trait]
impl proto::bluetooth_service_server::BluetoothService for BluetoothServiceImpl {
    async fn get_bluetooth_status(
        &self,
        _request: Request<proto::Empty>,
    ) -> Result<Response<proto::BluetoothStatus>, GrpcStatus> {
        Ok(Response::new(self.status().await?))
    }

    async fn set_bluetooth_enabled(
        &self,
        request: Request<proto::SetBluetoothEnabledRequest>,
    ) -> Result<Response<proto::BluetoothStatus>, GrpcStatus> {
        let enabled = request.into_inner().enabled;
        let status = self
            .handle()?
            .set_enabled(enabled)
            .await
            .map_err(error_to_status)?;
        Ok(Response::new(status_to_proto(&status)))
    }

    type StreamBluetoothEventsStream = EventStream;

    async fn stream_bluetooth_events(
        &self,
        _request: Request<proto::Empty>,
    ) -> Result<Response<Self::StreamBluetoothEventsStream>, GrpcStatus> {
        let snapshot = proto::BluetoothEvent {
            event: proto::BluetoothEventType::BluetoothStatusSnapshot as i32,
            ..Default::default()
        };
        let Some(handle) = self.handle.clone() else {
            // No Bluetooth: the snapshot says so, and nothing follows.
            let snapshot = proto::BluetoothEvent {
                status: Some(proto::BluetoothStatus::default()),
                ..snapshot
            };
            return Ok(Response::new(Box::pin(tokio_stream::iter([Ok(snapshot)]))));
        };
        // Subscribe before the snapshot, so nothing falls between.
        let events = tokio_stream::wrappers::BroadcastStream::new(handle.subscribe());
        let status = status_to_proto(&handle.status().await.map_err(error_to_status)?);
        let snapshot = proto::BluetoothEvent {
            status: Some(status),
            ..snapshot
        };
        let status_handle = handle.clone();
        let changes = events.filter_map(Result::ok).then(move |event| {
            let handle = status_handle.clone();
            async move {
                let status = handle
                    .status()
                    .await
                    .map(|status| status_to_proto(&status))
                    .unwrap_or_default();
                Ok(event_to_proto(&event, status))
            }
        });
        let tracks: EventStream = match &self.remote {
            Some(remote) => {
                let tracks =
                    tokio_stream::wrappers::BroadcastStream::new(remote.subscribe_tracks());
                Box::pin(tracks.filter_map(Result::ok).then(move |track| {
                    let handle = handle.clone();
                    async move {
                        let status = handle
                            .status()
                            .await
                            .map(|status| status_to_proto(&status))
                            .unwrap_or_default();
                        Ok(proto::BluetoothEvent {
                            event: proto::BluetoothEventType::BluetoothPhoneTrackChanged as i32,
                            status: Some(status),
                            track: Some(track_to_proto(track)),
                            ..Default::default()
                        })
                    }
                }))
            }
            None => Box::pin(tokio_stream::empty()),
        };
        info!("bluetooth event stream opened");
        Ok(Response::new(Box::pin(
            tokio_stream::iter([Ok(snapshot)]).chain(changes.merge(tracks)),
        )))
    }

    async fn start_pairing(
        &self,
        _request: Request<proto::Empty>,
    ) -> Result<Response<proto::CommandResponse>, GrpcStatus> {
        self.handle()?
            .start_pairing()
            .await
            .map_err(error_to_status)?;
        Ok(done("pairing window open"))
    }

    async fn cancel_pairing(
        &self,
        _request: Request<proto::Empty>,
    ) -> Result<Response<proto::CommandResponse>, GrpcStatus> {
        self.handle()?
            .cancel_pairing()
            .await
            .map_err(error_to_status)?;
        Ok(done("pairing window closed"))
    }

    async fn confirm_pairing(
        &self,
        request: Request<proto::ConfirmPairingRequest>,
    ) -> Result<Response<proto::CommandResponse>, GrpcStatus> {
        let accept = request.into_inner().accept;
        self.handle()?
            .confirm_pairing(accept)
            .await
            .map_err(error_to_status)?;
        Ok(done(if accept {
            "code confirmed"
        } else {
            "code rejected"
        }))
    }

    async fn list_paired_devices(
        &self,
        _request: Request<proto::Empty>,
    ) -> Result<Response<proto::PairedDevices>, GrpcStatus> {
        let devices = match &self.handle {
            Some(handle) => handle.paired_devices().await.map_err(error_to_status)?,
            None => Vec::new(),
        };
        Ok(Response::new(proto::PairedDevices {
            devices: devices.into_iter().map(device_to_proto).collect(),
            max_devices: self.max_devices,
        }))
    }

    async fn control_phone(
        &self,
        request: Request<proto::ControlPhoneRequest>,
    ) -> Result<Response<proto::CommandResponse>, GrpcStatus> {
        let command = command_from_proto(request.into_inner().command)
            .ok_or_else(|| GrpcStatus::invalid_argument("no phone command given"))?;
        // The phone the player plays, else the one that plays at all.
        self.remote()?.control(command, self.playing_phone());
        Ok(done("sent to the phone"))
    }

    async fn get_phone_track(
        &self,
        _request: Request<proto::Empty>,
    ) -> Result<Response<proto::PhoneTrack>, GrpcStatus> {
        let Some(remote) = &self.remote else {
            return Ok(Response::new(proto::PhoneTrack::default()));
        };
        // bluetoothd not there or not answering: no phone, as without one.
        let track = remote
            .track(self.playing_phone().as_deref())
            .await
            .unwrap_or_else(|error| {
                tracing::debug!(error = %format!("{error:#}"), "bluetooth: no phone track");
                None
            });
        Ok(Response::new(track.map(track_to_proto).unwrap_or_default()))
    }

    async fn remove_paired_device(
        &self,
        request: Request<proto::RemovePairedDeviceRequest>,
    ) -> Result<Response<proto::CommandResponse>, GrpcStatus> {
        let address = request.into_inner().address;
        if address.trim().is_empty() {
            return Err(GrpcStatus::invalid_argument("no address given"));
        }
        self.handle()?
            .remove_device(address.trim())
            .await
            .map_err(error_to_status)?;
        Ok(done("phone removed"))
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
