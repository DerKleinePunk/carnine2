// Every gRPC handler returns tonic's `Status`, which is 176 bytes, so clippy's
// result_large_err fires across the whole service surface. Boxing it would only
// move the size into each call site, and the type is the API's, not ours.
#![allow(clippy::result_large_err)]

use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use anyhow::{bail, Context, Result};
use futures_util::StreamExt;
use tokio::sync::broadcast;
use tokio::sync::oneshot;
use tonic::{transport::Server, Request, Response, Status};
use tracing::{debug, error, info, warn};
use tracing_subscriber::prelude::*;

pub mod carnine {
    tonic::include_proto!("carnine");
}

mod audio_engine;
mod audio_mixer;
mod audio_output;
mod audio_source;
mod audio_volume;
mod bluetooth;
mod camera;
mod config;
mod controls;
mod cpal_audio_engine;
mod database;
mod exit_password;
mod install_settings;
mod licenses;
mod media_player;
mod mqtt;
mod mqtt_discovery;
mod mqtt_foreign;
mod navigation;
mod power_supply;
#[cfg(test)]
mod queue_playback_tests;
mod reverse_gear;
mod reverse_gear_can;
mod serial_line;
mod server_transport;
mod size_capped_log;
mod storage_events;
mod stream_stop;
mod system_metrics;
mod systemd_notify;
mod update;
mod voice;

use carnine::get_cover_art_request::Target as CoverArtTarget;
use carnine::{
    audio_service_server::{AudioService, AudioServiceServer},
    carnine_service_server::{CarnineService, CarnineServiceServer},
    config_service_server::{ConfigService, ConfigServiceServer},
    media_service_server::{MediaService, MediaServiceServer},
    AddPlaylistEntryRequest, AudioEvent, AudioEventType, AudioOutput, AudioOutputs, CanData,
    CanDataRequest, CanDataResponse, CommandResponse, Configuration, CreatePlaylistRequest,
    DeletePlaylistRequest, DisplayBrightness, Empty, ExitPasswordCheck, ExitPasswordRequest,
    GetCoverArtRequest, GetCoverArtResponse, GetInstallSettingsRequest, GetPlaylistRequest,
    ImportMusicVolumeRequest, InstallSetting, InstallSettingChoice, InstallSettingKind,
    InstallSettings, LaneGuidanceStyle, LibraryEvent, LibraryEventType, LicenseDocument,
    LicenseList, ListPlaylistsResponse, PlayPlaylistRequest, PlayQueueEntryRequest, PlayRequest,
    PlayerEvent, PlayerEventType, PlayerState, Playlist, PlaylistEntry,
    PowerSupplyServiceModeRequest, PowerSupplyState, PowerSupplyStatus, RemovePlaylistEntryRequest,
    RenamePlaylistRequest, RepeatMode, RescanMediaRequest, ReverseGear, ReverseGearSourceKind,
    ReverseGearStatus, SaveInstallSettingsRequest, SearchMediaRequest, SearchMediaResponse,
    SeekRequest, ServiceVersion, SetDisplayBrightnessRequest, SetExitPasswordRequest,
    SetRepeatModeRequest, SetReverseGearRequest, SetShuffleModeRequest, SetVolumeRequest,
    SystemMetrics, ThermalStatus, UiState, VolumeResponse,
};

#[derive(Debug, Default)]
pub struct SystemServiceImpl {
    metrics: Arc<system_metrics::SystemMetricsHandle>,
    database_path: PathBuf,
    power_supply: power_supply::PowerSupplyHub,
    exit_password: Arc<exit_password::Store>,
    /// Holds the display backlight among its controls, if one is configured.
    controls: Option<Arc<controls::ControlHub>>,
    reverse_gear: reverse_gear::ReverseGearHub,
    /// Where GetLicenses reads the licence texts ([`licenses::DOC_DIR`]).
    license_dir: PathBuf,
    /// Updates from GitHub releases (#148); off without `[update]`.
    updates: Option<Arc<update::Updates>>,
}

/// Page names are identifiers like "maps"; anything longer is not one.
const MAX_UI_PAGE_NAME_LEN: usize = 64;
/// Map tiles stop at z22; SaveUiState refuses a follow zoom above it.
const MAX_MAP_FOLLOW_ZOOM: u32 = 22;
/// From how far before a maneuver the lanes may be shown (#304): closer than
/// 200 m they come too late, beyond 5 km they mean nothing yet.
const LANE_GUIDANCE_METERS: std::ops::RangeInclusive<u32> = 200..=5000;

/// A language code such as "de" or "zh-Hans": letters and hyphens only.
fn is_language_code(code: &str) -> bool {
    code.len() <= 16 && code.chars().all(|c| c.is_ascii_alphabetic() || c == '-')
}

impl SystemServiceImpl {
    pub fn new(
        metrics: Arc<system_metrics::SystemMetricsHandle>,
        database_path: PathBuf,
        power_supply: power_supply::PowerSupplyHub,
    ) -> Self {
        Self {
            metrics,
            database_path,
            power_supply,
            exit_password: Arc::default(),
            controls: None,
            reverse_gear: reverse_gear::ReverseGearHub::default(),
            license_dir: PathBuf::from(licenses::DOC_DIR),
            updates: None,
        }
    }

    #[cfg(test)]
    pub fn with_license_dir(mut self, dir: PathBuf) -> Self {
        self.license_dir = dir;
        self
    }

    pub fn with_reverse_gear(mut self, hub: reverse_gear::ReverseGearHub) -> Self {
        self.reverse_gear = hub;
        self
    }

    pub fn with_controls(mut self, controls: Arc<controls::ControlHub>) -> Self {
        self.controls = Some(controls);
        self
    }

    fn display_brightness(&self) -> DisplayBrightness {
        let state = self
            .controls
            .as_ref()
            .and_then(|hub| hub.state(controls::BACKLIGHT_ID));
        match state {
            Some(state) => DisplayBrightness {
                configured: true,
                available: state.available,
                percent: match state.value {
                    controls::Value::Level(level) => level,
                    controls::Value::On(on) => {
                        if on {
                            controls::LEVEL_MAX
                        } else {
                            0
                        }
                    }
                },
            },
            None => DisplayBrightness::default(),
        }
    }

    /// The exit password from the configuration and where a changed one
    /// goes; without it the factory default applies and cannot be changed.
    pub fn with_exit_password(mut self, store: Arc<exit_password::Store>) -> Self {
        self.exit_password = store;
        self
    }

    pub fn with_updates(mut self, updates: Arc<update::Updates>) -> Self {
        self.updates = Some(updates);
        self
    }

    fn update_status(&self) -> carnine::UpdateStatus {
        match &self.updates {
            Some(updates) => update_to_proto(&updates.manager.status()),
            None => carnine::UpdateStatus {
                state: carnine::UpdateState::Disabled as i32,
                installed_version: env!("CARNINE_VERSION").to_owned(),
                ..Default::default()
            },
        }
    }
}

fn update_to_proto(status: &update::manager::UpdateStatus) -> carnine::UpdateStatus {
    use carnine::{UpdateProblem as P, UpdateState as S};
    use update::manager::{Problem, UpdateState};
    let state = match status.state {
        UpdateState::Disabled => S::Disabled,
        UpdateState::Idle => S::Idle,
        UpdateState::Checking => S::Checking,
        UpdateState::UpToDate => S::UpToDate,
        UpdateState::Available => S::Available,
        UpdateState::Unavailable => S::Unavailable,
        UpdateState::Downloading => S::Downloading,
        UpdateState::Ready => S::Ready,
        UpdateState::Installing => S::Installing,
        UpdateState::Installed => S::Installed,
        UpdateState::Failed => S::Failed,
    };
    let problem = match status.problem {
        Problem::None => P::None,
        Problem::NoNetwork => P::NoNetwork,
        Problem::Clock => P::Clock,
        Problem::NotSigned => P::NotSigned,
        Problem::BadSignature => P::BadSignature,
        Problem::Server => P::Server,
        Problem::NoKeys => P::NoKeys,
        Problem::Storage => P::Storage,
        Problem::NotNow => P::NotNow,
        Problem::Install => P::Install,
    };
    carnine::UpdateStatus {
        state: state as i32,
        installed_version: status.installed.to_string(),
        available_version: status
            .available
            .map(|version| version.to_string())
            .unwrap_or_default(),
        notes: status.notes.clone(),
        size_bytes: status.size_bytes,
        downloaded_bytes: status.downloaded_bytes,
        problem: problem as i32,
        detail: status.detail.clone(),
        cached_versions: status.cached.iter().map(ToString::to_string).collect(),
    }
}

fn update_refusal(error: update::manager::UpdateError) -> Status {
    let message = format!("{:?}: {error}", error.problem);
    match error.problem {
        update::manager::Problem::Install => Status::internal(message),
        _ => Status::failed_precondition(message),
    }
}

fn reverse_gear_to_proto(status: &reverse_gear::ReverseGearStatus) -> ReverseGearStatus {
    use config::ReverseGearSource;
    let source = match status.source {
        ReverseGearSource::None => ReverseGearSourceKind::ReverseGearSourceNone,
        ReverseGearSource::Gpio => ReverseGearSourceKind::ReverseGearSourceGpio,
        ReverseGearSource::Demo => ReverseGearSourceKind::ReverseGearSourceDemo,
        ReverseGearSource::Can => ReverseGearSourceKind::ReverseGearSourceCan,
    };
    let gear = match status.gear {
        reverse_gear::Gear::Unknown => ReverseGear::Unknown,
        reverse_gear::Gear::Out => ReverseGear::Out,
        reverse_gear::Gear::In => ReverseGear::In,
    };
    ReverseGearStatus {
        configured: status.configured(),
        source: source as i32,
        gear: gear as i32,
        changed_at_unix_ms: status.changed_at_unix_ms,
    }
}

fn power_supply_to_proto(status: &power_supply::PowerSupplyStatus) -> PowerSupplyStatus {
    use power_supply::SupplyState;
    let state = match status.state {
        None => PowerSupplyState::Unspecified,
        Some(SupplyState::Idle) => PowerSupplyState::Idle,
        Some(SupplyState::PowerOn) => PowerSupplyState::PowerOn,
        Some(SupplyState::PiBoot) => PowerSupplyState::PiBoot,
        Some(SupplyState::Run) => PowerSupplyState::Run,
        Some(SupplyState::PowerOff) => PowerSupplyState::PowerOff,
    };
    PowerSupplyStatus {
        configured: status.configured,
        connected: status.connected,
        ignition: status.ignition,
        state: state as i32,
        input_voltage_volts: status.voltage_tenths.map(|tenths| f64::from(tenths) / 10.0),
        alive_count: status.alive.map(u32::from),
        firmware_version: status.firmware_version.map(|version| version.to_string()),
        service_mode: status.service_mode,
        board_temperature_celsius: status.board_temperature_celsius.map(i32::from),
    }
}

fn service_version() -> ServiceVersion {
    let parts: Vec<u32> = env!("CARNINE_VERSION")
        .split('.')
        .map(|part| {
            part.parse()
                .expect("CARNINE_VERSION must be numeric semver")
        })
        .collect();
    assert!(
        parts.len() == 3,
        "CARNINE_VERSION must be major.minor.patch"
    );
    ServiceVersion {
        major: parts[0],
        minor: parts[1],
        patch: parts[2],
    }
}

#[tonic::async_trait]
impl carnine::system_service_server::SystemService for SystemServiceImpl {
    type StreamUpdateStatusStream = Pin<
        Box<
            dyn tokio_stream::Stream<Item = Result<carnine::UpdateStatus, Status>> + Send + 'static,
        >,
    >;

    async fn get_update_status(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<carnine::UpdateStatus>, Status> {
        Ok(Response::new(self.update_status()))
    }

    async fn stream_update_status(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamUpdateStatusStream>, Status> {
        info!("update status stream opened");
        match &self.updates {
            Some(updates) => {
                let changes = tokio_stream::wrappers::WatchStream::new(updates.manager.subscribe())
                    .map(|status| Ok(update_to_proto(&status)));
                Ok(Response::new(Box::pin(changes)))
            }
            None => Ok(Response::new(Box::pin(tokio_stream::once(Ok(
                self.update_status()
            ))))),
        }
    }

    async fn check_for_update(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<carnine::UpdateStatus>, Status> {
        if let Some(updates) = &self.updates {
            updates.manager.check().await;
        }
        Ok(Response::new(self.update_status()))
    }

    async fn download_update(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<carnine::UpdateStatus>, Status> {
        let updates = self
            .updates
            .as_ref()
            .ok_or_else(|| Status::failed_precondition("updates are switched off"))?;
        updates.manager.start_download().map_err(update_refusal)?;
        Ok(Response::new(self.update_status()))
    }

    async fn install_update(
        &self,
        request: Request<carnine::InstallUpdateRequest>,
    ) -> Result<Response<carnine::UpdateStatus>, Status> {
        let updates = self
            .updates
            .as_ref()
            .ok_or_else(|| Status::failed_precondition("updates are switched off"))?;
        let requested = request.into_inner().version;
        let version = match requested.trim() {
            "" => None,
            text => Some(
                text.parse::<update::version::Version>()
                    .map_err(|error| Status::invalid_argument(format!("{error:#}")))?,
            ),
        };
        info!(version = ?version, "update install requested by a client");
        let status = updates.install(version).map_err(|error| {
            warn!(error = %error, problem = ?error.problem, "update install refused");
            update_refusal(error)
        })?;
        Ok(Response::new(update_to_proto(&status)))
    }

    type StreamSystemMetricsStream =
        Pin<Box<dyn tokio_stream::Stream<Item = Result<SystemMetrics, Status>> + Send + 'static>>;
    type StreamPowerSupplyStatusStream = Pin<
        Box<dyn tokio_stream::Stream<Item = Result<PowerSupplyStatus, Status>> + Send + 'static>,
    >;
    type StreamThermalStatusStream =
        Pin<Box<dyn tokio_stream::Stream<Item = Result<ThermalStatus, Status>> + Send + 'static>>;
    type StreamReverseGearStream = Pin<
        Box<dyn tokio_stream::Stream<Item = Result<ReverseGearStatus, Status>> + Send + 'static>,
    >;

    async fn report_ui_ready(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<CommandResponse>, Status> {
        info!("Carnine UI reported ready");
        self.power_supply.ui_ready();
        Ok(Response::new(CommandResponse {
            success: true,
            message: "UI ready".to_string(),
        }))
    }

    async fn get_system_metrics(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<SystemMetrics>, Status> {
        Ok(Response::new(self.metrics.latest()))
    }

    async fn stream_system_metrics(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamSystemMetricsStream>, Status> {
        info!("system metrics stream opened");
        // Open with the cached snapshot so a client does not have to wait a
        // whole sampling interval for its first value.
        let snapshot = tokio_stream::once(Ok(self.metrics.latest()));
        let updates = tokio_stream::wrappers::BroadcastStream::new(self.metrics.subscribe())
            .filter_map(|metrics| async move { metrics.ok().map(Ok) });
        Ok(Response::new(Box::pin(snapshot.chain(updates))))
    }

    async fn get_thermal_status(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ThermalStatus>, Status> {
        Ok(Response::new(self.metrics.thermal_status()))
    }

    async fn stream_thermal_status(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamThermalStatusStream>, Status> {
        info!("thermal status stream opened");
        // WatchStream yields the current status first, then every change, so
        // a UI started while the CPU is hot warns at once.
        let updates =
            tokio_stream::wrappers::WatchStream::new(self.metrics.subscribe_thermal()).map(Ok);
        Ok(Response::new(Box::pin(updates)))
    }

    async fn get_power_supply_status(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<PowerSupplyStatus>, Status> {
        Ok(Response::new(power_supply_to_proto(
            &self.power_supply.current(),
        )))
    }

    async fn stream_power_supply_status(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamPowerSupplyStatusStream>, Status> {
        info!("power supply status stream opened");
        // WatchStream yields the current value first, then every change.
        let updates = tokio_stream::wrappers::WatchStream::new(self.power_supply.subscribe())
            .map(|status| Ok(power_supply_to_proto(&status)));
        Ok(Response::new(Box::pin(updates)))
    }

    async fn get_licenses(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<LicenseList>, Status> {
        let dir = self.license_dir.clone();
        let documents = tokio::task::spawn_blocking(move || licenses::load(&dir))
            .await
            .map_err(|error| Status::internal(format!("reading the licences failed: {error}")))?;
        Ok(Response::new(LicenseList {
            documents: documents
                .into_iter()
                .map(|document| LicenseDocument {
                    package: document.package,
                    title: document.title,
                    text: document.text,
                })
                .collect(),
        }))
    }

    async fn set_power_supply_service_mode(
        &self,
        request: Request<PowerSupplyServiceModeRequest>,
    ) -> Result<Response<PowerSupplyStatus>, Status> {
        let enabled = request.into_inner().enabled;
        info!(enabled, "power supply service mode set by a client");
        self.power_supply.set_service_mode(enabled);
        Ok(Response::new(power_supply_to_proto(
            &self.power_supply.current(),
        )))
    }

    async fn get_ui_state(&self, _request: Request<Empty>) -> Result<Response<UiState>, Status> {
        let (last_page, language, map_follow_zoom, traffic_enabled, lane_style, lane_meters) =
            database::Database::open(&self.database_path)
                .and_then(|database| {
                    Ok((
                        database.load_last_page()?,
                        database.load_language()?,
                        database.load_map_follow_zoom()?,
                        database.load_traffic_enabled()?,
                        database.load_lane_guidance_style()?,
                        database.load_lane_guidance_meters()?,
                    ))
                })
                .map_err(|error| {
                    error!(error = %error, "loading UI state failed");
                    Status::internal(error.to_string())
                })?;
        debug!(last_page = %last_page, language = %language, "UI state loaded");
        Ok(Response::new(UiState {
            last_page: Some(last_page),
            language: Some(language),
            map_follow_zoom,
            traffic_enabled: Some(traffic_enabled),
            lane_guidance_style: lane_style,
            lane_guidance_meters: lane_meters,
        }))
    }

    async fn verify_exit_password(
        &self,
        request: Request<ExitPasswordRequest>,
    ) -> Result<Response<ExitPasswordCheck>, Status> {
        let password = request.into_inner().password;
        let store = Arc::clone(&self.exit_password);
        // Argon2 is meant to be slow; keep it off the async workers.
        let valid = tokio::task::spawn_blocking(move || store.verify(&password))
            .await
            .map_err(|error| Status::internal(error.to_string()))?;
        info!(valid, "exit password checked");
        Ok(Response::new(ExitPasswordCheck { valid }))
    }

    async fn get_display_brightness(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<DisplayBrightness>, Status> {
        Ok(Response::new(self.display_brightness()))
    }

    async fn set_display_brightness(
        &self,
        request: Request<SetDisplayBrightnessRequest>,
    ) -> Result<Response<DisplayBrightness>, Status> {
        let percent = request.into_inner().percent;
        let hub = self
            .controls
            .as_ref()
            .filter(|hub| hub.state(controls::BACKLIGHT_ID).is_some())
            .map(Arc::clone)
            .ok_or_else(|| Status::failed_precondition("no display backlight is configured"))?;
        // Writing sysfs blocks; keep it off the async workers.
        let result = tokio::task::spawn_blocking(move || {
            hub.set(controls::BACKLIGHT_ID, controls::Value::Level(percent))
        })
        .await
        .map_err(|error| Status::internal(error.to_string()))?;
        match result {
            Ok(_) => Ok(Response::new(self.display_brightness())),
            Err(controls::SetError::InvalidValue(reason)) => Err(Status::invalid_argument(reason)),
            Err(controls::SetError::Unavailable(reason)) => Err(Status::unavailable(reason)),
            Err(controls::SetError::NotFound) => Err(Status::failed_precondition(
                "no display backlight is configured",
            )),
        }
    }

    async fn get_reverse_gear(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ReverseGearStatus>, Status> {
        Ok(Response::new(reverse_gear_to_proto(
            &self.reverse_gear.current(),
        )))
    }

    async fn stream_reverse_gear(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamReverseGearStream>, Status> {
        let updates = tokio_stream::wrappers::WatchStream::new(self.reverse_gear.subscribe())
            .map(|status| Ok(reverse_gear_to_proto(&status)));
        Ok(Response::new(Box::pin(updates)))
    }

    async fn set_reverse_gear(
        &self,
        request: Request<SetReverseGearRequest>,
    ) -> Result<Response<ReverseGearStatus>, Status> {
        let gear = match ReverseGear::try_from(request.into_inner().gear) {
            Ok(ReverseGear::Unknown) => reverse_gear::Gear::Unknown,
            Ok(ReverseGear::Out) => reverse_gear::Gear::Out,
            Ok(ReverseGear::In) => reverse_gear::Gear::In,
            Ok(ReverseGear::Unspecified) | Err(_) => {
                return Err(Status::invalid_argument(
                    "gear must be REVERSE_GEAR_UNKNOWN, _OUT or _IN",
                ))
            }
        };
        info!(?gear, "SetReverseGear requested");
        match self.reverse_gear.set_demo(gear) {
            Ok(status) => Ok(Response::new(reverse_gear_to_proto(&status))),
            Err(reverse_gear::NotDemoSource(source)) => {
                warn!(?source, "SetReverseGear refused: not the demo source");
                Err(Status::failed_precondition(format!(
                    "the reverse gear comes from {source:?}; only source = \"demo\" can be set"
                )))
            }
        }
    }

    async fn set_exit_password(
        &self,
        request: Request<SetExitPasswordRequest>,
    ) -> Result<Response<CommandResponse>, Status> {
        let SetExitPasswordRequest {
            current_password,
            new_password,
        } = request.into_inner();
        let store = Arc::clone(&self.exit_password);
        let result =
            tokio::task::spawn_blocking(move || store.change(&current_password, &new_password))
                .await
                .map_err(|error| Status::internal(error.to_string()))?;
        match result {
            Ok(()) => {
                info!("exit password changed");
                Ok(Response::new(CommandResponse {
                    success: true,
                    message: "exit password changed".to_owned(),
                }))
            }
            Err(exit_password::ChangeError::WrongPassword) => {
                warn!("exit password change refused: wrong current password");
                Err(Status::permission_denied("the current password is wrong"))
            }
            Err(exit_password::ChangeError::Rejected(rejection)) => {
                Err(Status::invalid_argument(rejection.message()))
            }
            Err(exit_password::ChangeError::Storage(error)) => {
                error!(error = %error, "storing the exit password failed");
                Err(Status::internal(error.to_string()))
            }
        }
    }

    async fn save_ui_state(
        &self,
        request: Request<UiState>,
    ) -> Result<Response<CommandResponse>, Status> {
        let UiState {
            last_page,
            language,
            map_follow_zoom,
            traffic_enabled,
            lane_guidance_style,
            lane_guidance_meters,
        } = request.into_inner();
        info!(
            ?last_page,
            ?language,
            ?map_follow_zoom,
            ?traffic_enabled,
            ?lane_guidance_style,
            ?lane_guidance_meters,
            "saving UI state requested"
        );
        if last_page
            .as_ref()
            .is_some_and(|page| page.len() > MAX_UI_PAGE_NAME_LEN)
        {
            return Err(Status::invalid_argument(format!(
                "page name longer than {MAX_UI_PAGE_NAME_LEN} bytes"
            )));
        }
        if language
            .as_ref()
            .is_some_and(|code| !is_language_code(code))
        {
            return Err(Status::invalid_argument("invalid language code"));
        }
        if map_follow_zoom.is_some_and(|zoom| zoom > MAX_MAP_FOLLOW_ZOOM) {
            return Err(Status::invalid_argument(format!(
                "follow zoom above {MAX_MAP_FOLLOW_ZOOM}"
            )));
        }
        if lane_guidance_style.is_some_and(|style| LaneGuidanceStyle::try_from(style).is_err()) {
            return Err(Status::invalid_argument("unknown lane guidance style"));
        }
        if lane_guidance_meters
            .is_some_and(|meters| meters != 0 && !LANE_GUIDANCE_METERS.contains(&meters))
        {
            return Err(Status::invalid_argument(format!(
                "lane guidance distance outside {} to {} m (0 for the default)",
                LANE_GUIDANCE_METERS.start(),
                LANE_GUIDANCE_METERS.end()
            )));
        }
        // Only what the request sets: a page save must not wipe the language.
        database::Database::open(&self.database_path)
            .and_then(|database| {
                if let Some(page) = &last_page {
                    database.save_last_page(page)?;
                }
                if let Some(code) = &language {
                    database.save_language(code)?;
                }
                if let Some(zoom) = map_follow_zoom {
                    // 0 goes back to the frontend's default.
                    database.save_map_follow_zoom((zoom > 0).then_some(zoom))?;
                }
                if let Some(enabled) = traffic_enabled {
                    database.save_traffic_enabled(enabled)?;
                }
                if let Some(style) = lane_guidance_style {
                    // UNSPECIFIED goes back to the frontend's default.
                    let unspecified = LaneGuidanceStyle::Unspecified as i32;
                    database.save_lane_guidance_style((style != unspecified).then_some(style))?;
                }
                if let Some(meters) = lane_guidance_meters {
                    // 0 goes back to the frontend's default.
                    database.save_lane_guidance_meters((meters > 0).then_some(meters))?;
                }
                Ok(())
            })
            .map_err(|error| {
                error!(error = %error, "saving UI state failed");
                Status::internal(error.to_string())
            })?;
        info!(
            ?last_page,
            ?language,
            ?map_follow_zoom,
            ?traffic_enabled,
            ?lane_guidance_style,
            ?lane_guidance_meters,
            "UI state saved"
        );
        Ok(Response::new(CommandResponse {
            success: true,
            message: "UI state saved".to_string(),
        }))
    }
}

use database::ResumeState;
use media_player::MediaPlayer;

#[derive(Debug, Default)]
pub struct CarnineServiceImpl;

/// The playlist as GetPlaylist answers it, entries in order.
fn playlist_with_entries(
    database: &database::Database,
    playlist_id: i64,
) -> Result<Playlist, Status> {
    let name = database
        .playlist_name(playlist_id)
        .map_err(|error| Status::not_found(error.to_string()))?;
    let entries = database
        .playlist_entries(playlist_id)
        .map_err(|error| Status::internal(error.to_string()))?
        .into_iter()
        .map(|entry| PlaylistEntry {
            id: entry.id as u64,
            playlist_id: entry.playlist_id as u64,
            media_id: entry.media_id as u64,
            position: entry.position as u64,
        })
        .collect();
    let has_cover_art = database
        .playlist_cover_path(playlist_id)
        .map_err(|error| Status::internal(error.to_string()))?
        .is_some();
    Ok(Playlist {
        id: playlist_id as u64,
        name,
        entries,
        has_cover_art,
    })
}

fn saves_resume_state(event: i32) -> bool {
    [
        PlayerEventType::PlayerPlaybackStarted,
        PlayerEventType::PlayerTrackChanged,
        PlayerEventType::PlayerQueueFinished,
    ]
    .iter()
    .any(|kind| *kind as i32 == event)
}

#[derive(Clone)]
pub struct MediaServiceImpl {
    player: Arc<MediaPlayer>,
    database_path: PathBuf,
    media_folders: Vec<PathBuf>,
    supported_formats: Vec<String>,
    resume_mode: String,
    cover_cache_dir: PathBuf,
    library_events: broadcast::Sender<LibraryEvent>,
    next_scan_id: Arc<AtomicU64>,
    /// The volume waiting for the user's "Uebernehmen", kept so that a client
    /// which connects later still learns about it. The event is broadcast once,
    /// at the moment the volume is found - on the Pi that happens while the
    /// service starts, seconds before the UI is up, and a live-only stream
    /// would drop it and never offer the import.
    pending_music_volume: Arc<Mutex<Option<LibraryEvent>>>,
    /// Result of the last ffprobe/ffmpeg check, replayed to clients that
    /// connect later so that the UI can tell the user to install ffmpeg.
    media_tools_missing: Arc<AtomicBool>,
    media_tools_probe: fn() -> bool,
    /// Set while the backend shuts down: running scans and imports stop after
    /// the current file instead of keeping the process alive until systemd
    /// kills it (#43).
    scan_cancel: Arc<AtomicBool>,
}

/// Read only: the configuration the backend started with. Changes go into a
/// drop-in under config.d and need a restart.
pub struct ConfigServiceImpl {
    configuration: config::Config,
    install: Option<InstallSettingsAccess>,
}

/// What the expert page (#138) needs beside the running configuration.
#[derive(Clone)]
struct InstallSettingsAccess {
    /// The main file the backend started from; the page's file is in the
    /// `.d` directory beside it.
    configuration_path: PathBuf,
    exit_password: Arc<exit_password::Store>,
    /// `/proc/asound/cards`, the choices of the audio output.
    cards_path: PathBuf,
    /// One save at a time: each reads the file the last one wrote.
    saving: Arc<std::sync::Mutex<()>>,
}

impl ConfigServiceImpl {
    fn new(configuration: config::Config) -> Self {
        Self {
            configuration,
            install: None,
        }
    }

    /// Lets the service show and save the installation values; without it
    /// both RPCs answer UNAVAILABLE.
    fn with_install_settings(
        mut self,
        configuration_path: PathBuf,
        exit_password: Arc<exit_password::Store>,
        cards_path: PathBuf,
    ) -> Self {
        self.install = Some(InstallSettingsAccess {
            configuration_path,
            exit_password,
            cards_path,
            saving: Arc::new(std::sync::Mutex::new(())),
        });
        self
    }

    fn install_access(&self) -> Result<InstallSettingsAccess, Status> {
        self.install
            .clone()
            .ok_or_else(|| Status::unavailable("installation settings are not available"))
    }

    fn install_settings(
        &self,
        access: &InstallSettingsAccess,
        texts: install_settings::Texts,
    ) -> Result<InstallSettings, Status> {
        let cards = audio_output::read_cards(&access.cards_path);
        let shown = install_settings::show(&access.configuration_path, &self.configuration, &cards)
            .map_err(|error| Status::internal(format!("{error:#}")))?;
        Ok(install_settings_to_proto(
            &shown,
            texts,
            &self.configuration,
            &access
                .configuration_path
                .with_extension("d")
                .join(config::UI_DROP_IN),
        ))
    }

    fn snapshot(&self) -> Configuration {
        configuration_to_proto(&self.configuration)
    }
}

impl MediaServiceImpl {
    fn from_player(
        player: MediaPlayer,
        database_path: PathBuf,
        media_folders: Vec<PathBuf>,
        supported_formats: Vec<String>,
        resume_mode: String,
        cover_cache_dir: PathBuf,
    ) -> Self {
        let (library_events, _) = broadcast::channel(64);
        let lookup_database = database_path.clone();
        player.set_duration_lookup(Box::new(move |path| {
            database::Database::open(&lookup_database)
                .and_then(|database| database.duration_by_path(path))
                .unwrap_or_else(|error| {
                    warn!(%error, path, "track duration lookup failed");
                    None
                })
        }));
        Self {
            player: Arc::new(player),
            database_path,
            media_folders,
            supported_formats,
            resume_mode,
            cover_cache_dir,
            library_events,
            next_scan_id: Arc::new(AtomicU64::new(1)),
            pending_music_volume: Arc::new(Mutex::new(None)),
            media_tools_missing: Arc::new(AtomicBool::new(false)),
            media_tools_probe: database::media_tools_available,
            scan_cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Runs the ffprobe/ffmpeg check and remembers the result; returns true
    /// when the tools are missing.
    fn check_media_tools(&self) -> bool {
        let missing = !(self.media_tools_probe)();
        if missing {
            warn!("ffprobe/ffmpeg cannot be started; media is imported without artist, duration and cover");
        }
        self.media_tools_missing.store(missing, Ordering::Relaxed);
        missing
    }

    fn media_tools_missing_event(scan_id: u64) -> LibraryEvent {
        LibraryEvent {
            event: LibraryEventType::LibraryMetadataToolMissing as i32,
            scan_id,
            message: "ffprobe/ffmpeg not found".to_string(),
            ..Default::default()
        }
    }

    fn new_runtime(
        database_path: PathBuf,
        media_folders: Vec<PathBuf>,
        supported_formats: Vec<String>,
        resume_mode: String,
        cover_cache_dir: PathBuf,
        audio: &config::AudioConfig,
    ) -> Result<Self> {
        let service = Self::from_player(
            MediaPlayer::new(audio.channels, audio.rear_level()),
            database_path,
            media_folders,
            supported_formats,
            resume_mode,
            cover_cache_dir,
        );
        // Also at startup, so the UI shows the hint before anyone rescans.
        service.check_media_tools();
        Ok(service)
    }

    #[cfg(test)]
    fn with_player(
        player: MediaPlayer,
        database_path: PathBuf,
        media_folders: Vec<PathBuf>,
        supported_formats: Vec<String>,
        resume_mode: String,
        cover_cache_dir: PathBuf,
    ) -> Self {
        let mut service = Self::from_player(
            player,
            database_path,
            media_folders,
            supported_formats,
            resume_mode,
            cover_cache_dir,
        );
        // Scan event sequences must not depend on the host having ffmpeg.
        service.media_tools_probe = || true;
        service
    }

    /// Also keeps the playlist's own place (#68). A loose track saves its
    /// path instead and leaves every playlist's place alone.
    fn save_resume_state(&self) -> anyhow::Result<()> {
        let database = database::Database::open(&self.database_path)?;
        let playlist_id = self.player.playlist_id();
        let media_path = self.player.loose_track_path();
        database.save_resume_state(&ResumeState {
            playlist_id,
            playlist_entry_id: self.player.playlist_entry_id(),
            position_ms: self.player.position_ms(),
            media_path,
            resume_mode: self.resume_mode.clone(),
            repeat_mode: self.player.repeat_mode().as_str_name().to_string(),
            shuffle_enabled: self.player.shuffle_enabled(),
        })
    }

    /// Saved at once, not only on stop and SIGTERM: in the car the power goes
    /// without a shutdown. The setting itself has taken effect either way, so
    /// a failed save is logged rather than failing the request.
    fn save_resume_state_after_setting(&self, setting: &str) {
        if let Err(error) = self.save_resume_state() {
            warn!(%error, "failed to save resume state after changing {setting}");
        }
    }

    /// Saves the resume state whenever a track starts, changes or the queue
    /// runs out. Only stop and SIGTERM saved it before, so after a queue ran
    /// to its end the next PlayPlaylist picked up a position from long ago
    /// (#26), and after a power cut the car resumed at an old track.
    fn spawn_resume_saver(&self) {
        let service = self.clone();
        let mut events = self.player.subscribe_events();
        tokio::spawn(async move {
            loop {
                match events.recv().await {
                    Ok(event) if saves_resume_state(event.event) => {
                        if let Err(error) = service.save_resume_state() {
                            warn!(%error, "failed to save resume state after a track change");
                        }
                    }
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });
    }

    /// [`Self::restore_resume_state`] for the start (#355): a resume state
    /// that cannot be restored is logged and the backend starts with what it
    /// has, rather than ending `run()` and failing the same way after every
    /// restart by systemd. The state stays: a cause such as a missing audio
    /// output may be gone at the next start. Returns whether it worked.
    fn restore_resume_state_at_start(&self) -> bool {
        match self.restore_resume_state() {
            Ok(()) => true,
            Err(error) => {
                warn!(
                    error = format!("{error:#}"),
                    "resume state not restored; the backend starts without it"
                );
                false
            }
        }
    }

    fn restore_resume_state(&self) -> anyhow::Result<()> {
        let database = database::Database::open(&self.database_path)?;
        let Some(state) = database.load_resume_state()? else {
            return Ok(());
        };
        // Before the playlist loads, so that it builds its shuffle order.
        self.player.set_repeat_mode(
            RepeatMode::from_str_name(&state.repeat_mode).unwrap_or(RepeatMode::RepeatOff),
        );
        self.player.set_shuffle_mode(state.shuffle_enabled);
        info!(
            repeat_mode = %state.repeat_mode,
            shuffle_enabled = state.shuffle_enabled,
            "playback modes restored"
        );
        let Some(playlist_id) = state.playlist_id else {
            // What played last was a loose track (#68): it comes back like a
            // playlist would, at its place.
            if let Some(path) = state.media_path {
                self.player
                    .restore_path(&path, state.position_ms, &self.resume_mode)?;
            }
            return Ok(());
        };
        let entries = database.playlist_media_paths(playlist_id)?;
        self.player.play_playlist(
            playlist_id,
            entries,
            state.playlist_entry_id,
            state.position_ms,
            &self.resume_mode,
        )?;
        Ok(())
    }

    /// `[media] rescan_on_start` (#286): reads the media folders once in the
    /// background, as the "Rescan" button would, so a fresh library is
    /// filled without anyone pressing it. Clients listening on
    /// `StreamLibraryEvents` see the scan like any other.
    fn spawn_start_scan(&self) -> tokio::task::JoinHandle<()> {
        let service = self.clone();
        tokio::task::spawn_blocking(move || {
            info!(folders = service.media_folders.len(), "media scan at start");
            match service.scan_events() {
                Ok(events) => {
                    if let Some(last) = events.last() {
                        info!(
                            imported = last.imported,
                            completed = last.event == LibraryEventType::LibraryScanCompleted as i32,
                            "media scan at start finished"
                        );
                    }
                    for event in events {
                        if event.event == LibraryEventType::LibraryError as i32 {
                            warn!(path = %event.path, message = %event.message, "media scan at start");
                        }
                        let _ = service.library_events.send(event);
                    }
                }
                Err(error) => warn!(%error, "media scan at start failed"),
            }
        })
    }

    /// Makes running scans and imports stop after the current file.
    fn cancel_scans(&self) {
        self.scan_cancel.store(true, Ordering::Relaxed);
    }

    fn scan_events(&self) -> anyhow::Result<Vec<LibraryEvent>> {
        let database = database::Database::open(&self.database_path)?;
        let scan_id = self.next_scan_id.fetch_add(1, Ordering::Relaxed);
        let mut events = vec![LibraryEvent {
            event: LibraryEventType::LibraryScanStarted as i32,
            scan_id,
            ..Default::default()
        }];
        if self.check_media_tools() {
            events.push(Self::media_tools_missing_event(scan_id));
        }
        let mut processed = 0_u64;
        let mut imported = 0_u64;
        for folder in &self.media_folders {
            if self.scan_cancel.load(Ordering::Relaxed) {
                break;
            }
            match database.rescan_folder(
                folder,
                &self.supported_formats,
                &self.cover_cache_dir,
                &self.scan_cancel,
            ) {
                Ok(count) => {
                    imported += count as u64;
                    processed += count as u64;
                    events.push(LibraryEvent {
                        event: LibraryEventType::LibraryProgress as i32,
                        scan_id,
                        processed,
                        imported,
                        path: folder.display().to_string(),
                        ..Default::default()
                    });
                }
                Err(error) => events.push(LibraryEvent {
                    event: LibraryEventType::LibraryError as i32,
                    scan_id,
                    path: folder.display().to_string(),
                    message: error.to_string(),
                    ..Default::default()
                }),
            }
        }
        // A cancelled scan did not complete; a UI waiting for COMPLETED must
        // not show "done" for it.
        if self.scan_cancel.load(Ordering::Relaxed) {
            events.push(LibraryEvent {
                event: LibraryEventType::LibraryError as i32,
                scan_id,
                processed,
                imported,
                message: "scan cancelled".to_string(),
                ..Default::default()
            });
            return Ok(events);
        }
        events.push(LibraryEvent {
            event: LibraryEventType::LibraryScanCompleted as i32,
            scan_id,
            processed,
            imported,
            ..Default::default()
        });
        Ok(events)
    }

    pub(crate) fn discover_music_volume(
        &self,
        source_label: String,
        source_path: PathBuf,
    ) -> anyhow::Result<()> {
        info!(
            label = %source_label,
            path = %source_path.display(),
            exists = source_path.exists(),
            is_directory = source_path.is_dir(),
            "scanning music volume"
        );
        let matching_files = database::find_audio_files(&source_path, &["mp3".to_string()])?.len();
        info!(
            label = %source_label,
            path = %source_path.display(),
            matching_files,
            "music volume scan completed"
        );
        if matching_files == 0 {
            return Ok(());
        }
        info!(
            label = %source_label,
            path = %source_path.display(),
            matching_files,
            "music found on volume"
        );
        let event = LibraryEvent {
            event: LibraryEventType::LibraryMusicFound as i32,
            scan_id: self.next_scan_id.fetch_add(1, Ordering::Relaxed),
            source_label,
            source_path: source_path.display().to_string(),
            matching_files: matching_files as u64,
            message: format!("found {matching_files} MP3 file(s)"),
            ..Default::default()
        };
        self.remember_pending_music_volume(event.clone());
        let _ = self.library_events.send(event);
        Ok(())
    }

    /// Keeps the offer for clients that connect after it was broadcast, and
    /// replaces an older offer for the same volume.
    fn remember_pending_music_volume(&self, event: LibraryEvent) {
        match self.pending_music_volume.lock() {
            Ok(mut pending) => *pending = Some(event),
            Err(error) => warn!(%error, "pending music volume lock was poisoned"),
        }
    }

    fn take_pending_music_volume(&self) -> Option<LibraryEvent> {
        self.pending_music_volume.lock().ok()?.clone()
    }

    fn clear_pending_music_volume(&self) {
        if let Ok(mut pending) = self.pending_music_volume.lock() {
            *pending = None;
        }
    }

    /// A mounted volume went away: tells the clients, so the offer they show
    /// goes, and drops it for clients that connect afterwards - a stick
    /// pulled out must not be offered for import.
    pub(crate) fn music_volume_gone(&self, source_path: &Path) {
        let source_path = source_path.display().to_string();
        info!(path = %source_path, "music volume gone");
        if let Ok(mut pending) = self.pending_music_volume.lock() {
            if pending
                .as_ref()
                .is_some_and(|event| event.source_path == source_path)
            {
                *pending = None;
            }
        }
        let _ = self.library_events.send(LibraryEvent {
            event: LibraryEventType::LibraryMusicGone as i32,
            source_path,
            ..Default::default()
        });
    }

    fn import_music_volume(&self, source_path: PathBuf) -> anyhow::Result<Vec<LibraryEvent>> {
        if !source_path.is_absolute() || !source_path.starts_with("/media") {
            bail!("music source must be a mounted path below /media");
        }
        self.copy_music_volume(source_path)
    }

    /// The import itself, once the source is known to be a mounted volume:
    /// copies the MP3 files below `source_path` into the first media folder,
    /// keeping their folders, with each folder's cover image once.
    fn copy_music_volume(&self, source_path: PathBuf) -> anyhow::Result<Vec<LibraryEvent>> {
        let target_root = self
            .media_folders
            .first()
            .context("no internal media folder configured")?;
        let files = database::find_audio_files(&source_path, &["mp3".to_string()])?;
        let scan_id = self.next_scan_id.fetch_add(1, Ordering::Relaxed);
        let mut events = vec![LibraryEvent {
            event: LibraryEventType::LibraryImportStarted as i32,
            scan_id,
            matching_files: files.len() as u64,
            source_path: source_path.display().to_string(),
            ..Default::default()
        }];
        let mut cover_copied_dirs = std::collections::HashSet::new();
        for (index, source_file) in files.iter().enumerate() {
            if self.scan_cancel.load(Ordering::Relaxed) {
                bail!("import from {} cancelled", source_path.display());
            }
            let relative_path = source_file
                .strip_prefix(&source_path)
                .context("music file is outside the mounted source")?;
            let target_file = target_root.join(relative_path);
            if let Some(parent) = target_file.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(source_file, &target_file)?;

            if let Some(source_dir) = source_file.parent() {
                if cover_copied_dirs.insert(source_dir.to_path_buf()) {
                    if let Some(cover_source) = database::find_folder_cover_image(source_dir) {
                        if let Some(cover_target) = target_file
                            .parent()
                            .and_then(|dir| cover_source.file_name().map(|name| dir.join(name)))
                        {
                            if !cover_target.exists() {
                                fs::copy(&cover_source, &cover_target)?;
                            }
                        }
                    }
                }
            }
            events.push(LibraryEvent {
                event: LibraryEventType::LibraryImportProgress as i32,
                scan_id,
                processed: (index + 1) as u64,
                imported: (index + 1) as u64,
                path: target_file.display().to_string(),
                source_path: source_path.display().to_string(),
                ..Default::default()
            });
        }
        events.push(LibraryEvent {
            event: LibraryEventType::LibraryImportCompleted as i32,
            scan_id,
            processed: files.len() as u64,
            imported: files.len() as u64,
            source_path: source_path.display().to_string(),
            message: format!("imported {} MP3 file(s)", files.len()),
            ..Default::default()
        });
        // The offer has been taken up; a client connecting now must not be
        // asked about the same volume again.
        self.clear_pending_music_volume();
        Ok(events)
    }
}

#[tonic::async_trait]
impl ConfigService for ConfigServiceImpl {
    async fn get_configuration(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Configuration>, Status> {
        Ok(Response::new(self.snapshot()))
    }

    async fn get_install_settings(
        &self,
        request: Request<GetInstallSettingsRequest>,
    ) -> Result<Response<InstallSettings>, Status> {
        let access = self.install_access()?;
        let texts = install_settings::Texts::for_language(&request.into_inner().language);
        Ok(Response::new(self.install_settings(&access, texts)?))
    }

    async fn save_install_settings(
        &self,
        request: Request<SaveInstallSettingsRequest>,
    ) -> Result<Response<InstallSettings>, Status> {
        let access = self.install_access()?;
        let request = request.into_inner();
        let texts = install_settings::Texts::for_language(&request.language);
        let changes: Vec<install_settings::Change> = request
            .changes
            .into_iter()
            .map(|change| {
                use carnine::install_setting_change::Change;
                match change.change {
                    Some(Change::Value(value)) => Ok((change.key, Some(value))),
                    Some(Change::Reset(true)) => Ok((change.key, None)),
                    _ => Err(Status::invalid_argument(format!(
                        "{}: neither a value nor reset",
                        change.key
                    ))),
                }
            })
            .collect::<Result<_, _>>()?;
        let keys: Vec<String> = changes.iter().map(|(key, _)| key.clone()).collect();
        let saving = access.clone();
        // Argon2 and the file are blocking work; keep them off the workers.
        let result = tokio::task::spawn_blocking(move || {
            if !saving.exit_password.verify(&request.password) {
                return Err(Status::permission_denied("wrong exit password"));
            }
            let _one_at_a_time = saving
                .saving
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            install_settings::save(&saving.configuration_path, &changes, |key| {
                std::env::var_os(key)
            })
            .map_err(|error| match error {
                install_settings::SaveError::Storage(_) => Status::internal(error.message()),
                _ => Status::invalid_argument(error.message()),
            })
        })
        .await
        .map_err(|error| Status::internal(error.to_string()))?;
        match &result {
            Ok(path) => {
                info!(?keys, file = %path.display(), "installation settings saved; they apply after a restart")
            }
            Err(status) => {
                warn!(?keys, code = ?status.code(), message = status.message(), "installation settings not saved")
            }
        }
        result?;
        Ok(Response::new(self.install_settings(&access, texts)?))
    }
}

fn install_settings_to_proto(
    shown: &[install_settings::Shown],
    texts: install_settings::Texts,
    configuration: &config::Config,
    ui_drop_in_path: &Path,
) -> InstallSettings {
    use install_settings::Kind;
    let settings: Vec<InstallSetting> = shown
        .iter()
        .map(|entry| {
            let setting = entry.setting;
            let mut out = InstallSetting {
                key: setting.key.to_string(),
                group: texts.group(setting).to_string(),
                label: texts.label(setting).to_string(),
                help: texts.help(setting).to_string(),
                default_value: setting.default.to_string(),
                optional: setting.optional,
                value: entry.value.clone(),
                origin: entry
                    .origin
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default(),
                restart_pending: entry.restart_pending(),
                ..Default::default()
            };
            let choice = |(value, label): (&str, &str)| InstallSettingChoice {
                value: value.to_string(),
                label: label.to_string(),
            };
            let kind = match setting.kind {
                Kind::Bool => InstallSettingKind::Bool,
                Kind::Integer { min, max, unit } => {
                    out.min = min;
                    out.max = max;
                    out.unit = unit.to_string();
                    InstallSettingKind::Integer
                }
                Kind::Choice { choices, .. } => {
                    out.choices = choices
                        .iter()
                        .map(|&(value, german)| {
                            choice((value, texts.choice(setting, value, german)))
                        })
                        .collect();
                    InstallSettingKind::Choice
                }
                Kind::SoundCard => {
                    out.choices = entry
                        .cards
                        .iter()
                        .map(|(value, label)| choice((value, label)))
                        .collect();
                    InstallSettingKind::SoundCard
                }
                Kind::Text { max_len } => {
                    out.max_length = max_len as u32;
                    InstallSettingKind::Text
                }
            };
            out.set_kind(kind);
            out
        })
        .collect();
    InstallSettings {
        restart_required: settings.iter().any(|setting| setting.restart_pending),
        settings,
        ui_drop_in_error: configuration.ui_drop_in_error.clone().unwrap_or_default(),
        ui_drop_in_path: ui_drop_in_path.display().to_string(),
        config_problems: configuration
            .left_out
            .iter()
            .map(|left| carnine::ConfigProblem {
                file: left.file.display().to_string(),
                error: left.error.clone(),
            })
            .collect(),
        safe_mode: configuration.safe_mode,
    }
}

/// Whether the player has an output device; asked for each new event stream.
type OutputAvailable = Arc<dyn Fn() -> bool + Send + Sync>;

pub struct AudioServiceImpl {
    events: broadcast::Sender<AudioEvent>,
    volume: Arc<audio_volume::AudioVolume>,
    output_available: OutputAvailable,
    /// `[audio] output_card`/`mixer_control` and where the cards are listed.
    output: audio_output::OutputChoice,
    cards_path: PathBuf,
}

impl AudioServiceImpl {
    #[cfg(test)]
    fn new() -> Self {
        let (events, _) = broadcast::channel(32);
        Self::with_events(
            events,
            Arc::new(audio_volume::AudioVolume::new(PathBuf::from(
                "/var/lib/carnine/audio-volume",
            ))),
            Arc::new(|| true),
        )
    }

    fn with_events(
        events: broadcast::Sender<AudioEvent>,
        volume: Arc<audio_volume::AudioVolume>,
        output_available: OutputAvailable,
    ) -> Self {
        Self {
            events,
            volume,
            output_available,
            output: audio_output::OutputChoice::default(),
            cards_path: PathBuf::from(audio_output::PROC_CARDS),
        }
    }

    fn with_output(mut self, output: audio_output::OutputChoice, cards_path: PathBuf) -> Self {
        self.output = output;
        self.cards_path = cards_path;
        self
    }

    fn audio_outputs(&self) -> AudioOutputs {
        let cards = audio_output::read_cards(&self.cards_path);
        // The mixer that is really set: card 0 when the configured card is
        // not there, as at start.
        let (effective, _) = self.output.resolve(&cards);
        let configured = self.output.card.clone().unwrap_or_default();
        AudioOutputs {
            configured_card_present: configured.is_empty()
                || cards.iter().any(|card| card.id == configured),
            outputs: cards
                .into_iter()
                .map(|card| AudioOutput {
                    configured: card.id == configured,
                    card_id: card.id,
                    index: card.index,
                    name: card.name,
                })
                .collect(),
            configured_card: configured,
            mixer_card: effective.mixer_card().to_string(),
            mixer_control: effective.mixer_control().to_string(),
        }
    }

    pub fn publish(&self, event: AudioEventType, message: impl Into<String>) {
        let _ = self.events.send(AudioEvent {
            event: event as i32,
            message: message.into(),
        });
    }
}

#[tonic::async_trait]
impl CarnineService for CarnineServiceImpl {
    async fn get_can_data(
        &self,
        request: Request<CanDataRequest>,
    ) -> Result<Response<CanDataResponse>, Status> {
        let req = request.into_inner();
        info!("Received CAN data request for sensor: {}", req.sensor_id);

        let data = vec![CanData {
            sensor_id: req.sensor_id.clone(),
            value: 42.0,
            timestamp: chrono::Utc::now().timestamp(),
        }];

        let response = CanDataResponse { data };
        Ok(Response::new(response))
    }
}

#[tonic::async_trait]
impl MediaService for MediaServiceImpl {
    type StreamPlayerEventsStream =
        Pin<Box<dyn futures_util::Stream<Item = Result<PlayerEvent, Status>> + Send>>;
    type ImportMusicVolumeStream =
        tokio_stream::Iter<std::vec::IntoIter<Result<LibraryEvent, Status>>>;
    type RescanMediaStream = tokio_stream::Iter<std::vec::IntoIter<Result<LibraryEvent, Status>>>;
    type StreamLibraryEventsStream =
        Pin<Box<dyn futures_util::Stream<Item = Result<LibraryEvent, Status>> + Send>>;

    async fn get_service_version(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ServiceVersion>, Status> {
        Ok(Response::new(service_version()))
    }

    async fn play(
        &self,
        request: Request<PlayRequest>,
    ) -> Result<Response<CommandResponse>, Status> {
        self.command("play", request.into_inner().media_path)
    }

    async fn pause(&self, _request: Request<Empty>) -> Result<Response<CommandResponse>, Status> {
        self.command("pause", String::new())
    }

    async fn stop(&self, _request: Request<Empty>) -> Result<Response<CommandResponse>, Status> {
        self.command("stop", String::new())
    }

    async fn next(&self, _request: Request<Empty>) -> Result<Response<CommandResponse>, Status> {
        self.command("next", String::new())
    }

    async fn previous(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<CommandResponse>, Status> {
        self.command("previous", String::new())
    }

    async fn seek(
        &self,
        request: Request<SeekRequest>,
    ) -> Result<Response<CommandResponse>, Status> {
        let response = self.command("seek", request.into_inner().delta_ms.to_string())?;
        // docs/20: a seek's position is saved at once, the power may go next.
        self.save_resume_state_after_setting("the position");
        Ok(response)
    }

    async fn restart_current_track(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<CommandResponse>, Status> {
        self.command("restart", String::new())
    }

    async fn play_queue_entry(
        &self,
        request: Request<PlayQueueEntryRequest>,
    ) -> Result<Response<CommandResponse>, Status> {
        let request = request.into_inner();
        check_queue_playlist(request.playlist_id, self.player.playlist_id())?;
        self.command("queue-entry", request.index.to_string())
    }

    async fn play_playlist(
        &self,
        request: Request<PlayPlaylistRequest>,
    ) -> Result<Response<CommandResponse>, Status> {
        let playlist_id = request.into_inner().playlist_id as i64;
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        // The playlist's own place, whatever played in between (#68).
        let (resume_entry_id, resume_position_ms) = database
            .load_playlist_resume(playlist_id)
            .map_err(|error| Status::internal(error.to_string()))?
            .unwrap_or((None, 0));
        let entries = database
            .playlist_media_paths(playlist_id)
            .map_err(|error| Status::not_found(error.to_string()))?;
        let message = self
            .player
            .play_playlist(
                playlist_id,
                entries,
                resume_entry_id,
                resume_position_ms,
                &self.resume_mode,
            )
            .map_err(|error| Status::failed_precondition(error.to_string()))?;
        self.save_resume_state()
            .map_err(|error| Status::internal(error.to_string()))?;
        Ok(Response::new(CommandResponse {
            success: true,
            message,
        }))
    }

    async fn get_player_state(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<PlayerState>, Status> {
        Ok(Response::new(self.player.player_state()))
    }

    async fn search_media(
        &self,
        request: Request<SearchMediaRequest>,
    ) -> Result<Response<SearchMediaResponse>, Status> {
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        let items = database
            .search_media(&request.into_inner().query)
            .map_err(|error| Status::internal(error.to_string()))?
            .into_iter()
            .map(|media| carnine::MediaItem {
                id: media.id as u64,
                source_id: media.source_id as u64,
                path: media.path,
                title: media.title,
                artist: media.artist,
                duration_ms: media.duration_ms,
                status: media.status,
                has_cover_art: media.cover_path.is_some(),
            })
            .collect();
        Ok(Response::new(SearchMediaResponse { items }))
    }

    async fn import_music_volume(
        &self,
        request: Request<ImportMusicVolumeRequest>,
    ) -> Result<Response<Self::ImportMusicVolumeStream>, Status> {
        let source_path = PathBuf::from(request.into_inner().source_path);
        if source_path.as_os_str().is_empty() {
            return Err(Status::invalid_argument("source_path is required"));
        }
        // Copying and scanning take minutes; off the async worker threads.
        let service = self.clone();
        let events = tokio::task::spawn_blocking(move || service.import_music_volume(source_path))
            .await
            .map_err(|error| Status::internal(error.to_string()))?
            .map_err(|error| Status::internal(error.to_string()))?;
        for event in &events {
            let _ = self.library_events.send(event.clone());
        }
        Ok(Response::new(tokio_stream::iter(
            events.into_iter().map(Ok).collect::<Vec<_>>(),
        )))
    }

    async fn rescan_media(
        &self,
        _request: Request<RescanMediaRequest>,
    ) -> Result<Response<Self::RescanMediaStream>, Status> {
        // A full scan runs ffprobe and ffmpeg per changed file and can take
        // long; it must not hold one of the async worker threads (#43).
        let service = self.clone();
        let events = tokio::task::spawn_blocking(move || service.scan_events())
            .await
            .map_err(|error| Status::internal(error.to_string()))?
            .map_err(|error| Status::internal(error.to_string()))?;
        for event in &events {
            let _ = self.library_events.send(event.clone());
        }
        let events = events.into_iter().map(Ok).collect::<Vec<_>>();
        Ok(Response::new(tokio_stream::iter(events)))
    }

    async fn stream_library_events(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamLibraryEventsStream>, Status> {
        let updates = tokio_stream::wrappers::BroadcastStream::new(self.library_events.subscribe())
            .filter_map(|event| async move {
                match event {
                    Ok(event) => Some(Ok(event)),
                    Err(tokio_stream::wrappers::errors::BroadcastStreamRecvError::Lagged(
                        count,
                    )) => {
                        warn!(
                            count,
                            "library event subscriber lagged; events were dropped"
                        );
                        None
                    }
                }
            });
        // A volume found before this client connected is replayed first, the
        // way the player stream opens with its snapshot.
        let tools_missing = self
            .media_tools_missing
            .load(Ordering::Relaxed)
            .then(|| Self::media_tools_missing_event(0));
        let pending = tokio_stream::iter(
            tools_missing
                .into_iter()
                .chain(self.take_pending_music_volume())
                .map(Ok)
                .collect::<Vec<_>>(),
        );
        Ok(Response::new(Box::pin(pending.chain(updates))))
    }

    async fn create_playlist(
        &self,
        request: Request<CreatePlaylistRequest>,
    ) -> Result<Response<Playlist>, Status> {
        let name = request.into_inner().name;
        if name.trim().is_empty() {
            return Err(Status::invalid_argument("playlist name must not be empty"));
        }
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        let id = database
            .create_playlist(&name)
            .map_err(|error| Status::already_exists(error.to_string()))?;
        let _ = self.library_events.send(LibraryEvent {
            event: LibraryEventType::PlaylistCreated as i32,
            playlist_id: id as u64,
            playlist_name: name.clone(),
            ..Default::default()
        });
        Ok(Response::new(Playlist {
            id: id as u64,
            name,
            entries: Vec::new(),
            has_cover_art: false,
        }))
    }

    async fn list_playlists(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ListPlaylistsResponse>, Status> {
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        let playlists = database
            .playlists()
            .map_err(|error| Status::internal(error.to_string()))?
            .into_iter()
            .map(|playlist| Playlist {
                id: playlist.id as u64,
                name: playlist.name,
                entries: Vec::new(),
                has_cover_art: false,
            })
            .collect();
        Ok(Response::new(ListPlaylistsResponse { playlists }))
    }

    async fn add_playlist_entry(
        &self,
        request: Request<AddPlaylistEntryRequest>,
    ) -> Result<Response<PlaylistEntry>, Status> {
        let request = request.into_inner();
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        let id = database
            .add_playlist_entry(request.playlist_id as i64, request.media_id as i64)
            .map_err(|error| Status::invalid_argument(error.to_string()))?;
        let entries = database
            .playlist_entries(request.playlist_id as i64)
            .map_err(|error| Status::internal(error.to_string()))?;
        let entry = entries
            .into_iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| Status::internal("created playlist entry was not found"))?;
        let entry_proto = PlaylistEntry {
            id: entry.id as u64,
            playlist_id: entry.playlist_id as u64,
            media_id: entry.media_id as u64,
            position: entry.position as u64,
        };
        let _ = self.library_events.send(LibraryEvent {
            event: LibraryEventType::PlaylistEntryAdded as i32,
            playlist_id: entry_proto.playlist_id,
            ..Default::default()
        });
        Ok(Response::new(entry_proto))
    }

    async fn get_playlist(
        &self,
        request: Request<GetPlaylistRequest>,
    ) -> Result<Response<Playlist>, Status> {
        let playlist_id = request.into_inner().playlist_id as i64;
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        playlist_with_entries(&database, playlist_id).map(Response::new)
    }

    async fn rename_playlist(
        &self,
        request: Request<RenamePlaylistRequest>,
    ) -> Result<Response<Playlist>, Status> {
        let request = request.into_inner();
        let name = request.name.trim().to_string();
        if name.is_empty() {
            return Err(Status::invalid_argument("playlist name must not be empty"));
        }
        let playlist_id = request.playlist_id as i64;
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        match database
            .rename_playlist(playlist_id, &name)
            .map_err(|error| Status::internal(error.to_string()))?
        {
            database::RenameOutcome::Renamed => {}
            database::RenameOutcome::NotFound => {
                return Err(Status::not_found(format!("no playlist {playlist_id}")))
            }
            database::RenameOutcome::NameTaken => {
                return Err(Status::already_exists(format!(
                    "a playlist named {name:?} exists already"
                )))
            }
        }
        let _ = self.library_events.send(LibraryEvent {
            event: LibraryEventType::PlaylistRenamed as i32,
            playlist_id: request.playlist_id,
            playlist_name: name.clone(),
            ..Default::default()
        });
        Ok(Response::new(Playlist {
            id: request.playlist_id,
            name,
            entries: Vec::new(),
            has_cover_art: false,
        }))
    }

    async fn delete_playlist(
        &self,
        request: Request<DeletePlaylistRequest>,
    ) -> Result<Response<Empty>, Status> {
        let playlist_id = request.into_inner().playlist_id as i64;
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        if !database
            .delete_playlist(playlist_id)
            .map_err(|error| Status::internal(error.to_string()))?
        {
            return Err(Status::not_found(format!("no playlist {playlist_id}")));
        }
        if self.player.playlist_id() == Some(playlist_id) {
            self.player.forget_playlist(playlist_id);
            self.save_resume_state_after_setting("deleting the loaded playlist");
        }
        let _ = self.library_events.send(LibraryEvent {
            event: LibraryEventType::PlaylistDeleted as i32,
            playlist_id: playlist_id as u64,
            ..Default::default()
        });
        Ok(Response::new(Empty {}))
    }

    async fn remove_playlist_entry(
        &self,
        request: Request<RemovePlaylistEntryRequest>,
    ) -> Result<Response<Playlist>, Status> {
        let entry_id = request.into_inner().entry_id as i64;
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        let Some(playlist_id) = database
            .remove_playlist_entry(entry_id)
            .map_err(|error| Status::internal(error.to_string()))?
        else {
            return Err(Status::not_found(format!("no playlist entry {entry_id}")));
        };
        if self.player.playlist_id() == Some(playlist_id) {
            let player = Arc::clone(&self.player);
            let moved_on =
                tokio::task::spawn_blocking(move || player.remove_playlist_entry(entry_id))
                    .await
                    .map_err(|error| Status::internal(error.to_string()))?;
            // The entry is gone either way; a track that failed to start is
            // the player's error, reported on its stream.
            if let Err(error) = moved_on {
                warn!(%error, entry_id, "player could not go on after a removed entry");
            }
            self.save_resume_state_after_setting("removing a playlist entry");
        }
        let _ = self.library_events.send(LibraryEvent {
            event: LibraryEventType::PlaylistEntryRemoved as i32,
            playlist_id: playlist_id as u64,
            ..Default::default()
        });
        playlist_with_entries(&database, playlist_id).map(Response::new)
    }

    async fn get_cover_art(
        &self,
        request: Request<GetCoverArtRequest>,
    ) -> Result<Response<GetCoverArtResponse>, Status> {
        let database = database::Database::open(&self.database_path)
            .map_err(|error| Status::internal(error.to_string()))?;
        let cover_path = match request.into_inner().target {
            Some(CoverArtTarget::MediaId(media_id)) => database
                .media_by_id(media_id as i64)
                .map_err(|error| Status::internal(error.to_string()))?
                .and_then(|media| media.cover_path),
            Some(CoverArtTarget::PlaylistId(playlist_id)) => database
                .playlist_cover_path(playlist_id as i64)
                .map_err(|error| Status::internal(error.to_string()))?,
            None => {
                return Err(Status::invalid_argument(
                    "media_id or playlist_id is required",
                ))
            }
        };
        let Some(file_name) = cover_path else {
            return Err(Status::not_found("no cover art available"));
        };
        let file_path = self.cover_cache_dir.join(&file_name);
        let data =
            std::fs::read(&file_path).map_err(|error| Status::internal(error.to_string()))?;
        let mime_type = match file_path
            .extension()
            .and_then(|extension| extension.to_str())
        {
            Some("png") => "image/png",
            _ => "image/jpeg",
        }
        .to_string();
        Ok(Response::new(GetCoverArtResponse { data, mime_type }))
    }

    async fn set_repeat_mode(
        &self,
        request: Request<SetRepeatModeRequest>,
    ) -> Result<Response<CommandResponse>, Status> {
        let mode = request.into_inner().mode();
        self.player.set_repeat_mode(mode);
        // In the journal, so a track that plays in a loop can be traced back
        // to "repeat track" (14.10., jeep-pi).
        info!(mode = mode.as_str_name(), "repeat mode set");
        self.save_resume_state_after_setting("repeat mode");
        Ok(Response::new(CommandResponse {
            success: true,
            message: format!("repeat mode set to {}", mode.as_str_name()),
        }))
    }

    async fn set_shuffle_mode(
        &self,
        request: Request<SetShuffleModeRequest>,
    ) -> Result<Response<CommandResponse>, Status> {
        let enabled = request.into_inner().enabled;
        self.player.set_shuffle_mode(enabled);
        info!(enabled, "shuffle mode set");
        self.save_resume_state_after_setting("shuffle mode");
        Ok(Response::new(CommandResponse {
            success: true,
            message: format!("shuffle mode set to {enabled}"),
        }))
    }

    async fn stream_player_events(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamPlayerEventsStream>, Status> {
        let snapshot = tokio_stream::once(Ok(self.player.snapshot_event()));
        let command_updates = tokio_stream::wrappers::BroadcastStream::new(
            self.player.subscribe_events(),
        )
        .map(|event| {
            event.map_err(|error| match error {
                tokio_stream::wrappers::errors::BroadcastStreamRecvError::Lagged(count) => {
                    Status::resource_exhausted(format!(
                        "player event subscriber lagged; {count} events were dropped"
                    ))
                }
            })
        });
        let player = Arc::clone(&self.player);
        let position_updates = tokio_stream::wrappers::IntervalStream::new(tokio::time::interval(
            Duration::from_secs(1),
        ))
        .filter_map(move |_| {
            let player = Arc::clone(&player);
            async move { (player.state() == "playing").then(|| Ok(player.position_event())) }
        });
        let updates = tokio_stream::StreamExt::merge(command_updates, position_updates);
        Ok(Response::new(Box::pin(snapshot.chain(updates))))
    }
}

impl MediaServiceImpl {
    fn command(
        &self,
        command: &str,
        parameters: String,
    ) -> Result<Response<CommandResponse>, Status> {
        if command == "stop" {
            self.save_resume_state()
                .map_err(|error| Status::internal(error.to_string()))?;
        }
        let message = self
            .player
            .execute(command, &parameters)
            .map_err(|error| Status::failed_precondition(error.to_string()))?;
        Ok(Response::new(CommandResponse {
            success: true,
            message,
        }))
    }
}

/// The check behind `PlayQueueEntryRequest.playlist_id` (#251): an index
/// from a list of playlist `expected` must not land in another queue.
/// `expected` 0 skips it; `current` is None for a loose track.
fn check_queue_playlist(expected: u64, current: Option<i64>) -> Result<(), Status> {
    if expected == 0 || current == Some(expected as i64) {
        return Ok(());
    }
    warn!(
        expected,
        current = current.unwrap_or_default(),
        "queue entry from a list that no longer plays"
    );
    Err(Status::failed_precondition(format!(
        "the queue changed: playlist {expected} no longer plays, reload the list"
    )))
}

#[tonic::async_trait]
impl AudioService for AudioServiceImpl {
    type StreamAudioEventsStream =
        Pin<Box<dyn futures_util::Stream<Item = Result<AudioEvent, Status>> + Send>>;

    async fn get_service_version(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ServiceVersion>, Status> {
        Ok(Response::new(service_version()))
    }

    async fn stream_audio_events(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamAudioEventsStream>, Status> {
        // A client that connects while there is no output device learns it
        // right away, not only on its first failed play (#55).
        let snapshot = tokio_stream::once(Ok(if (self.output_available)() {
            AudioEvent {
                event: AudioEventType::AudioReady as i32,
                message: "audio ready".to_string(),
            }
        } else {
            AudioEvent {
                event: AudioEventType::AudioOutputUnavailable as i32,
                message: "no audio output available".to_string(),
            }
        }));
        let updates = tokio_stream::wrappers::BroadcastStream::new(self.events.subscribe())
            .filter_map(|event| async move { event.ok().map(Ok) });
        Ok(Response::new(Box::pin(snapshot.chain(updates))))
    }

    async fn list_audio_outputs(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<AudioOutputs>, Status> {
        Ok(Response::new(self.audio_outputs()))
    }

    async fn get_volume(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<VolumeResponse>, Status> {
        Ok(Response::new(VolumeResponse {
            percent: u32::from(self.volume.current()),
        }))
    }

    async fn set_volume(
        &self,
        request: Request<SetVolumeRequest>,
    ) -> Result<Response<VolumeResponse>, Status> {
        let percent = u8::try_from(request.into_inner().percent)
            .map_err(|_| Status::invalid_argument("audio volume must be between 0 and 100"))?;
        let percent = self
            .volume
            .set(percent)
            .map_err(|error| Status::internal(error.to_string()))?;
        Ok(Response::new(VolumeResponse {
            percent: u32::from(percent),
        }))
    }
}

fn configuration_to_proto(configuration: &config::Config) -> Configuration {
    Configuration {
        socket_path: configuration.server.socket_path.display().to_string(),
        database_path: configuration.media.database_path.display().to_string(),
        media_folders: configuration
            .media
            .folders
            .iter()
            .map(|path| path.display().to_string())
            .collect(),
        supported_formats: configuration.media.supported_formats.clone(),
        rescan_on_start: configuration.media.rescan_on_start,
        resume_mode: configuration.media.resume_mode.clone(),
        log_directory: configuration.logging.directory.display().to_string(),
        log_level: configuration.logging.level.clone(),
        cover_cache_dir: configuration.media.cover_cache_dir.display().to_string(),
        tcp_address: configuration.server.tcp_address.clone().unwrap_or_default(),
        socket_mode: configuration.server.socket_mode.clone().unwrap_or_default(),
        metrics_interval_seconds: configuration.system.metrics_interval_seconds,
        disk_metrics_interval_seconds: configuration.system.disk_metrics_interval_seconds,
        disk_paths: configuration
            .system
            .disk_paths
            .iter()
            .map(|path| path.display().to_string())
            .collect(),
    }
}

/// Usage text for `--help`. It names the environment overrides as well: they
/// decide where the service reads its configuration and where it listens, and
/// nothing else tells an operator that they exist.
const USAGE: &str = "\
carnine-backend - the Carnine gRPC backend service

Usage:
  carnine-backend            Run the service (how systemd starts it)
  carnine-backend --version  Print the release version and build id
  carnine-backend --help     Print this text
  carnine-backend update-install <version>
                             Install a downloaded release from the cache
                             (root; run by carnine-update@<version>.service)
  carnine-backend update-verify <version>
                             Check the release the image build put into the
                             cache (signature, version, packages)

Configuration: /etc/carnine/config.toml, then every *.toml in
/etc/carnine/config.d in name order laid over it (a later file wins).
Drop-ins survive a deployment; put device-specific sections there.

Environment overrides (each one wins over the configuration file):
  CARNINE_CONFIG          Path to the configuration file (drop-ins then come
                          from the .d directory beside it)
  CARNINE_LOG_DIRECTORY   Directory for backend.log
  CARNINE_DATABASE_PATH   Path to the SQLite media database
  CARNINE_SOCKET_PATH     Unix domain socket to listen on
  CARNINE_SOCKET_MODE     Octal permissions for that socket, e.g. 0660
  CARNINE_TCP_ADDRESS     Optional TCP fallback address, e.g. 127.0.0.1:50051
";

/// What the command line asked for. No arguments means "run the service",
/// which is how systemd starts it.
#[derive(Debug, PartialEq, Eq)]
enum Invocation {
    Run,
    ShowVersion,
    ShowHelp,
    /// The root helper of carnine-update@<version>.service (#148).
    UpdateInstall(String),
    /// The image build's check of the release it put into the cache (#148).
    UpdateVerify(String),
    Unknown(String),
}

fn parse_invocation(arguments: impl IntoIterator<Item = String>) -> Invocation {
    let mut arguments = arguments.into_iter();
    match arguments.next() {
        None => Invocation::Run,
        Some(argument) => match argument.as_str() {
            "--version" | "-V" => Invocation::ShowVersion,
            "--help" | "-h" => Invocation::ShowHelp,
            "update-install" => match (arguments.next(), arguments.next()) {
                (Some(version), None) => Invocation::UpdateInstall(version),
                _ => Invocation::Unknown("update-install needs exactly one version".to_owned()),
            },
            "update-verify" => match (arguments.next(), arguments.next()) {
                (Some(version), None) => Invocation::UpdateVerify(version),
                _ => Invocation::Unknown("update-verify needs exactly one version".to_owned()),
            },
            other => Invocation::Unknown(other.to_owned()),
        },
    }
}

/// `carnine-backend update-install <version>`, run as root by
/// carnine-update@.service. Logs to stderr, which the unit's journal keeps.
fn run_update_helper(version: &str) -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();
    // The cache may be configured; the keys never are (config.d is
    // writable by carnine), and everything is checked again anyway.
    let cache_dir = config::Config::load()
        .map(|(configuration, _)| configuration.update.cache_dir)
        .unwrap_or_else(|error| {
            warn!(error = %format!("{error:#}"), "update helper: configuration not readable, default cache");
            config::UpdateConfig::default().cache_dir
        });
    update::install::run_helper(
        version,
        &update::install::HelperPaths {
            cache_dir,
            keys_dir: PathBuf::from(update::install::KEYS_DIR),
            state_dir: PathBuf::from(update::install::STATE_DIR),
        },
        &update::install::SystemRunner,
    )
}

/// `carnine-backend update-verify <version>`, run by the image build in the
/// image's root file system: checks the release it put into the default
/// cache against the keys the backend package installed.
fn run_update_verify(version: &str) -> Result<()> {
    let cache_dir = config::UpdateConfig::default().cache_dir;
    let verified =
        update::install::verify_seeded(version, Path::new(update::install::KEYS_DIR), &cache_dir)
            .with_context(|| format!("release {version} in {}", cache_dir.display()))?;
    println!(
        "release {} in {} verified (signed by {}): {}",
        verified.version,
        cache_dir.display(),
        verified.signed_by,
        verified.packages().collect::<Vec<_>>().join(", ")
    );
    Ok(())
}

fn main() -> Result<()> {
    // The audio output (#48) has to be in place before any thread runs:
    // alsa-lib reads it from the environment, and setting the environment
    // while other threads may read it is a data race. So it comes before
    // the async runtime and its worker threads.
    if matches!(parse_invocation(std::env::args().skip(1)), Invocation::Run) {
        if let Ok((configuration, _)) = config::Config::load() {
            let (output, _) = audio_output::OutputChoice::from_config(&configuration.audio)
                .resolve(&audio_output::read_cards(Path::new(
                    audio_output::PROC_CARDS,
                )));
            if let Some(card) = output.alsa_pcm_card() {
                std::env::set_var(audio_output::ALSA_PCM_CARD, card);
            }
        }
    }
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("failed to start the async runtime")?
        .block_on(run())
}

async fn run() -> Result<()> {
    // Before anything else: asking the binary what it is must never start a
    // service, open a socket or touch the audio device.
    match parse_invocation(std::env::args().skip(1)) {
        Invocation::Run => {}
        Invocation::ShowVersion => {
            println!(
                "carnine-backend {} (build {})",
                env!("CARNINE_VERSION"),
                env!("CARNINE_BUILD_ID")
            );
            return Ok(());
        }
        Invocation::ShowHelp => {
            print!("{USAGE}");
            return Ok(());
        }
        Invocation::UpdateInstall(version) => return run_update_helper(&version),
        Invocation::UpdateVerify(version) => return run_update_verify(&version),
        Invocation::Unknown(argument) => {
            eprintln!("carnine-backend: unknown argument: {argument}");
            eprint!("{USAGE}");
            std::process::exit(2);
        }
    }

    let (configuration, configuration_path) = config::Config::load()?;
    std::fs::create_dir_all(&configuration.logging.directory).with_context(|| {
        format!(
            "cannot create log directory {}; for development set CARNINE_LOG_DIRECTORY to a writable path such as /tmp/carnine-log",
            configuration.logging.directory.display()
        )
    })?;
    // Size-capped, not `rolling::never`: an error burst once wrote 12-15 GB (#59).
    let file_appender = size_capped_log::SizeCappedFile::open(
        configuration.logging.directory.join("backend.log"),
        size_capped_log::MAX_LOG_BYTES,
    )
    .with_context(|| {
        format!(
            "cannot open the backend log in {}",
            configuration.logging.directory.display()
        )
    })?;
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let console_layer = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stdout)
        .with_ansi(true)
        .with_target(false)
        .compact();

    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_target(false)
        .compact();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            &configuration.logging.level,
        ))
        .with(console_layer)
        .with(file_layer)
        .init();

    info!(
        release_version = env!("CARNINE_VERSION"),
        build_id = env!("CARNINE_BUILD_ID"),
        "carnine backend bootstrap started; config={}",
        configuration_path.display()
    );
    // Listed again rather than returned by load(): the files are few, and a
    // drop-in that silently did not apply is exactly what this line is for.
    // A bad file no longer stops the start (#410); it is left out and named.
    if configuration.safe_mode {
        error!(
            config = %configuration_path.display(),
            error = configuration
                .left_out
                .first()
                .map(|left| left.error.as_str())
                .unwrap_or_default(),
            "configuration file unusable, running on the built-in defaults with the drop-ins over them"
        );
    }
    for drop_in in config::Config::drop_in_files(&configuration_path)? {
        let left_out = configuration
            .left_out
            .iter()
            .find(|left| left.file == drop_in);
        match left_out {
            Some(left)
                if drop_in
                    .file_name()
                    .is_some_and(|name| name == config::UI_DROP_IN) =>
            {
                warn!(
                    drop_in = %drop_in.display(),
                    error = %left.error,
                    "installation settings of the expert page are invalid and left out, the configuration without them is active"
                );
            }
            Some(left) => warn!(
                drop_in = %drop_in.display(),
                error = %left.error,
                "configuration drop-in left out: unreadable or invalid, the rest of the configuration is active"
            ),
            None => info!("configuration drop-in applied: {}", drop_in.display()),
        }
    }

    if let Some(parent) = configuration.media.database_path.parent() {
        std::fs::create_dir_all(parent).with_context(|| {
            format!(
                "cannot create database directory {}; for development use a writable database path",
                parent.display()
            )
        })?;
    }
    std::fs::create_dir_all(&configuration.media.cover_cache_dir).with_context(|| {
        format!(
            "cannot create cover art cache directory {}; for development use a writable path",
            configuration.media.cover_cache_dir.display()
        )
    })?;
    let _database =
        database::Database::open(&configuration.media.database_path).with_context(|| {
            format!(
                "cannot open database {}; check its permissions or use a writable development path",
                configuration.media.database_path.display()
            )
        })?;
    let tcp_fallback = configuration
        .server
        .tcp_address
        .as_ref()
        .map(|address| address.parse())
        .transpose()?;
    let power_supply_hub = power_supply::PowerSupplyHub::new(configuration.power_supply.enabled)
        .with_amplifier_relay(
            configuration.power_supply.enabled && configuration.power_supply.amplifier_relay,
        );
    if configuration.power_supply.enabled {
        if configuration.power_supply.amplifier_relay {
            let hub = power_supply_hub.clone();
            tokio::task::spawn_blocking(move || {
                if power_supply::frontend_already_up() {
                    info!(
                        "frontend already up (backend restarted alone), counting the UI as ready"
                    );
                    hub.ui_ready();
                }
            });
        } else {
            info!("power supply: switching the amplifier on Rel3 is off");
        }
        power_supply::spawn(
            power_supply_hub.clone(),
            configuration.power_supply.device.clone(),
            configuration.power_supply.baud,
        );
        if configuration.power_supply.shutdown_on_poweroff {
            // A running install (#148) gets its few seconds first: a
            // power-off would stop apt in the middle of dpkg.
            tokio::spawn(power_supply::shut_down_on_poweroff(
                power_supply_hub.clone(),
                update::install::power_off_after_install,
            ));
        } else {
            info!("power supply: shutting down on POWEROFF is off");
        }
    } else {
        info!("power supply disabled");
    }
    let carnine_service = CarnineServiceImpl;
    let system_metrics = Arc::new(system_metrics::SystemMetricsHandle::new());
    system_metrics::spawn(
        Arc::clone(&system_metrics),
        system_metrics::SamplerSettings {
            cpu_interval: Duration::from_secs(configuration.system.metrics_interval_seconds),
            warm_interval: Duration::from_secs(configuration.system.warm_metrics_interval_seconds),
            disk_interval: Duration::from_secs(configuration.system.disk_metrics_interval_seconds),
            disk_paths: configuration.disk_metric_paths(),
            thermal: system_metrics::ThermalThresholds {
                warn_celsius: configuration.system.cpu_temperature_warn_celsius,
                clear_celsius: configuration.system.cpu_temperature_clear_celsius,
            },
            thermal_root: PathBuf::from(system_metrics::THERMAL_ROOT),
        },
    );
    // Switches and sliders of the "Technik" page; a chip that does not answer
    // at start-up or later is tried again every five seconds.
    let mut control_entries = configuration.controls.clone();
    control_entries.extend(configuration.display.backlight_control());
    let control_hub = Arc::new(controls::ControlHub::new(
        &control_entries,
        controls::linux_bus_opener(),
        controls::linux_reset_opener(),
        Some(configuration.media.database_path.clone()),
    ));
    {
        let control_hub = Arc::clone(&control_hub);
        tokio::spawn(async move {
            let mut ticks = tokio::time::interval(Duration::from_secs(5));
            loop {
                ticks.tick().await;
                let control_hub = Arc::clone(&control_hub);
                let _ = tokio::task::spawn_blocking(move || control_hub.retry_unavailable()).await;
            }
        });
    }
    // Controls with chip "mqtt" talk to the broker of [mqtt] (#134); the
    // connection retries on its own and greys them out while it is gone.
    let mqtt = mqtt::start(
        &configuration.mqtt,
        Arc::clone(&control_hub),
        mqtt::Retry::default(),
    );
    // Controls with boost_on_overheat (the case fan) follow the CPU overheat
    // warning (#70): full while it is on, their own value again after.
    {
        let control_hub = Arc::clone(&control_hub);
        let mut thermal = system_metrics.subscribe_thermal();
        tokio::spawn(async move {
            loop {
                let overheated = thermal.borrow_and_update().overheated;
                let hub = Arc::clone(&control_hub);
                let _ = tokio::task::spawn_blocking(move || hub.set_overheated(overheated)).await;
                if thermal.changed().await.is_err() {
                    break;
                }
            }
        });
    }
    let exit_password = Arc::new(exit_password::Store::new(
        configuration.exit_password.hash.as_deref(),
        Some(configuration_path.with_extension("d")),
    ));
    let reverse_gear_hub = reverse_gear::ReverseGearHub::new(configuration.reverse_gear.source);
    reverse_gear::spawn(reverse_gear_hub.clone(), &configuration.reverse_gear);
    let system_service = SystemServiceImpl::new(
        Arc::clone(&system_metrics),
        configuration.media.database_path.clone(),
        power_supply_hub.clone(),
    )
    .with_controls(Arc::clone(&control_hub))
    .with_reverse_gear(reverse_gear_hub.clone())
    .with_exit_password(Arc::clone(&exit_password));
    let configured_output = audio_output::OutputChoice::from_config(&configuration.audio);
    let (audio_output, missing_card) = configured_output.resolve(&audio_output::read_cards(
        Path::new(audio_output::PROC_CARDS),
    ));
    match (&missing_card, audio_output.alsa_pcm_card()) {
        (Some(card), _) => warn!(
            card = %card,
            "configured audio output not found, playing and setting the volume on card 0"
        ),
        (None, Some(card)) => info!(
            card,
            alsa_pcm_card = ?std::env::var(audio_output::ALSA_PCM_CARD).ok(),
            "audio output: configured card"
        ),
        (None, None) => {}
    }
    let resume_mode = configuration.media.effective_resume_mode().to_owned();
    if resume_mode != configuration.media.resume_mode {
        warn!(
            configured = %configuration.media.resume_mode,
            used = %resume_mode,
            known = config::RESUME_MODES.join(", "),
            "media.resume_mode unknown, the start goes on with the default"
        );
    }
    let media_service = MediaServiceImpl::new_runtime(
        configuration.media.database_path.clone(),
        configuration.media.folders.clone(),
        configuration.media.supported_formats.clone(),
        resume_mode,
        configuration.media.cover_cache_dir.clone(),
        &configuration.audio,
    )?;
    let audio_volume = Arc::new(audio_volume::AudioVolume::for_output(
        configuration.audio.volume_state_path.clone(),
        &audio_output,
    ));
    audio_volume.start();
    media_service.restore_resume_state_at_start();
    media_service.spawn_resume_saver();
    if configuration.media.rescan_on_start {
        media_service.spawn_start_scan();
    }
    storage_events::spawn(Arc::new(media_service.clone()));
    let media_player = Arc::clone(&media_service.player);
    MediaPlayer::spawn_completion_watcher(Arc::clone(&media_player));
    let config_service = ConfigServiceImpl::new(configuration.clone()).with_install_settings(
        configuration_path.clone(),
        Arc::clone(&exit_password),
        PathBuf::from(audio_output::PROC_CARDS),
    );
    let navigation_service = navigation::start(
        &configuration.navigation,
        &configuration.media.database_path,
    )
    .with_voice(Arc::new(start_voice(
        &configuration.voice,
        &configuration.media.database_path,
        Arc::clone(&media_player),
    )));
    // Updates (#148): after navigation, for the position the install checks.
    // A failure here (no HTTPS client) leaves updates off, the car runs on.
    let system_service = match update::Updates::start(
        configuration.update.clone(),
        power_supply_hub.clone(),
        Some(navigation_service.subscribe_positions()),
    ) {
        Ok(updates) => {
            info!(
                enabled = configuration.update.enabled,
                source = %configuration.update.source,
                "updates configured"
            );
            system_service.with_updates(updates)
        }
        Err(error) => {
            error!(error = %format!("{error:#}"), "updates not available");
            system_service
        }
    };

    // The service keeps the manager's handle for as long as the server
    // runs; the manager stops with its last handle (#225).
    let bluetooth_service = bluetooth::start(
        &configuration.bluetooth,
        &configuration.media.database_path,
        Arc::clone(&media_player),
    )
    .await;

    let socket_mode = configuration.server.socket_permissions()?;
    if socket_mode != config::DEFAULT_SOCKET_MODE {
        // Loud on purpose: this is a deliberate weakening of the only thing
        // guarding the socket, and a reader of the log should see it.
        warn!(
            socket_mode = format!("{socket_mode:04o}"),
            "socket permissions widened beyond the production default 0600"
        );
    }
    info!(
        socket_path = %configuration.server.socket_path.display(),
        socket_mode = format!("{socket_mode:04o}"),
        tcp_fallback = ?tcp_fallback,
        "Starting gRPC server"
    );
    let incoming =
        server_transport::bind(&configuration.server.socket_path, tcp_fallback, socket_mode)
            .await?;
    // The socket listens from here on, so the frontend, ordered after this
    // unit, may start now (Type=notify).
    match systemd_notify::notify(systemd_notify::READY) {
        Ok(true) => info!("told systemd the backend is ready"),
        Ok(false) => {}
        Err(error) => warn!(%error, "could not tell systemd the backend is ready"),
    }
    let (shutdown_sender, shutdown_receiver) = oneshot::channel();
    let stream_stop = stream_stop::StreamStop::new();
    let server = Server::builder()
        .layer(stream_stop.layer())
        .add_service(CarnineServiceServer::new(carnine_service))
        .add_service(MediaServiceServer::new(media_service.clone()))
        .add_service(AudioServiceServer::new(
            AudioServiceImpl::with_events(
                media_service.player.audio_event_sender(),
                Arc::clone(&audio_volume),
                {
                    let player = Arc::clone(&media_service.player);
                    Arc::new(move || player.audio_output_available())
                },
            )
            .with_output(
                configured_output.clone(),
                PathBuf::from(audio_output::PROC_CARDS),
            ),
        ))
        .add_service(ConfigServiceServer::new(config_service))
        .add_service(carnine::system_service_server::SystemServiceServer::new(
            system_service,
        ))
        .add_service(
            carnine::navigation_service_server::NavigationServiceServer::new(navigation_service),
        )
        .add_service(
            carnine::bluetooth_service_server::BluetoothServiceServer::new(bluetooth_service),
        )
        .add_service(carnine::control_service_server::ControlServiceServer::new(
            controls::ControlServiceImpl::new(Arc::clone(&control_hub)),
        ))
        .add_service(carnine::camera_service_server::CameraServiceServer::new(
            camera::CameraServiceImpl::new(
                configuration.media.database_path.clone(),
                configuration.camera.clone(),
                PathBuf::from(camera::VIDEO4LINUX_ROOT),
            ),
        ))
        .serve_with_incoming_shutdown(incoming, async move {
            let _ = shutdown_receiver.await;
        });
    tokio::pin!(server);
    tokio::select! {
        result = &mut server => result?,
        _ = shutdown_signal() => {
            if let Err(error) = systemd_notify::notify(systemd_notify::STOPPING) {
                warn!(%error, "could not tell systemd the backend is stopping");
            }
            // The amplifier goes off first, so closing the audio output
            // below does not click in the speakers.
            let hub = power_supply_hub.clone();
            if let Err(error) =
                tokio::task::spawn_blocking(move || hub.switch_amplifier_off()).await
            {
                warn!(%error, "switching the amplifier off failed");
            }
            media_service.cancel_scans();
            if let Err(error) = media_service.save_resume_state() {
                warn!(%error, "failed to save resume state during shutdown");
            }
            if let Err(error) = media_player.shutdown() {
                warn!(%error, "failed to stop playback during shutdown");
            }
            if let Err(error) = media_player.shutdown_output() {
                warn!(%error, "failed to pause audio output during shutdown");
            }
            audio_volume.shutdown();
            control_hub.shut_down();
            // Announced controls show "offline" at the broker, not stale.
            if let Some(mqtt) = &mqtt {
                mqtt.go_offline();
            }
            // Open streams end with UNAVAILABLE, so the server need not wait
            // for the frontend to hang up (it never does by itself).
            stream_stop.stop();
            let _ = shutdown_sender.send(());
            match tokio::time::timeout(Duration::from_secs(5), &mut server).await {
                Ok(result) => result?,
                Err(_) => warn!("gRPC shutdown grace period expired"),
            }
            // As late as possible: from `$` on the supply keeps the power
            // for 15 s, without it the watchdog cuts it about 8 s after the
            // last sign of life.
            if power_supply_hub.current().configured {
                let hub = power_supply_hub.clone();
                let told = tokio::task::spawn_blocking(move || match power_supply::system_stop() {
                    Ok(Some(power_supply::SystemStop::PowerOff)) => hub.announce_power_off(),
                    Ok(Some(power_supply::SystemStop::Reboot)) => {
                        info!("system reboots: the power supply is not told")
                    }
                    Ok(None) => {}
                    // Unknown whether the Pi goes off, reboots or only the
                    // backend restarts: `$` on a restart would cut the power,
                    // so nothing goes out, but it shows (#36).
                    Err(error) => warn!(
                        %error,
                        "could not ask systemd whether the Pi powers off: the power supply is not told ($)"
                    ),
                })
                .await;
                if let Err(error) = told {
                    warn!(%error, "telling the power supply about the power-off failed");
                }
            }
        }
    }

    let resume_result = media_service.save_resume_state();
    let player_result = media_player.shutdown();
    resume_result?;
    player_result?;
    warn!("gRPC server stopped");
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};

        let mut terminate = signal(SignalKind::terminate()).expect("install SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => warn!("shutdown requested by Ctrl+C"),
            _ = terminate.recv() => warn!("shutdown requested by SIGTERM"),
        }
    }

    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c()
            .await
            .expect("install Ctrl+C handler");
        warn!("shutdown requested by Ctrl+C");
    }
}

/// Starts the voice for spoken turn announcements. Without the voice package
/// it logs once and the announcement calls do nothing.
fn start_voice(
    config: &config::VoiceConfig,
    database: &Path,
    player: Arc<MediaPlayer>,
) -> voice::VoiceControl {
    let library_dir = config.library_dir.clone();
    let voice_dir = config.voices_dir.join(&config.voice);
    let threads = i32::try_from(config.threads).unwrap_or(1);
    let sink_player = Arc::clone(&player);
    let voice = voice::Voice::start(
        Box::new(move || {
            voice::sherpa::SherpaSynthesizer::load(&library_dir, &voice_dir, threads)
                .map(|synthesizer| Box::new(synthesizer) as Box<dyn voice::Synthesizer>)
        }),
        config.cache_dir.clone(),
        config.cpu,
        false,
        config.fixed_texts.clone(),
        Box::new(move |path, priority| {
            if let Err(error) = sink_player.play_announcement(&path.to_string_lossy(), priority) {
                warn!(error = %format!("{error:#}"), "announcement not played");
            }
        }),
    );
    let saved = database::Database::open(database)
        .and_then(|database| database.load_voice_settings())
        .unwrap_or_else(|error| {
            warn!(error = %format!("{error:#}"), "voice settings not readable, using [voice]");
            database::SavedVoiceSettings::default()
        });
    voice::VoiceControl::new(
        voice,
        config,
        saved,
        Box::new(move |levels| player.set_announcement_levels(levels)),
        Some(database.to_path_buf()),
    )
}

#[cfg(test)]
mod tests {
    use crate::audio_engine::{AudioEngine, Playback};
    use crate::carnine::{
        audio_service_server::AudioService, config_service_server::ConfigService,
        get_cover_art_request::Target as CoverArtTarget, media_service_server::MediaService,
        system_service_server::SystemService, AddPlaylistEntryRequest, AudioEventType,
        CreatePlaylistRequest, DeletePlaylistRequest, Empty, ExitPasswordRequest,
        GetCoverArtRequest, GetPlaylistRequest, ImportMusicVolumeRequest, LaneGuidanceStyle,
        LibraryEventType, PlayPlaylistRequest, PlayerEventType, RemovePlaylistEntryRequest,
        RenamePlaylistRequest, RepeatMode, RescanMediaRequest, SearchMediaRequest, SeekRequest,
        SetExitPasswordRequest, SetRepeatModeRequest, SetShuffleModeRequest, SystemMetrics,
        ThermalStatus, UiState,
    };
    use crate::config;
    use crate::database;
    use crate::media_player::MediaPlayer;
    use crate::{parse_invocation, Invocation, USAGE};
    use anyhow::Result;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio_stream::StreamExt;
    use tonic::Request;

    #[test]
    fn no_arguments_run_the_service() {
        assert_eq!(parse_invocation(Vec::<String>::new()), Invocation::Run);
    }

    #[test]
    fn version_and_help_are_recognised_in_both_spellings() {
        for argument in ["--version", "-V"] {
            assert_eq!(
                parse_invocation([argument.to_owned()]),
                Invocation::ShowVersion
            );
        }
        for argument in ["--help", "-h"] {
            assert_eq!(
                parse_invocation([argument.to_owned()]),
                Invocation::ShowHelp
            );
        }
    }

    #[test]
    fn an_unrecognised_argument_is_reported_rather_than_ignored() {
        assert_eq!(
            parse_invocation(["--nonsense".to_owned()]),
            Invocation::Unknown("--nonsense".to_owned())
        );
    }

    #[test]
    fn the_update_helper_takes_exactly_one_version() {
        let args = |list: &[&str]| list.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            parse_invocation(args(&["update-install", "0.25.0"])),
            Invocation::UpdateInstall("0.25.0".to_owned())
        );
        for wrong in [&["update-install"][..], &["update-install", "0.25.0", "x"]] {
            assert!(matches!(
                parse_invocation(args(wrong)),
                Invocation::Unknown(_)
            ));
        }
        assert_eq!(
            parse_invocation(args(&["update-verify", "0.25.0"])),
            Invocation::UpdateVerify("0.25.0".to_owned())
        );
        for wrong in [&["update-verify"][..], &["update-verify", "0.25.0", "x"]] {
            assert!(matches!(
                parse_invocation(args(wrong)),
                Invocation::Unknown(_)
            ));
        }
    }

    #[test]
    fn the_usage_text_names_every_environment_override() {
        for variable in [
            "CARNINE_CONFIG",
            "CARNINE_LOG_DIRECTORY",
            "CARNINE_DATABASE_PATH",
            "CARNINE_SOCKET_PATH",
            "CARNINE_SOCKET_MODE",
            "CARNINE_TCP_ADDRESS",
        ] {
            assert!(USAGE.contains(variable), "usage text is missing {variable}");
        }
    }
    use super::{configuration_to_proto, ConfigServiceImpl};
    use super::{system_metrics, AudioServiceImpl, MediaServiceImpl, SystemServiceImpl};

    struct FakePlayback;

    impl Playback for FakePlayback {
        fn pause(&self) -> Result<()> {
            Ok(())
        }

        fn resume(&self) -> Result<()> {
            Ok(())
        }

        fn stop(self: Box<Self>) -> Result<()> {
            Ok(())
        }
    }

    struct FakeAudioEngine;

    impl AudioEngine for FakeAudioEngine {
        fn start(&self, _input_path: &str) -> Result<Box<dyn Playback>> {
            Ok(Box::new(FakePlayback))
        }
    }

    /// #410: what was left out at start reaches the expert page, so the
    /// interface can say it (#411).
    #[test]
    fn install_settings_name_the_files_left_out_at_start() {
        let mut configuration = test_configuration();
        configuration.left_out = vec![config::LeftOut {
            file: std::path::PathBuf::from("/etc/carnine/config.d/20-gear.toml"),
            error: "reverse_gear.gpio_line is missing".into(),
        }];
        configuration.safe_mode = true;
        let shown = crate::install_settings_to_proto(
            &[],
            crate::install_settings::Texts::for_language("de"),
            &configuration,
            std::path::Path::new("/etc/carnine/config.d/99-ui.toml"),
        );
        assert!(shown.safe_mode);
        assert_eq!(
            shown.config_problems,
            [crate::carnine::ConfigProblem {
                file: "/etc/carnine/config.d/20-gear.toml".into(),
                error: "reverse_gear.gpio_line is missing".into(),
            }]
        );
        assert_eq!(shown.ui_drop_in_error, "", "not the page's file");
    }

    fn test_configuration() -> config::Config {
        config::Config {
            server: config::ServerConfig {
                socket_path: PathBuf::from("/tmp/carnine-test.sock"),
                tcp_address: Some("[::1]:50051".to_string()),
                socket_mode: None,
            },
            media: config::MediaConfig {
                database_path: PathBuf::from("/tmp/media.sqlite3"),
                folders: vec![PathBuf::from("/tmp/media")],
                supported_formats: vec!["mp3".to_string(), "flac".to_string()],
                rescan_on_start: true,
                resume_mode: "restore_paused".to_string(),
                cover_cache_dir: PathBuf::from("/tmp/carnine-covers"),
            },
            audio: config::AudioConfig {
                volume_state_path: PathBuf::from("/tmp/carnine-audio-volume"),
                channels: None,
                rear_percent: None,
                output_card: None,
                mixer_control: None,
            },
            logging: config::LoggingConfig {
                directory: PathBuf::from("/tmp/carnine-logs"),
                level: "info".to_string(),
            },
            system: config::SystemConfig::default(),
            navigation: config::NavigationConfig::default(),
            power_supply: config::PowerSupplyConfig::default(),
            camera: config::CameraConfig::default(),
            exit_password: config::ExitPasswordConfig::default(),
            controls: Vec::new(),
            display: Default::default(),
            voice: Default::default(),
            reverse_gear: Default::default(),
            update: Default::default(),
            bluetooth: Default::default(),
            mqtt: Default::default(),
            ui_drop_in_error: None,
            left_out: Vec::new(),
            safe_mode: false,
        }
    }

    #[tokio::test]
    async fn system_service_acknowledges_ui_readiness() {
        let service = SystemServiceImpl::default();
        assert!(!service.power_supply.ui_reported());
        let response = SystemService::report_ui_ready(&service, Request::new(Empty {}))
            .await
            .expect("UI readiness should be acknowledged");

        assert!(response.into_inner().success);
        // The amplifier on Rel3 waits for this.
        assert!(service.power_supply.ui_reported());
    }

    #[test]
    fn every_reverse_gear_source_has_its_own_proto_kind() {
        use crate::carnine::ReverseGearSourceKind;
        use crate::config::ReverseGearSource;
        // CAN runs since #137 and must not show as "unspecified".
        for (source, kind) in [
            (
                ReverseGearSource::None,
                ReverseGearSourceKind::ReverseGearSourceNone,
            ),
            (
                ReverseGearSource::Gpio,
                ReverseGearSourceKind::ReverseGearSourceGpio,
            ),
            (
                ReverseGearSource::Demo,
                ReverseGearSourceKind::ReverseGearSourceDemo,
            ),
            (
                ReverseGearSource::Can,
                ReverseGearSourceKind::ReverseGearSourceCan,
            ),
        ] {
            let status = super::reverse_gear::ReverseGearStatus {
                source,
                gear: super::reverse_gear::Gear::Unknown,
                changed_at_unix_ms: 0,
            };
            let proto = super::reverse_gear_to_proto(&status);
            assert_eq!(proto.source(), kind, "{source:?}");
            assert_eq!(proto.configured, source != ReverseGearSource::None);
        }
    }

    #[tokio::test]
    async fn system_service_reports_the_reverse_gear_and_sets_only_the_demo_source() {
        use crate::carnine::{
            system_service_server::SystemService, ReverseGear, ReverseGearSourceKind,
            SetReverseGearRequest,
        };
        use crate::config::ReverseGearSource;
        use crate::reverse_gear::ReverseGearHub;
        use tokio_stream::StreamExt;

        let plain = SystemServiceImpl::default();
        let status = SystemService::get_reverse_gear(&plain, Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        assert!(!status.configured);
        assert_eq!(
            status.source(),
            ReverseGearSourceKind::ReverseGearSourceNone
        );
        assert_eq!(status.gear(), ReverseGear::Unknown);
        let refused = SystemService::set_reverse_gear(
            &plain,
            Request::new(SetReverseGearRequest {
                gear: ReverseGear::In as i32,
            }),
        )
        .await
        .unwrap_err();
        assert_eq!(refused.code(), tonic::Code::FailedPrecondition);

        let gpio = SystemServiceImpl::default()
            .with_reverse_gear(ReverseGearHub::new(ReverseGearSource::Gpio));
        let refused = SystemService::set_reverse_gear(
            &gpio,
            Request::new(SetReverseGearRequest {
                gear: ReverseGear::In as i32,
            }),
        )
        .await
        .unwrap_err();
        assert_eq!(refused.code(), tonic::Code::FailedPrecondition);

        let demo = SystemServiceImpl::default()
            .with_reverse_gear(ReverseGearHub::new(ReverseGearSource::Demo));
        let mut stream = SystemService::stream_reverse_gear(&demo, Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        let first = stream.next().await.unwrap().unwrap();
        assert!(first.configured);
        assert_eq!(first.source(), ReverseGearSourceKind::ReverseGearSourceDemo);
        assert_eq!(first.gear(), ReverseGear::Unknown);
        assert_eq!(first.changed_at_unix_ms, 0);

        for gear in [ReverseGear::Unspecified as i32, 99] {
            let invalid = SystemService::set_reverse_gear(
                &demo,
                Request::new(SetReverseGearRequest { gear }),
            )
            .await
            .unwrap_err();
            assert_eq!(invalid.code(), tonic::Code::InvalidArgument, "{gear}");
        }

        let set = SystemService::set_reverse_gear(
            &demo,
            Request::new(SetReverseGearRequest {
                gear: ReverseGear::In as i32,
            }),
        )
        .await
        .unwrap()
        .into_inner();
        assert_eq!(set.gear(), ReverseGear::In);
        assert!(set.changed_at_unix_ms > 0);
        let pushed = stream.next().await.unwrap().unwrap();
        assert_eq!(pushed, set);

        SystemService::set_reverse_gear(
            &demo,
            Request::new(SetReverseGearRequest {
                gear: ReverseGear::Out as i32,
            }),
        )
        .await
        .unwrap();
        assert_eq!(
            stream.next().await.unwrap().unwrap().gear(),
            ReverseGear::Out
        );
        let got = SystemService::get_reverse_gear(&demo, Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(got.gear(), ReverseGear::Out);
    }

    #[tokio::test]
    async fn system_service_reports_and_sets_the_display_brightness() {
        let metrics = Arc::new(system_metrics::SystemMetricsHandle::new());
        let database_path =
            std::env::temp_dir().join(format!("carnine-brightness-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&database_path);
        let plain = SystemServiceImpl::new(
            Arc::clone(&metrics),
            database_path.clone(),
            crate::power_supply::PowerSupplyHub::new(false),
        );
        let none = SystemService::get_display_brightness(&plain, Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        assert!(!none.configured);
        let refused = SystemService::set_display_brightness(
            &plain,
            Request::new(crate::SetDisplayBrightnessRequest { percent: 50 }),
        )
        .await
        .unwrap_err();
        assert_eq!(refused.code(), tonic::Code::FailedPrecondition);

        // A fake sysfs PWM chip with channel 1 already exported.
        let chip = std::env::temp_dir().join(format!("carnine-backlight-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&chip);
        std::fs::create_dir_all(chip.join("pwm1")).unwrap();
        for name in ["period", "duty_cycle", "enable"] {
            std::fs::write(chip.join("pwm1").join(name), "").unwrap();
        }
        let display = crate::config::DisplayConfig {
            backlight: Some(crate::config::BacklightConfig {
                pwm_chip: Some(chip.clone()),
                channel: 1,
                frequency: Some(2000),
                min_percent: Some(20),
            }),
        };
        let hub = Arc::new(crate::controls::ControlHub::new(
            &[display.backlight_control().unwrap()],
            crate::controls::linux_bus_opener(),
            crate::controls::linux_reset_opener(),
            Some(database_path.clone()),
        ));
        let service = SystemServiceImpl::new(
            Arc::clone(&metrics),
            database_path.clone(),
            crate::power_supply::PowerSupplyHub::new(false),
        )
        .with_controls(Arc::clone(&hub));
        let start = SystemService::get_display_brightness(&service, Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(
            (start.configured, start.available, start.percent),
            (true, true, 100)
        );
        assert_eq!(
            std::fs::read_to_string(chip.join("pwm1/duty_cycle")).unwrap(),
            "500000"
        );

        let set = SystemService::set_display_brightness(
            &service,
            Request::new(crate::SetDisplayBrightnessRequest { percent: 0 }),
        )
        .await
        .unwrap()
        .into_inner();
        assert_eq!(set.percent, 0);
        // 0 is the 20 % floor of a 500 µs period.
        assert_eq!(
            std::fs::read_to_string(chip.join("pwm1/duty_cycle")).unwrap(),
            "100000"
        );
        let too_high = SystemService::set_display_brightness(
            &service,
            Request::new(crate::SetDisplayBrightnessRequest { percent: 101 }),
        )
        .await
        .unwrap_err();
        assert_eq!(too_high.code(), tonic::Code::InvalidArgument);

        // The level survives a restart.
        drop(service);
        drop(hub);
        let restarted = crate::controls::ControlHub::new(
            &[display.backlight_control().unwrap()],
            crate::controls::linux_bus_opener(),
            crate::controls::linux_reset_opener(),
            Some(database_path.clone()),
        );
        assert_eq!(
            restarted
                .state(crate::controls::BACKLIGHT_ID)
                .unwrap()
                .value,
            crate::controls::Value::Level(0)
        );
        std::fs::remove_dir_all(&chip).unwrap();
        let _ = std::fs::remove_file(&database_path);
    }

    #[tokio::test]
    async fn system_service_keeps_the_last_page_across_instances() {
        let database_path =
            std::env::temp_dir().join(format!("carnine-ui-state-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&database_path);
        let metrics = Arc::new(system_metrics::SystemMetricsHandle::new());
        let service = SystemServiceImpl::new(
            Arc::clone(&metrics),
            database_path.clone(),
            crate::power_supply::PowerSupplyHub::new(false),
        );

        let initial = SystemService::get_ui_state(&service, Request::new(Empty {}))
            .await
            .expect("UI state should load before anything was saved")
            .into_inner();
        assert_eq!(initial.last_page(), "");
        assert_eq!(initial.language(), "");

        let save = |state: UiState| SystemService::save_ui_state(&service, Request::new(state));
        save(UiState {
            last_page: Some("maps".to_string()),
            language: None,
            map_follow_zoom: None,
            traffic_enabled: None,
            lane_guidance_style: None,
            lane_guidance_meters: None,
        })
        .await
        .expect("UI state should save");
        // #30: the language on its own, and a page save after it, each keep
        // what the other saved.
        save(UiState {
            last_page: None,
            language: Some("en".to_string()),
            map_follow_zoom: None,
            traffic_enabled: None,
            lane_guidance_style: None,
            lane_guidance_meters: None,
        })
        .await
        .expect("the language should save");
        save(UiState {
            last_page: Some("media".to_string()),
            language: None,
            map_follow_zoom: None,
            traffic_enabled: None,
            lane_guidance_style: None,
            lane_guidance_meters: None,
        })
        .await
        .expect("the page should save");

        let too_long = save(UiState {
            last_page: Some("x".repeat(65)),
            language: None,
            map_follow_zoom: None,
            traffic_enabled: None,
            lane_guidance_style: None,
            lane_guidance_meters: None,
        })
        .await
        .expect_err("an overlong page name is rejected");
        assert_eq!(too_long.code(), tonic::Code::InvalidArgument);
        let bad_language = save(UiState {
            last_page: None,
            language: Some("de; DROP".to_string()),
            map_follow_zoom: None,
            traffic_enabled: None,
            lane_guidance_style: None,
            lane_guidance_meters: None,
        })
        .await
        .expect_err("an invalid language code is rejected");
        assert_eq!(bad_language.code(), tonic::Code::InvalidArgument);

        // A new instance stands for the backend after a restart.
        let restarted = SystemServiceImpl::new(
            metrics,
            database_path.clone(),
            crate::power_supply::PowerSupplyHub::new(false),
        );
        let restored = SystemService::get_ui_state(&restarted, Request::new(Empty {}))
            .await
            .expect("UI state should load")
            .into_inner();
        assert_eq!(restored.last_page(), "media");
        assert_eq!(restored.language(), "en");
        assert_eq!(restored.map_follow_zoom, None, "never saved");
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn the_follow_zoom_is_kept_cleared_with_0_and_refused_above_22() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-follow-zoom-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service = SystemServiceImpl::new(
            Arc::new(system_metrics::SystemMetricsHandle::new()),
            database_path.clone(),
            crate::power_supply::PowerSupplyHub::new(false),
        );
        let save = |page: Option<&str>, zoom: Option<u32>| {
            SystemService::save_ui_state(
                &service,
                Request::new(UiState {
                    last_page: page.map(str::to_string),
                    language: None,
                    map_follow_zoom: zoom,
                    traffic_enabled: None,
                    lane_guidance_style: None,
                    lane_guidance_meters: None,
                }),
            )
        };
        let load = || SystemService::get_ui_state(&service, Request::new(Empty {}));

        save(None, Some(15)).await.expect("a zoom should save");
        // A page save leaves the zoom alone.
        save(Some("maps"), None)
            .await
            .expect("the page should save");
        let state = load().await.expect("loads").into_inner();
        assert_eq!(
            (state.map_follow_zoom, state.last_page()),
            (Some(15), "maps")
        );

        let too_far = save(None, Some(23)).await.expect_err("above 22 is refused");
        assert_eq!(too_far.code(), tonic::Code::InvalidArgument);
        assert_eq!(load().await.unwrap().into_inner().map_follow_zoom, Some(15));

        save(None, Some(0)).await.expect("0 should save");
        assert_eq!(
            load().await.unwrap().into_inner().map_follow_zoom,
            None,
            "0 goes back to the frontend's default"
        );
        let _ = std::fs::remove_file(database_path);
    }

    /// #304: style and distance of the lane guidance are kept each on its
    /// own, a page save leaves them alone, UNSPECIFIED and 0 go back to the
    /// frontend's defaults, and what is out of range or unknown is refused
    /// without changing what was saved.
    #[tokio::test]
    async fn the_lane_guidance_is_kept_reset_and_checked() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-lane-guidance-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service = SystemServiceImpl::new(
            Arc::new(system_metrics::SystemMetricsHandle::new()),
            database_path.clone(),
            crate::power_supply::PowerSupplyHub::new(false),
        );
        let save = |page: Option<&str>, style: Option<i32>, meters: Option<u32>| {
            SystemService::save_ui_state(
                &service,
                Request::new(UiState {
                    last_page: page.map(str::to_string),
                    language: None,
                    map_follow_zoom: None,
                    traffic_enabled: None,
                    lane_guidance_style: style,
                    lane_guidance_meters: meters,
                }),
            )
        };
        let load = || async {
            let state = SystemService::get_ui_state(&service, Request::new(Empty {}))
                .await
                .expect("UI state should load")
                .into_inner();
            (state.lane_guidance_style, state.lane_guidance_meters)
        };
        let large = Some(LaneGuidanceStyle::Large as i32);

        assert_eq!(load().await, (None, None), "never saved");
        save(None, large, None)
            .await
            .expect("the style should save");
        save(None, None, Some(800))
            .await
            .expect("the distance should save");
        save(Some("maps"), None, None)
            .await
            .expect("the page should save");
        assert_eq!(load().await, (large, Some(800)), "each kept on its own");

        for meters in [199, 5001] {
            let refused = save(None, None, Some(meters))
                .await
                .expect_err("outside 200 to 5000 m");
            assert_eq!(refused.code(), tonic::Code::InvalidArgument, "{meters}");
        }
        for meters in [200, 5000] {
            save(None, None, Some(meters))
                .await
                .unwrap_or_else(|error| panic!("{meters} m is allowed: {error}"));
        }
        let unknown = save(None, Some(7), None)
            .await
            .expect_err("a style this backend does not know");
        assert_eq!(unknown.code(), tonic::Code::InvalidArgument);
        assert_eq!(load().await, (large, Some(5000)), "refusals change nothing");

        save(None, Some(LaneGuidanceStyle::Unspecified as i32), Some(0))
            .await
            .expect("the defaults should save");
        assert_eq!(
            load().await,
            (None, None),
            "back to the frontend's defaults"
        );
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn traffic_is_off_until_switched_on_and_survives_a_restart() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-traffic-switch-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let new_service = || {
            SystemServiceImpl::new(
                Arc::new(system_metrics::SystemMetricsHandle::new()),
                database_path.clone(),
                crate::power_supply::PowerSupplyHub::new(false),
            )
        };
        let service = new_service();
        let save = |page: Option<&str>, traffic: Option<bool>| {
            SystemService::save_ui_state(
                &service,
                Request::new(UiState {
                    last_page: page.map(str::to_string),
                    language: None,
                    map_follow_zoom: None,
                    traffic_enabled: traffic,
                    lane_guidance_style: None,
                    lane_guidance_meters: None,
                }),
            )
        };

        assert_eq!(
            traffic_setting(&service).await,
            Some(false),
            "off and always answered"
        );
        save(None, Some(true))
            .await
            .expect("switching on should save");
        // A page save leaves the switch alone.
        save(Some("maps"), None)
            .await
            .expect("the page should save");
        assert_eq!(traffic_setting(&service).await, Some(true));

        let restarted = new_service();
        assert_eq!(
            traffic_setting(&restarted).await,
            Some(true),
            "kept across a restart"
        );
        save(None, Some(false))
            .await
            .expect("switching off should save");
        assert_eq!(traffic_setting(&restarted).await, Some(false));
        let _ = std::fs::remove_file(database_path);
    }

    async fn traffic_setting(service: &SystemServiceImpl) -> Option<bool> {
        SystemService::get_ui_state(service, Request::new(Empty {}))
            .await
            .expect("UI state should load")
            .into_inner()
            .traffic_enabled
    }

    async fn check(service: &SystemServiceImpl, password: &str) -> bool {
        let request = Request::new(ExitPasswordRequest {
            password: password.to_string(),
        });
        SystemService::verify_exit_password(service, request)
            .await
            .expect("checking never fails")
            .into_inner()
            .valid
    }

    #[tokio::test]
    async fn system_service_checks_and_changes_the_exit_password() {
        // A configuration with its drop-in directory, as /etc/carnine has it.
        let directory =
            std::env::temp_dir().join(format!("carnine-exit-password-rpc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let config_path = directory.join("config.toml");
        std::fs::create_dir_all(config_path.with_extension("d")).unwrap();
        let service_for = |hash: Option<&str>| {
            SystemServiceImpl::new(
                Arc::new(system_metrics::SystemMetricsHandle::new()),
                PathBuf::new(),
                crate::power_supply::PowerSupplyHub::new(false),
            )
            .with_exit_password(Arc::new(crate::exit_password::Store::new(
                hash,
                Some(config_path.with_extension("d")),
            )))
        };
        let service = service_for(None);
        let change = |current: &str, new: &str| {
            SystemService::set_exit_password(
                &service,
                Request::new(SetExitPasswordRequest {
                    current_password: current.to_string(),
                    new_password: new.to_string(),
                }),
            )
        };

        assert!(check(&service, "4321").await);
        assert!(!check(&service, "1234").await);

        let wrong = change("1234", "neues-pw")
            .await
            .expect_err("a wrong current password is refused");
        assert_eq!(wrong.code(), tonic::Code::PermissionDenied);
        let short = change("4321", "12")
            .await
            .expect_err("a too short password is refused");
        assert_eq!(short.code(), tonic::Code::InvalidArgument);
        assert!(check(&service, "4321").await);

        assert!(
            change("4321", "neues-pw")
                .await
                .expect("the change should work")
                .into_inner()
                .success
        );
        assert!(check(&service, "neues-pw").await);
        assert!(!check(&service, "4321").await);

        // After a restart the backend reads the drop-in like any other.
        std::fs::write(&config_path, "").unwrap();
        let table = std::fs::read_to_string(
            config_path
                .with_extension("d")
                .join(crate::exit_password::DROP_IN_NAME),
        )
        .unwrap();
        let stored: toml::Table = toml::from_str(&table).unwrap();
        let restarted = service_for(stored["exit_password"]["hash"].as_str());
        assert!(check(&restarted, "neues-pw").await);
        assert!(!check(&restarted, "4321").await);
        std::fs::remove_dir_all(&directory).unwrap();
    }

    #[tokio::test]
    async fn system_service_hands_out_the_installed_licence_texts() {
        let dir = std::env::temp_dir().join(format!("carnine-licences-rpc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("carnine-backend")).unwrap();
        std::fs::write(dir.join("carnine-backend/copyright"), "GPL-3.0-only").unwrap();
        let service = SystemServiceImpl::new(
            Arc::new(system_metrics::SystemMetricsHandle::new()),
            PathBuf::new(),
            crate::power_supply::PowerSupplyHub::new(false),
        )
        .with_license_dir(dir.clone());
        let list = SystemService::get_licenses(&service, Request::new(Empty {}))
            .await
            .expect("licences answer")
            .into_inner();
        assert_eq!(list.documents.len(), 1);
        assert_eq!(list.documents[0].package, "carnine-backend");
        assert_eq!(list.documents[0].title, "CarNine Backend");
        assert_eq!(list.documents[0].text, "GPL-3.0-only");

        let empty = SystemServiceImpl::new(
            Arc::new(system_metrics::SystemMetricsHandle::new()),
            PathBuf::new(),
            crate::power_supply::PowerSupplyHub::new(false),
        )
        .with_license_dir(dir.join("missing"));
        let none = SystemService::get_licenses(&empty, Request::new(Empty {}))
            .await
            .expect("no licences installed is no error")
            .into_inner();
        assert!(none.documents.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn system_service_reports_the_power_supply() {
        let hub = crate::power_supply::PowerSupplyHub::new(false);
        let service = SystemServiceImpl::new(
            Arc::new(system_metrics::SystemMetricsHandle::new()),
            PathBuf::new(),
            hub.clone(),
        );
        let absent = SystemService::get_power_supply_status(&service, Request::new(Empty {}))
            .await
            .expect("status should be answerable without a supply")
            .into_inner();
        assert!(!absent.configured);
        assert_eq!(absent.ignition, None);

        let mut stream =
            SystemService::stream_power_supply_status(&service, Request::new(Empty {}))
                .await
                .expect("status stream should open")
                .into_inner();
        let first = stream.next().await.expect("current status first").unwrap();
        assert!(!first.configured);

        hub.set(crate::power_supply::PowerSupplyStatus {
            configured: true,
            connected: true,
            ignition: Some(false),
            state: Some(crate::power_supply::SupplyState::PowerOff),
            voltage_tenths: Some(134),
            alive: Some(2),
            board_temperature_celsius: Some(-7),
            firmware_version: Some(crate::power_supply::FirmwareVersion {
                major: 2,
                minor: 4,
                patch: 1,
            }),
            service_mode: false,
        });
        let changed = stream.next().await.expect("the change").unwrap();
        assert!(changed.configured && changed.connected);
        assert_eq!(changed.ignition, Some(false));
        assert_eq!(changed.state(), crate::PowerSupplyState::PowerOff);
        assert_eq!(changed.input_voltage_volts, Some(13.4));
        assert_eq!(changed.alive_count, Some(2));
        assert_eq!(changed.board_temperature_celsius, Some(-7));
        assert_eq!(changed.firmware_version.as_deref(), Some("V2.4.1"));
        assert!(!changed.service_mode);
    }

    #[tokio::test]
    async fn system_service_sets_the_power_supply_service_mode() {
        let hub = crate::power_supply::PowerSupplyHub::new(true);
        let service = SystemServiceImpl::new(
            Arc::new(system_metrics::SystemMetricsHandle::new()),
            PathBuf::new(),
            hub.clone(),
        );
        let set = |enabled| {
            SystemService::set_power_supply_service_mode(
                &service,
                Request::new(crate::PowerSupplyServiceModeRequest { enabled }),
            )
        };
        let on = set(true).await.expect("service mode on").into_inner();
        assert!(on.configured && on.service_mode);
        assert!(hub.current().service_mode);
        let off = set(false).await.expect("service mode off").into_inner();
        assert!(!off.service_mode);
        assert!(!hub.current().service_mode);
    }

    #[tokio::test]
    async fn system_service_serves_the_sampled_metrics() {
        let metrics = Arc::new(system_metrics::SystemMetricsHandle::new());
        let service = SystemServiceImpl::new(
            Arc::clone(&metrics),
            PathBuf::new(),
            crate::power_supply::PowerSupplyHub::new(false),
        );

        // Before the first sample the snapshot is empty but still answerable,
        // so a client that connects during startup does not get an error.
        let empty = SystemService::get_system_metrics(&service, Request::new(Empty {}))
            .await
            .expect("metrics should be answerable before the first sample")
            .into_inner();
        assert_eq!(empty.sampled_at_unix_ms, 0);

        let mut stream = SystemService::stream_system_metrics(&service, Request::new(Empty {}))
            .await
            .expect("metrics stream should open")
            .into_inner();
        let snapshot = stream
            .next()
            .await
            .expect("stream should open with a snapshot")
            .expect("snapshot should be valid");
        assert_eq!(snapshot.sampled_at_unix_ms, 0);

        metrics.publish_for_test(SystemMetrics {
            cpu_temperature_celsius: Some(41.5),
            load_average_1m: 0.75,
            sampled_at_unix_ms: 1_700_000_000_000,
            ..SystemMetrics::default()
        });

        let pushed = stream
            .next()
            .await
            .expect("stream should push the new sample")
            .expect("sample should be valid");
        assert_eq!(pushed.cpu_temperature_celsius, Some(41.5));
        assert_eq!(pushed.sampled_at_unix_ms, 1_700_000_000_000);

        let latest = SystemService::get_system_metrics(&service, Request::new(Empty {}))
            .await
            .expect("metrics should be answerable")
            .into_inner();
        assert_eq!(latest.load_average_1m, 0.75);
    }

    #[tokio::test]
    async fn system_service_streams_the_thermal_status() {
        let metrics = Arc::new(system_metrics::SystemMetricsHandle::new());
        let service = SystemServiceImpl::new(
            Arc::clone(&metrics),
            PathBuf::new(),
            crate::power_supply::PowerSupplyHub::new(false),
        );
        let mut stream = SystemService::stream_thermal_status(&service, Request::new(Empty {}))
            .await
            .expect("thermal stream should open")
            .into_inner();
        let current = stream
            .next()
            .await
            .expect("stream should open with the current status")
            .expect("status should be valid");
        assert!(!current.overheated);

        metrics.publish_thermal_for_test(ThermalStatus {
            overheated: true,
            cpu_temperature_celsius: Some(76.5),
            warn_celsius: 75.0,
            clear_celsius: 70.0,
            changed_at_unix_ms: 1_700_000_000_000,
        });

        let pushed = stream
            .next()
            .await
            .expect("stream should push the change")
            .expect("status should be valid");
        assert!(pushed.overheated);
        assert_eq!(pushed.cpu_temperature_celsius, Some(76.5));

        // A UI that connects while the CPU is hot learns it at once.
        let latest = SystemService::get_thermal_status(&service, Request::new(Empty {}))
            .await
            .expect("thermal status should be answerable")
            .into_inner();
        assert!(latest.overheated);
        let mut late = SystemService::stream_thermal_status(&service, Request::new(Empty {}))
            .await
            .expect("thermal stream should open")
            .into_inner();
        assert!(
            late.next()
                .await
                .expect("a late stream opens with the current status")
                .expect("status should be valid")
                .overheated
        );
    }

    #[tokio::test]
    async fn media_and_audio_service_versions_match_central_version() {
        let configuration = test_configuration();
        let media = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            configuration.media.database_path.clone(),
            configuration.media.folders.clone(),
            configuration.media.supported_formats.clone(),
            configuration.media.resume_mode.clone(),
            configuration.media.cover_cache_dir.clone(),
        );
        let audio = AudioServiceImpl::new();

        let media_version = MediaService::get_service_version(&media, Request::new(Empty {}))
            .await
            .expect("media version should be available")
            .into_inner();
        let audio_version = AudioService::get_service_version(&audio, Request::new(Empty {}))
            .await
            .expect("audio version should be available")
            .into_inner();

        assert_eq!(media_version, audio_version);
        assert_eq!(
            format!(
                "{}.{}.{}",
                media_version.major, media_version.minor, media_version.patch
            ),
            env!("CARNINE_VERSION")
        );
    }

    #[test]
    fn configuration_to_proto_carries_the_loaded_values() {
        let original = test_configuration();
        let proto = configuration_to_proto(&original);

        assert_eq!(
            proto.socket_path,
            original.server.socket_path.display().to_string()
        );
        assert_eq!(
            proto.database_path,
            original.media.database_path.display().to_string()
        );
        assert_eq!(
            proto.media_folders,
            original
                .media
                .folders
                .iter()
                .map(|folder| folder.display().to_string())
                .collect::<Vec<_>>()
        );
        assert_eq!(proto.supported_formats, original.media.supported_formats);
        assert_eq!(proto.rescan_on_start, original.media.rescan_on_start);
        assert_eq!(proto.resume_mode, original.media.resume_mode);
        assert_eq!(proto.log_level, original.logging.level);
    }

    #[tokio::test]
    async fn config_service_answers_with_the_configuration_it_started_with() {
        let original = test_configuration();
        let service = ConfigServiceImpl::new(original.clone());
        let answered = ConfigService::get_configuration(&service, Request::new(Empty {}))
            .await
            .expect("GetConfiguration should answer")
            .into_inner();
        assert_eq!(answered, configuration_to_proto(&original));
    }

    #[tokio::test]
    async fn install_settings_are_shown_and_saved_behind_the_exit_password() {
        use crate::carnine::install_setting_change::Change;
        use crate::carnine::{
            GetInstallSettingsRequest, InstallSetting, InstallSettingKind, InstallSettings,
            SaveInstallSettingsRequest,
        };
        use crate::{exit_password, install_settings};
        let directory = std::env::temp_dir().join(format!(
            "carnine-service-install-settings-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(directory.join("config.d")).unwrap();
        let config_path = directory.join("config.toml");
        std::fs::write(
            &config_path,
            include_str!("../../../resources/config/carnine.toml"),
        )
        .unwrap();
        let cards_path = directory.join("cards");
        std::fs::write(
            &cards_path,
            " 2 [Headphones     ]: bcm2835_headpho - bcm2835 Headphones\n                      bcm2835 Headphones\n",
        )
        .unwrap();
        let running =
            config::Config::with_ui_drop_in(&config_path, &toml::Table::new(), |_| None).unwrap();
        let hash = exit_password::hash("test-pass").unwrap();
        let service = ConfigServiceImpl::new(running.clone()).with_install_settings(
            config_path.clone(),
            Arc::new(exit_password::Store::new(Some(&hash), None)),
            cards_path,
        );
        let ui = directory.join("config.d").join(config::UI_DROP_IN);

        let get = |language: &str| {
            ConfigService::get_install_settings(
                &service,
                Request::new(GetInstallSettingsRequest {
                    language: language.to_string(),
                }),
            )
        };
        let source_texts = |settings: &InstallSettings| {
            let source = settings
                .settings
                .iter()
                .find(|setting| setting.key == "reverse_gear.source")
                .unwrap();
            (
                source.group.clone(),
                source.label.clone(),
                source.choices[1].label.clone(),
            )
        };
        let shown = get("").await.unwrap().into_inner();
        assert_eq!(
            source_texts(&shown),
            (
                "Rückwärtsgang".into(),
                "Quelle".into(),
                "GPIO-Eingang".into()
            ),
            "no language: German, as before #217"
        );
        let english = get("en-US").await.unwrap().into_inner();
        assert_eq!(
            source_texts(&english),
            ("Reverse gear".into(), "Source".into(), "GPIO input".into())
        );
        assert_eq!(
            source_texts(&get("xx").await.unwrap().into_inner()),
            source_texts(&shown),
            "unknown language: German"
        );
        for (german, english) in shown.settings.iter().zip(&english.settings) {
            assert_eq!(german.key, english.key);
            assert_eq!(german.value, english.value, "{}", german.key);
            assert!(
                !english.label.is_empty() && !english.help.is_empty(),
                "{}",
                english.key
            );
            let values = |setting: &InstallSetting| -> Vec<String> {
                setting
                    .choices
                    .iter()
                    .map(|choice| choice.value.clone())
                    .collect()
            };
            assert_eq!(
                values(german),
                values(english),
                "choice values never change"
            );
        }
        assert_eq!(shown.settings.len(), install_settings::SCHEMA.len());
        assert!(!shown.restart_required);
        assert_eq!(shown.ui_drop_in_error, "");
        assert!(shown.config_problems.is_empty());
        assert!(!shown.safe_mode);
        assert_eq!(shown.ui_drop_in_path, ui.display().to_string());
        let card = shown
            .settings
            .iter()
            .find(|setting| setting.key == "audio.output_card")
            .unwrap();
        assert_eq!(card.kind(), InstallSettingKind::SoundCard);
        assert_eq!(card.choices[0].value, "Headphones");
        let debounce = shown
            .settings
            .iter()
            .find(|setting| setting.key == "reverse_gear.debounce_ms")
            .unwrap();
        assert_eq!(
            (
                debounce.kind(),
                debounce.min,
                debounce.max,
                debounce.unit.as_str()
            ),
            (InstallSettingKind::Integer, 0, 1000, "ms")
        );

        let save = |password: &str, changes: Vec<(&str, Option<Change>)>| {
            let request = SaveInstallSettingsRequest {
                password: password.to_string(),
                language: "fr".to_string(),
                changes: changes
                    .into_iter()
                    .map(|(key, change)| crate::carnine::InstallSettingChange {
                        key: key.to_string(),
                        change,
                    })
                    .collect(),
            };
            ConfigService::save_install_settings(&service, Request::new(request))
        };
        let rear = || ("audio.rear_percent", Some(Change::Value("40".into())));

        let wrong = save("wrong", vec![rear()]).await.unwrap_err();
        assert_eq!(wrong.code(), tonic::Code::PermissionDenied);
        let unknown = save(
            "test-pass",
            vec![("exit_password.hash", Some(Change::Value("x".into())))],
        )
        .await
        .unwrap_err();
        assert_eq!(unknown.code(), tonic::Code::InvalidArgument);
        let empty = save("test-pass", vec![("audio.rear_percent", None)])
            .await
            .unwrap_err();
        assert_eq!(empty.code(), tonic::Code::InvalidArgument);
        let invalid = save(
            "test-pass",
            vec![("reverse_gear.source", Some(Change::Value("gpio".into())))],
        )
        .await
        .unwrap_err();
        assert_eq!(invalid.code(), tonic::Code::InvalidArgument);
        assert!(
            invalid.message().contains("gpio_line"),
            "{}",
            invalid.message()
        );
        assert!(!ui.exists(), "nothing is written before a valid save");

        let saved = save(
            "test-pass",
            vec![rear(), ("audio.channels", Some(Change::Reset(true)))],
        )
        .await
        .unwrap()
        .into_inner();
        assert!(saved.restart_required);
        assert_eq!(
            source_texts(&saved),
            (
                "Marche arrière".into(),
                "Source".into(),
                "Entrée GPIO".into()
            ),
            "the answer to a save is in the language of the request"
        );
        let rear = saved
            .settings
            .iter()
            .find(|setting| setting.key == "audio.rear_percent")
            .unwrap();
        assert_eq!(rear.value, "40");
        assert_eq!(rear.origin, ui.display().to_string());
        assert!(rear.restart_pending);
        assert!(std::fs::read_to_string(&ui)
            .unwrap()
            .contains("rear_percent = 40"));

        let without = ConfigServiceImpl::new(running);
        let unavailable = ConfigService::get_install_settings(
            &without,
            Request::new(GetInstallSettingsRequest::default()),
        )
        .await
        .unwrap_err();
        assert_eq!(unavailable.code(), tonic::Code::Unavailable);
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[tokio::test]
    async fn rescan_service_emits_progress_events() {
        let folder = std::env::temp_dir().join(format!(
            "carnine-service-rescan-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("media folder should be created");
        let media_path = folder.join("service-song.mp3");
        std::fs::write(&media_path, b"test").expect("media file should be created");
        let database_path = folder.join("media.sqlite3");
        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path,
            vec![folder.clone()],
            vec!["mp3".to_string()],
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        let response = service
            .rescan_media(Request::new(RescanMediaRequest {}))
            .await
            .expect("rescan should succeed");
        let events = response.into_inner().collect::<Vec<_>>().await;

        assert_eq!(events.len(), 3);
        assert_eq!(
            events[0].as_ref().expect("start event").event,
            LibraryEventType::LibraryScanStarted as i32
        );
        assert_eq!(
            events[1].as_ref().expect("progress event").event,
            LibraryEventType::LibraryProgress as i32
        );
        assert_eq!(events[1].as_ref().expect("progress event").imported, 1);
        assert_eq!(
            events[2].as_ref().expect("complete event").event,
            LibraryEventType::LibraryScanCompleted as i32
        );
        let _ = std::fs::remove_dir_all(folder);
    }

    #[tokio::test]
    async fn start_scan_fills_the_library_and_reports_it() {
        let folder =
            std::env::temp_dir().join(format!("carnine-start-scan-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("media folder should be created");
        std::fs::write(folder.join("start-song.mp3"), b"test").expect("media file");
        let database_path = folder.join("media.sqlite3");
        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            vec![folder.clone()],
            vec!["mp3".to_string()],
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        let mut events = service.library_events.subscribe();

        service
            .spawn_start_scan()
            .await
            .expect("start scan should finish");

        let mut kinds = Vec::new();
        while let Ok(event) = events.try_recv() {
            kinds.push(event.event);
        }
        assert_eq!(
            kinds,
            vec![
                LibraryEventType::LibraryScanStarted as i32,
                LibraryEventType::LibraryProgress as i32,
                LibraryEventType::LibraryScanCompleted as i32,
            ]
        );
        let database = database::Database::open(&database_path).expect("database");
        assert_eq!(
            database.search_media("").expect("media list").len(),
            1,
            "the start scan should have imported the file"
        );
        let _ = std::fs::remove_dir_all(folder);
    }

    #[tokio::test]
    async fn player_event_stream_starts_with_snapshot() {
        use tokio_stream::StreamExt;

        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            std::env::temp_dir().join(format!(
                "carnine-player-events-{}.sqlite3",
                std::process::id()
            )),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        let mut events = service
            .stream_player_events(Request::new(super::Empty {}))
            .await
            .expect("player events should open")
            .into_inner();
        let event = events
            .next()
            .await
            .expect("snapshot should exist")
            .expect("snapshot should be valid");

        assert_eq!(event.event, PlayerEventType::PlayerSnapshot as i32);
        assert_eq!(event.state.expect("snapshot state").status, "stopped");

        let _ = service.player.execute("invalid", "");
        let event = events
            .next()
            .await
            .expect("error event should arrive")
            .expect("error event should be valid");

        assert_eq!(event.event, PlayerEventType::PlayerError as i32);
        assert!(event.message.contains("unknown media command"));
    }

    #[tokio::test]
    async fn player_event_stream_emits_position_updates_while_playing() {
        let player = MediaPlayer::with_engine(Box::new(FakeAudioEngine));
        let service = MediaServiceImpl::with_player(
            player,
            std::env::temp_dir().join(format!(
                "carnine-position-events-{}.sqlite3",
                std::process::id()
            )),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        let mut events = service
            .stream_player_events(Request::new(Empty {}))
            .await
            .expect("player events should open")
            .into_inner();
        let snapshot = events
            .next()
            .await
            .expect("snapshot should exist")
            .expect("snapshot should be valid");
        assert_eq!(snapshot.event, PlayerEventType::PlayerSnapshot as i32);

        service
            .player
            .play_playlist(
                1,
                vec![(1, "fake-audio.mp3".to_string())],
                None,
                0,
                "auto-play",
            )
            .expect("fake playback should start");

        let started = events
            .next()
            .await
            .expect("start event should arrive")
            .expect("start event should be valid");
        assert_eq!(started.event, PlayerEventType::PlayerPlaybackStarted as i32);

        let first = tokio::time::timeout(Duration::from_secs(2), events.next())
            .await
            .expect("first position event should arrive")
            .expect("position stream should remain open")
            .expect("first position event should be valid");
        let second = tokio::time::timeout(Duration::from_secs(2), events.next())
            .await
            .expect("second position event should arrive")
            .expect("position stream should remain open")
            .expect("second position event should be valid");

        assert_eq!(first.event, PlayerEventType::PlayerPositionChanged as i32);
        assert_eq!(second.event, PlayerEventType::PlayerPositionChanged as i32);
        assert!(
            second.state.expect("second state should exist").position_ms
                >= first.state.expect("first state should exist").position_ms
        );
    }

    #[tokio::test]
    async fn player_event_stream_supports_multiple_subscribers() {
        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            std::env::temp_dir().join(format!(
                "carnine-multiple-player-events-{}.sqlite3",
                std::process::id()
            )),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        let mut first = service
            .stream_player_events(Request::new(Empty {}))
            .await
            .expect("first player stream should open")
            .into_inner();
        let mut second = service
            .stream_player_events(Request::new(Empty {}))
            .await
            .expect("second player stream should open")
            .into_inner();

        assert_eq!(
            first
                .next()
                .await
                .expect("first snapshot")
                .expect("valid event")
                .event,
            PlayerEventType::PlayerSnapshot as i32
        );
        assert_eq!(
            second
                .next()
                .await
                .expect("second snapshot")
                .expect("valid event")
                .event,
            PlayerEventType::PlayerSnapshot as i32
        );

        service
            .player
            .execute("invalid", "")
            .expect_err("invalid command should publish an error event");

        assert_eq!(
            first
                .next()
                .await
                .expect("first update")
                .expect("valid event")
                .event,
            PlayerEventType::PlayerError as i32
        );
        assert_eq!(
            second
                .next()
                .await
                .expect("second update")
                .expect("valid event")
                .event,
            PlayerEventType::PlayerError as i32
        );
    }

    #[tokio::test]
    async fn lagging_player_event_stream_reports_resource_exhausted() {
        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            std::env::temp_dir().join(format!(
                "carnine-lagging-player-events-{}.sqlite3",
                std::process::id()
            )),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        let mut events = service
            .stream_player_events(Request::new(Empty {}))
            .await
            .expect("player stream should open")
            .into_inner();
        let snapshot = events.next().await.expect("snapshot should exist");
        assert_eq!(
            snapshot.expect("snapshot should be valid").event,
            PlayerEventType::PlayerSnapshot as i32
        );

        for _ in 0..=32 {
            service
                .player
                .execute("invalid", "")
                .expect_err("invalid command should publish an error event");
        }

        let error = events
            .next()
            .await
            .expect("lagging stream should report an error")
            .expect_err("lagging stream should not silently drop events");
        assert_eq!(error.code(), tonic::Code::ResourceExhausted);
    }

    #[test]
    fn restart_current_track_preserves_queue_position() {
        let player = MediaPlayer::with_engine(Box::new(FakeAudioEngine));
        player
            .play_playlist(
                1,
                vec![
                    (10, "first.wav".to_string()),
                    (11, "second.wav".to_string()),
                ],
                Some(11),
                0,
                "auto-play",
            )
            .expect("fake playback should start");

        let result = player.execute("restart", "");

        assert!(result.is_ok());
        assert_eq!(player.playlist_id(), Some(1));
        assert_eq!(player.playlist_entry_id(), Some(11));
        assert_eq!(player.media_path(), "second.wav");
        assert_eq!(player.position_ms(), 0);
        assert_eq!(player.state(), "playing");
    }

    #[test]
    fn direct_track_play_clears_previous_playlist_context() {
        let player = MediaPlayer::with_engine(Box::new(FakeAudioEngine));
        player
            .play_playlist(
                1,
                vec![(10, "playlist.wav".to_string())],
                None,
                0,
                "restore_paused",
            )
            .expect("playlist should load");
        player.execute("stop", "").expect("playback should stop");
        let path = std::env::temp_dir().join(format!("carnine-direct-{}.wav", std::process::id()));
        std::fs::write(&path, b"fake").expect("test media should be created");

        player
            .execute("play", &path.to_string_lossy())
            .expect("direct playback should start");

        assert_eq!(player.playlist_id(), None);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn queue_entry_playback_switches_track_without_changing_queue() {
        let player = MediaPlayer::with_engine(Box::new(FakeAudioEngine));
        player
            .play_playlist(
                1,
                vec![
                    (10, "first.wav".to_string()),
                    (11, "second.wav".to_string()),
                    (12, "third.wav".to_string()),
                ],
                Some(10),
                0,
                "auto-play",
            )
            .expect("fake playback should start");

        player
            .execute("queue-entry", "2")
            .expect("queue entry should start");

        assert_eq!(player.playlist_id(), Some(1));
        assert_eq!(player.playlist_entry_id(), Some(12));
        assert_eq!(player.media_path(), "third.wav");
        assert_eq!(player.position_ms(), 0);
        assert_eq!(player.state(), "playing");
    }

    #[test]
    fn queue_entry_rejects_index_outside_queue() {
        let player = MediaPlayer::with_engine(Box::new(FakeAudioEngine));
        player
            .play_playlist(1, vec![(10, "first.wav".to_string())], None, 0, "auto-play")
            .expect("fake playback should start");

        let error = player
            .execute("queue-entry", "1")
            .expect_err("out-of-range entry should fail");

        assert!(error.to_string().contains("queue index out of range"));
    }

    #[test]
    fn queue_entry_starts_a_playlist_that_was_only_restored() {
        let player = MediaPlayer::with_engine(Box::new(FakeAudioEngine));
        player
            .play_playlist(
                1,
                vec![
                    (10, "first.wav".to_string()),
                    (11, "second.wav".to_string()),
                ],
                None,
                0,
                "restore_paused",
            )
            .expect("playlist should load");
        assert_eq!(player.state(), "paused");

        player
            .execute("queue-entry", "1")
            .expect("tapping an entry should start it");

        assert_eq!(player.state(), "playing");
        assert_eq!(player.media_path(), "second.wav");
        assert_eq!(player.playlist_entry_id(), Some(11));
    }

    #[test]
    fn queue_entry_publishes_track_changed_event() {
        let player = MediaPlayer::with_engine(Box::new(FakeAudioEngine));
        let mut events = player.subscribe_events();
        player
            .play_playlist(
                1,
                vec![
                    (10, "first.wav".to_string()),
                    (11, "second.wav".to_string()),
                ],
                None,
                0,
                "auto-play",
            )
            .expect("fake playback should start");
        let _ = events.try_recv().expect("start event should be published");

        player
            .execute("queue-entry", "1")
            .expect("queue entry should start");
        let event = events.try_recv().expect("track event should be published");

        assert_eq!(event.event, PlayerEventType::PlayerTrackChanged as i32);
        assert_eq!(event.state.expect("event state").media_path, "second.wav");
    }

    #[tokio::test]
    async fn missing_media_tools_are_reported_on_scan_and_replayed() {
        let folder =
            std::env::temp_dir().join(format!("carnine-media-tools-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("media folder should be created");
        let mut service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            folder.join("media.sqlite3"),
            vec![folder.clone()],
            vec!["mp3".to_string()],
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        service.media_tools_probe = || false;

        let events = service
            .rescan_media(Request::new(RescanMediaRequest {}))
            .await
            .expect("rescan should succeed")
            .into_inner()
            .collect::<Vec<_>>()
            .await;
        let kinds = events
            .iter()
            .map(|event| event.as_ref().expect("valid event").event)
            .collect::<Vec<_>>();
        assert_eq!(
            &kinds[..2],
            &[
                LibraryEventType::LibraryScanStarted as i32,
                LibraryEventType::LibraryMetadataToolMissing as i32,
            ]
        );

        let replayed = service
            .stream_library_events(Request::new(Empty {}))
            .await
            .expect("library events should open")
            .into_inner()
            .next()
            .await
            .expect("replayed event should arrive")
            .expect("replayed event should be valid");
        assert_eq!(
            replayed.event,
            LibraryEventType::LibraryMetadataToolMissing as i32
        );

        service.media_tools_probe = || true;
        let events = service
            .rescan_media(Request::new(RescanMediaRequest {}))
            .await
            .expect("rescan should succeed")
            .into_inner()
            .collect::<Vec<_>>()
            .await;
        assert!(events.iter().all(|event| {
            event.as_ref().expect("valid event").event
                != LibraryEventType::LibraryMetadataToolMissing as i32
        }));
        assert!(!service
            .media_tools_missing
            .load(std::sync::atomic::Ordering::Relaxed));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_cancelled_scan_ends_with_an_error_instead_of_completed() {
        let folder =
            std::env::temp_dir().join(format!("carnine-scan-cancelled-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("media folder should be created");
        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            folder.join("media.sqlite3"),
            vec![folder.clone()],
            vec!["mp3".to_string()],
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        service.cancel_scans();

        let events = service.scan_events().expect("scan events should be built");

        let last = events.last().expect("a scan has events");
        assert_eq!(last.event, LibraryEventType::LibraryError as i32);
        assert_eq!(last.message, "scan cancelled");
        assert!(events
            .iter()
            .all(|event| event.event != LibraryEventType::LibraryScanCompleted as i32));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[tokio::test]
    async fn library_event_stream_receives_rescan_events() {
        let folder =
            std::env::temp_dir().join(format!("carnine-library-events-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("media folder should be created");
        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            folder.join("media.sqlite3"),
            vec![folder.clone()],
            vec!["mp3".to_string()],
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        let mut events = service
            .stream_library_events(Request::new(Empty {}))
            .await
            .expect("library events should open")
            .into_inner();

        service
            .rescan_media(Request::new(RescanMediaRequest {}))
            .await
            .expect("rescan should succeed");

        let event = events
            .next()
            .await
            .expect("scan event should arrive")
            .expect("scan event should be valid");
        assert_eq!(event.event, LibraryEventType::LibraryScanStarted as i32);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[tokio::test]
    async fn audio_event_stream_starts_with_the_missing_output() {
        let (events, _) = tokio::sync::broadcast::channel(32);
        let service = AudioServiceImpl::with_events(
            events,
            Arc::new(crate::audio_volume::AudioVolume::new(PathBuf::from(
                "/var/lib/carnine/audio-volume",
            ))),
            Arc::new(|| false),
        );
        let mut events = service
            .stream_audio_events(Request::new(Empty {}))
            .await
            .expect("audio events should open")
            .into_inner();

        let snapshot = events
            .next()
            .await
            .expect("audio snapshot should arrive")
            .expect("audio snapshot should be valid");
        assert_eq!(
            snapshot.event,
            AudioEventType::AudioOutputUnavailable as i32
        );
    }

    #[tokio::test]
    async fn audio_service_lists_the_cards_and_the_configured_output() {
        use crate::audio_output::OutputChoice;
        use crate::carnine::audio_service_server::AudioService;
        let cards =
            std::env::temp_dir().join(format!("carnine-asound-cards-{}", std::process::id()));
        std::fs::write(
            &cards,
            " 0 [vc4hdmi0       ]: vc4-hdmi - vc4-hdmi-0\n                      vc4-hdmi-0\n 2 [Headphones     ]: bcm2835_headpho - bcm2835 Headphones\n                      bcm2835 Headphones\n",
        )
        .unwrap();

        let service =
            AudioServiceImpl::new().with_output(OutputChoice::card("Headphones"), cards.clone());
        let outputs = AudioService::list_audio_outputs(&service, Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        let listed: Vec<(&str, u32, bool)> = outputs
            .outputs
            .iter()
            .map(|output| (output.card_id.as_str(), output.index, output.configured))
            .collect();
        assert_eq!(listed, [("vc4hdmi0", 0, false), ("Headphones", 2, true)]);
        assert_eq!(outputs.outputs[1].name, "bcm2835 Headphones");
        assert_eq!(outputs.configured_card, "Headphones");
        assert!(outputs.configured_card_present);
        assert_eq!(
            (outputs.mixer_card.as_str(), outputs.mixer_control.as_str()),
            ("Headphones", "PCM")
        );

        // A card that is not there: the backend plays on the default.
        let missing = AudioServiceImpl::new().with_output(OutputChoice::card("USB"), cards.clone());
        let outputs = AudioService::list_audio_outputs(&missing, Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        assert!(!outputs.configured_card_present);
        assert!(outputs.outputs.iter().all(|output| !output.configured));
        // The mixer that is really set then is card 0's (jeep-pi 20.11.:
        // it used to name the missing card).
        assert_eq!(
            (outputs.mixer_card.as_str(), outputs.mixer_control.as_str()),
            ("0", "PCM")
        );

        // Nothing configured, no ALSA (WSL): no cards, default card 0.
        let plain = AudioServiceImpl::new()
            .with_output(OutputChoice::default(), cards.with_extension("missing"));
        let outputs = AudioService::list_audio_outputs(&plain, Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        assert!(outputs.outputs.is_empty());
        assert!(outputs.configured_card_present);
        assert_eq!(outputs.configured_card, "");
        assert_eq!(outputs.mixer_card, "0");
        std::fs::remove_file(&cards).unwrap();
    }

    #[tokio::test]
    async fn audio_event_stream_starts_with_status_and_receives_updates() {
        let service = AudioServiceImpl::new();
        let mut events = service
            .stream_audio_events(Request::new(Empty {}))
            .await
            .expect("audio events should open")
            .into_inner();

        let snapshot = events
            .next()
            .await
            .expect("audio snapshot should arrive")
            .expect("audio snapshot should be valid");
        assert_eq!(snapshot.event, AudioEventType::AudioReady as i32);
        assert_eq!(snapshot.message, "audio ready");

        service.publish(AudioEventType::AudioDeviceChanged, "audio device changed");
        let event = events
            .next()
            .await
            .expect("audio update should arrive")
            .expect("audio update should be valid");
        assert_eq!(event.event, AudioEventType::AudioDeviceChanged as i32);
    }

    #[test]
    fn service_persists_and_restores_playlist_resume_context() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-resume-service-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should save");
        let media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/last.mp3".to_string(),
                title: "Last".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 100_000,
                status: "AVAILABLE".to_string(),
                cover_path: None,
            })
            .expect("media should save");
        let playlist_id = database
            .create_playlist("Resume")
            .expect("playlist should save");
        let playlist_entry_id = database
            .add_playlist_entry(playlist_id, media_id)
            .expect("playlist entry should save");
        drop(database);
        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        service
            .player
            .play_playlist(
                playlist_id,
                vec![(playlist_entry_id, "/music/last.mp3".to_string())],
                Some(playlist_entry_id),
                12_345,
                "restore_paused",
            )
            .expect("resume context should load");
        service.player.set_repeat_mode(RepeatMode::RepeatQueue);
        service.player.set_shuffle_mode(true);
        service
            .save_resume_state()
            .expect("resume context should save");

        let restored_service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        restored_service
            .restore_resume_state()
            .expect("resume context should restore");

        assert_eq!(restored_service.player.playlist_id(), Some(playlist_id));
        assert_eq!(
            restored_service.player.playlist_entry_id(),
            Some(playlist_entry_id)
        );
        assert_eq!(restored_service.player.position_ms(), 12_345);
        assert_eq!(restored_service.player.state(), "paused");
        assert_eq!(
            restored_service.player.repeat_mode(),
            RepeatMode::RepeatQueue
        );
        assert!(restored_service.player.shuffle_enabled());
        let _ = std::fs::remove_file(database_path);
    }

    /// A service on a fresh database with a two-track playlist.
    fn service_with_two_track_playlist(name: &str) -> (MediaServiceImpl, PathBuf, i64, [i64; 2]) {
        let database_path =
            std::env::temp_dir().join(format!("carnine-{name}-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&database_path);
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should save");
        let playlist_id = database
            .create_playlist("Hörbuch")
            .expect("playlist should save");
        let mut entry_ids = [0; 2];
        for (index, entry_id) in entry_ids.iter_mut().enumerate() {
            let media_id = database
                .upsert_media(&database::MediaRecord {
                    id: 0,
                    source_id,
                    path: format!("/music/chapter-{index}.mp3"),
                    title: format!("Kapitel {index}"),
                    artist: "Artist".to_string(),
                    duration_ms: 600_000,
                    status: "AVAILABLE".to_string(),
                    cover_path: None,
                })
                .expect("media should save");
            *entry_id = database
                .add_playlist_entry(playlist_id, media_id)
                .expect("playlist entry should save");
        }
        drop(database);
        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        (service, database_path, playlist_id, entry_ids)
    }

    /// Loads the two-track playlist of [`service_with_two_track_playlist`]
    /// at its first entry, paused.
    fn load_two_track_playlist(service: &MediaServiceImpl, playlist_id: i64, entries: [i64; 2]) {
        service
            .player
            .play_playlist(
                playlist_id,
                vec![
                    (entries[0], "/music/chapter-0.mp3".to_string()),
                    (entries[1], "/music/chapter-1.mp3".to_string()),
                ],
                Some(entries[0]),
                0,
                "restore_paused",
            )
            .expect("playlist should load");
    }

    #[tokio::test]
    async fn rename_playlist_trims_saves_and_announces_the_name() {
        let (service, database_path, playlist_id, _) =
            service_with_two_track_playlist("playlist-rename");
        let mut events = service.library_events.subscribe();

        let playlist = service
            .rename_playlist(Request::new(RenamePlaylistRequest {
                playlist_id: playlist_id as u64,
                name: "  Krimi ".to_string(),
            }))
            .await
            .expect("rename should work")
            .into_inner();

        assert_eq!(playlist.id, playlist_id as u64);
        assert_eq!(playlist.name, "Krimi");
        let stored = service
            .get_playlist(Request::new(GetPlaylistRequest {
                playlist_id: playlist_id as u64,
            }))
            .await
            .expect("playlist should load")
            .into_inner();
        assert_eq!(stored.name, "Krimi");
        assert_eq!(stored.entries.len(), 2, "the entries stay");
        let event = events.try_recv().expect("the rename is announced");
        assert_eq!(event.event, LibraryEventType::PlaylistRenamed as i32);
        assert_eq!(event.playlist_id, playlist_id as u64);
        assert_eq!(event.playlist_name, "Krimi");
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn rename_playlist_rejects_empty_taken_and_unknown() {
        let (service, database_path, playlist_id, _) =
            service_with_two_track_playlist("playlist-rename-errors");
        database::Database::open(&database_path)
            .unwrap()
            .create_playlist("Musik")
            .unwrap();
        let rename = |playlist_id: i64, name: &str| {
            service.rename_playlist(Request::new(RenamePlaylistRequest {
                playlist_id: playlist_id as u64,
                name: name.to_string(),
            }))
        };

        let empty = rename(playlist_id, "  ").await.expect_err("empty name");
        assert_eq!(empty.code(), tonic::Code::InvalidArgument);
        let taken = rename(playlist_id, "Musik").await.expect_err("taken name");
        assert_eq!(taken.code(), tonic::Code::AlreadyExists);
        let unknown = rename(999, "Neu").await.expect_err("unknown playlist");
        assert_eq!(unknown.code(), tonic::Code::NotFound);
        assert_eq!(
            database::Database::open(&database_path)
                .unwrap()
                .playlist_name(playlist_id)
                .unwrap(),
            "Hörbuch"
        );
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn delete_playlist_removes_it_and_announces_it() {
        let (service, database_path, playlist_id, _) =
            service_with_two_track_playlist("playlist-delete");
        let mut events = service.library_events.subscribe();
        let delete = || {
            service.delete_playlist(Request::new(DeletePlaylistRequest {
                playlist_id: playlist_id as u64,
            }))
        };

        delete().await.expect("delete should work");

        let gone = service
            .get_playlist(Request::new(GetPlaylistRequest {
                playlist_id: playlist_id as u64,
            }))
            .await
            .expect_err("the playlist is gone");
        assert_eq!(gone.code(), tonic::Code::NotFound);
        let event = events.try_recv().expect("the delete is announced");
        assert_eq!(event.event, LibraryEventType::PlaylistDeleted as i32);
        assert_eq!(event.playlist_id, playlist_id as u64);
        let again = delete().await.expect_err("already deleted");
        assert_eq!(again.code(), tonic::Code::NotFound);
        let _ = std::fs::remove_file(database_path);
    }

    // The loaded playlist: the current track stays as a loose one, and the
    // last place saved points at it, not at the deleted playlist.
    #[tokio::test]
    async fn delete_playlist_keeps_the_loaded_track_as_a_loose_one() {
        let (service, database_path, playlist_id, entries) =
            service_with_two_track_playlist("playlist-delete-loaded");
        load_two_track_playlist(&service, playlist_id, entries);
        service.save_resume_state().unwrap();

        service
            .delete_playlist(Request::new(DeletePlaylistRequest {
                playlist_id: playlist_id as u64,
            }))
            .await
            .expect("delete should work");

        assert_eq!(service.player.playlist_id(), None);
        assert_eq!(service.player.media_path(), "/music/chapter-0.mp3");
        let last = database::Database::open(&database_path)
            .unwrap()
            .load_resume_state()
            .unwrap()
            .unwrap();
        assert_eq!(last.playlist_id, None);
        assert_eq!(last.media_path.as_deref(), Some("/music/chapter-0.mp3"));
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn remove_playlist_entry_returns_the_rest_and_the_player_follows() {
        let (service, database_path, playlist_id, entries) =
            service_with_two_track_playlist("playlist-remove-entry");
        load_two_track_playlist(&service, playlist_id, entries);
        service.save_resume_state().unwrap();
        let mut events = service.library_events.subscribe();

        let playlist = service
            .remove_playlist_entry(Request::new(RemovePlaylistEntryRequest {
                entry_id: entries[0] as u64,
            }))
            .await
            .expect("remove should work")
            .into_inner();

        assert_eq!(playlist.id, playlist_id as u64);
        assert_eq!(playlist.name, "Hörbuch");
        assert_eq!(playlist.entries.len(), 1);
        assert_eq!(playlist.entries[0].id, entries[1] as u64);
        assert_eq!(playlist.entries[0].position, 0);
        let event = events.try_recv().expect("the removal is announced");
        assert_eq!(event.event, LibraryEventType::PlaylistEntryRemoved as i32);
        assert_eq!(event.playlist_id, playlist_id as u64);
        assert_eq!(service.player.playlist_entry_id(), Some(entries[1]));
        assert_eq!(service.player.state(), "paused");
        let last = database::Database::open(&database_path)
            .unwrap()
            .load_resume_state()
            .unwrap()
            .unwrap();
        assert_eq!(last.playlist_entry_id, Some(entries[1]));

        let unknown = service
            .remove_playlist_entry(Request::new(RemovePlaylistEntryRequest {
                entry_id: entries[0] as u64,
            }))
            .await
            .expect_err("already removed");
        assert_eq!(unknown.code(), tonic::Code::NotFound);
        let _ = std::fs::remove_file(database_path);
    }

    // #355: removing the last entry of the loaded playlist kept its id in the
    // player and so in the resume state. The next start then failed with
    // "playlist has no playable entries" and systemd restarted the backend
    // for good.
    #[tokio::test]
    async fn emptying_the_loaded_playlist_leaves_nothing_to_restore() {
        let (service, database_path, playlist_id, entries) =
            service_with_two_track_playlist("playlist-emptied");
        load_two_track_playlist(&service, playlist_id, entries);

        for entry in entries {
            service
                .remove_playlist_entry(Request::new(RemovePlaylistEntryRequest {
                    entry_id: entry as u64,
                }))
                .await
                .expect("remove should work");
        }

        assert_eq!(service.player.state(), "stopped");
        assert_eq!(service.player.playlist_id(), None);
        service
            .save_resume_state()
            .expect("resume state should save");
        let last = database::Database::open(&database_path)
            .unwrap()
            .load_resume_state()
            .unwrap()
            .unwrap();
        assert_eq!(last.playlist_id, None);
        let restarted = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        restarted
            .restore_resume_state()
            .expect("an emptied playlist must not fail the start");
        assert_eq!(restarted.player.media_path(), "");
        let _ = std::fs::remove_file(database_path);
    }

    // #355: whatever makes the restore fail (a playlist emptied before the
    // fix above, a track that cannot start with auto-play), the backend
    // starts with what it has instead of ending run() in a restart loop.
    #[test]
    fn a_resume_state_that_cannot_be_restored_does_not_stop_the_start() {
        let (service, database_path, playlist_id, entries) =
            service_with_two_track_playlist("restore-fails");
        load_two_track_playlist(&service, playlist_id, entries);
        service
            .save_resume_state()
            .expect("resume state should save");
        let database = database::Database::open(&database_path).unwrap();
        for entry in entries {
            database.remove_playlist_entry(entry).unwrap();
        }
        drop(database);
        let restarted = || {
            MediaServiceImpl::with_player(
                MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
                database_path.clone(),
                Vec::new(),
                Vec::new(),
                "restore_paused".to_string(),
                PathBuf::from("/tmp/carnine-covers"),
            )
        };
        assert!(
            restarted().restore_resume_state().is_err(),
            "the restore itself still reports the problem"
        );

        let started = restarted();
        assert!(!started.restore_resume_state_at_start());
        assert_eq!(started.player.state(), "stopped");
        assert_eq!(started.player.media_path(), "");
        let _ = std::fs::remove_file(database_path);
    }

    struct FailingAudioEngine;

    impl AudioEngine for FailingAudioEngine {
        fn start(&self, _input_path: &str) -> Result<Box<dyn Playback>> {
            anyhow::bail!("no audio output available")
        }
    }

    // #355, way 3: with auto-play a track that cannot start at boot (no audio
    // output yet, file gone) was fatal. The playlist stays loaded, paused, so
    // a touch on play tries again.
    #[test]
    fn auto_play_that_cannot_start_leaves_the_playlist_paused() {
        let (service, database_path, playlist_id, entries) =
            service_with_two_track_playlist("auto-play-fails");
        load_two_track_playlist(&service, playlist_id, entries);
        service
            .save_resume_state()
            .expect("resume state should save");
        let started = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FailingAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "auto-play".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );

        assert!(!started.restore_resume_state_at_start());
        assert_ne!(started.player.state(), "playing");
        assert_eq!(started.player.playlist_id(), Some(playlist_id));
        assert_eq!(started.player.media_path(), "/music/chapter-0.mp3");
        let _ = std::fs::remove_file(database_path);
    }

    /// A real file for `play`, which refuses paths that do not exist.
    fn loose_track(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("carnine-{name}-{}.mp3", std::process::id()));
        std::fs::write(&path, b"").expect("loose track should be writable");
        path
    }

    // #68: a track tapped in the search played as a queue of one and wiped
    // the playlist's place - an audiobook started over from chapter one.
    #[tokio::test]
    async fn a_loose_track_keeps_the_place_of_the_playlist() {
        let (service, database_path, playlist_id, entries) =
            service_with_two_track_playlist("loose-keeps-place");
        let loose = loose_track("loose-keeps-place");
        service
            .player
            .play_playlist(
                playlist_id,
                vec![
                    (entries[0], "/music/chapter-0.mp3".to_string()),
                    (entries[1], "/music/chapter-1.mp3".to_string()),
                ],
                Some(entries[1]),
                123_000,
                "restore_paused",
            )
            .expect("playlist should load");
        // What the UI sends for a track from the search: stop, then play.
        MediaService::stop(&service, Request::new(Empty {}))
            .await
            .expect("stop should succeed");
        MediaService::play(
            &service,
            Request::new(crate::carnine::PlayRequest {
                media_path: loose.to_string_lossy().into_owned(),
            }),
        )
        .await
        .expect("the loose track should play");
        service
            .save_resume_state()
            .expect("resume state should save");

        MediaService::play_playlist(
            &service,
            Request::new(crate::carnine::PlayPlaylistRequest {
                playlist_id: playlist_id as u64,
            }),
        )
        .await
        .expect("the playlist should start again");

        assert_eq!(service.player.playlist_entry_id(), Some(entries[1]));
        assert_eq!(service.player.position_ms(), 123_000);
        let _ = std::fs::remove_file(loose);
        let _ = std::fs::remove_file(database_path);
    }

    #[test]
    fn a_loose_track_comes_back_after_a_restart() {
        let (service, database_path, _, _) = service_with_two_track_playlist("loose-restart");
        let loose = loose_track("loose-restart");
        let loose_path = loose.to_string_lossy().into_owned();
        service
            .player
            .restore_path(&loose_path, 42_000, "restore_paused")
            .expect("the loose track should load");
        service
            .save_resume_state()
            .expect("resume state should save");

        let restarted = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        restarted
            .restore_resume_state()
            .expect("resume state should restore");

        assert_eq!(restarted.player.media_path(), loose_path);
        assert_eq!(restarted.player.position_ms(), 42_000);
        assert_eq!(restarted.player.state(), "paused");
        assert_eq!(restarted.player.playlist_id(), None);

        // A file gone by the next start is left out, the start goes on.
        std::fs::remove_file(&loose).expect("loose track should be removable");
        let without_file = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        without_file
            .restore_resume_state()
            .expect("a missing track must not fail the start");
        assert_eq!(without_file.player.media_path(), "");
        let _ = std::fs::remove_file(database_path);
    }

    #[test]
    fn a_queue_entry_from_a_stale_list_is_refused() {
        assert!(
            super::check_queue_playlist(0, None).is_ok(),
            "0 skips the check"
        );
        assert!(super::check_queue_playlist(7, Some(7)).is_ok());
        let loose = super::check_queue_playlist(6, None).expect_err("a loose track plays");
        assert_eq!(loose.code(), tonic::Code::FailedPrecondition);
        let other = super::check_queue_playlist(6, Some(7)).expect_err("another playlist plays");
        assert_eq!(other.code(), tonic::Code::FailedPrecondition);
    }

    // Seen on carnine-pc: the shutdown saves, stops the player and saves
    // again once the server is down - and stop() drops the current path, so
    // the second save lost the loose track.
    #[test]
    fn a_loose_track_survives_the_order_of_the_shutdown() {
        let (service, database_path, _, _) = service_with_two_track_playlist("loose-shutdown");
        let loose = loose_track("loose-shutdown");
        let loose_path = loose.to_string_lossy().into_owned();
        service
            .player
            .restore_path(&loose_path, 4_053, "restore_paused")
            .expect("the loose track should load");

        service
            .save_resume_state()
            .expect("resume state should save");
        service.player.shutdown().expect("player should stop");
        service
            .save_resume_state()
            .expect("resume state should save");

        let restarted = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        restarted
            .restore_resume_state()
            .expect("resume state should restore");
        assert_eq!(restarted.player.media_path(), loose_path);
        assert_eq!(restarted.player.position_ms(), 4_053);
        let _ = std::fs::remove_file(loose);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn a_track_change_saves_the_resume_state() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-resume-saver-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should save");
        let playlist_id = database
            .create_playlist("Saver")
            .expect("playlist should be created");
        let mut entries = Vec::new();
        for name in ["first", "second"] {
            let path = format!("/music/{name}.mp3");
            let media_id = database
                .upsert_media(&database::MediaRecord {
                    id: 0,
                    source_id,
                    path: path.clone(),
                    title: name.to_string(),
                    artist: "Artist".to_string(),
                    duration_ms: 100_000,
                    status: "AVAILABLE".to_string(),
                    cover_path: None,
                })
                .expect("media should save");
            let entry_id = database
                .add_playlist_entry(playlist_id, media_id)
                .expect("entry should save");
            entries.push((entry_id, path));
        }
        drop(database);
        let service = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        service
            .player
            .play_playlist(
                playlist_id as i64,
                entries.clone(),
                Some(entries[0].0),
                90_000,
                "auto-play",
            )
            .expect("playlist should start");
        service.spawn_resume_saver();

        service
            .player
            .execute("queue-entry", "1")
            .expect("second track should start");

        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        let saved = loop {
            let state = database::Database::open(&database_path)
                .expect("database should open")
                .load_resume_state()
                .expect("resume state should load");
            if let Some(state) = state.filter(|state| state.playlist_entry_id == Some(entries[1].0))
            {
                break state;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the track change was never saved"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        };
        assert!(saved.position_ms < 1_000, "{} ms", saved.position_ms);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn changing_repeat_or_shuffle_is_saved_without_a_stop() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-repeat-saved-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service_at = |path: &PathBuf| {
            MediaServiceImpl::with_player(
                MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
                path.clone(),
                Vec::new(),
                Vec::new(),
                "restore_paused".to_string(),
                PathBuf::from("/tmp/carnine-covers"),
            )
        };
        let service = service_at(&database_path);
        service
            .set_repeat_mode(Request::new(SetRepeatModeRequest {
                mode: RepeatMode::RepeatQueue as i32,
            }))
            .await
            .expect("repeat mode should be set");
        service
            .set_shuffle_mode(Request::new(SetShuffleModeRequest { enabled: true }))
            .await
            .expect("shuffle mode should be set");

        // No stop and no SIGTERM, as when the car's power goes.
        let restored = service_at(&database_path);
        restored
            .restore_resume_state()
            .expect("resume state should restore");
        assert_eq!(restored.player.repeat_mode(), RepeatMode::RepeatQueue);
        assert!(restored.player.shuffle_enabled());
        let _ = std::fs::remove_file(database_path);
    }

    fn playlist_test_service(database_path: PathBuf, cover_cache_dir: PathBuf) -> MediaServiceImpl {
        MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path,
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            cover_cache_dir,
        )
    }

    /// The event that offers a USB volume is broadcast once, while the service
    /// starts. On the Pi the UI comes up seconds later - it must still be
    /// offered the import, or the banner never appears.
    #[tokio::test]
    async fn a_volume_found_before_a_client_connects_is_still_offered() {
        let directory =
            std::env::temp_dir().join(format!("carnine-pending-volume-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("source directory should be creatable");
        std::fs::write(directory.join("track.mp3"), b"not really audio")
            .expect("source file should be writable");
        let service = playlist_test_service(
            directory.join("library.sqlite3"),
            PathBuf::from("/tmp/carnine-covers"),
        );

        service
            .discover_music_volume("MUSIK".to_string(), directory.clone())
            .expect("discovery should succeed");

        // Only now does the client turn up.
        let mut events = service
            .stream_library_events(Request::new(Empty {}))
            .await
            .expect("library events should open")
            .into_inner();
        // Bounded on purpose: without the replay this stream simply stays
        // silent, and an unbounded await would hang the whole suite instead
        // of reporting the regression.
        let event = tokio::time::timeout(Duration::from_secs(5), events.next())
            .await
            .expect("a client connecting after the volume was found got nothing at all")
            .expect("the pending volume should be replayed")
            .expect("the replayed event should not be an error");

        assert_eq!(event.event, LibraryEventType::LibraryMusicFound as i32);
        assert_eq!(event.source_path, directory.display().to_string());
        assert_eq!(event.matching_files, 1);

        let _ = std::fs::remove_dir_all(&directory);
    }

    #[tokio::test]
    async fn a_volume_that_disappeared_is_no_longer_offered() {
        let directory =
            std::env::temp_dir().join(format!("carnine-vanished-volume-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("source directory should be creatable");
        std::fs::write(directory.join("track.mp3"), b"not really audio")
            .expect("source file should be writable");
        let service = playlist_test_service(
            directory.join("library.sqlite3"),
            PathBuf::from("/tmp/carnine-covers"),
        );
        service
            .discover_music_volume("MUSIK".to_string(), directory.clone())
            .expect("discovery should succeed");

        let mut events = service.library_events.subscribe();

        // The stick is out.
        service.music_volume_gone(&directory);

        assert!(
            service.take_pending_music_volume().is_none(),
            "an offer for a volume that is gone must not survive"
        );
        let event = events
            .try_recv()
            .expect("clients should hear the volume is gone");
        assert_eq!(event.event, LibraryEventType::LibraryMusicGone as i32);
        assert_eq!(event.source_path, directory.display().to_string());

        let _ = std::fs::remove_dir_all(&directory);
    }

    #[tokio::test]
    async fn another_volume_going_leaves_the_offer_alone() {
        let directory =
            std::env::temp_dir().join(format!("carnine-kept-volume-{}", std::process::id()));
        std::fs::create_dir_all(&directory).expect("source directory should be creatable");
        std::fs::write(directory.join("track.mp3"), b"not really audio")
            .expect("source file should be writable");
        let service = playlist_test_service(
            directory.join("library.sqlite3"),
            PathBuf::from("/tmp/carnine-covers"),
        );
        service
            .discover_music_volume("MUSIK".to_string(), directory.clone())
            .expect("discovery should succeed");

        service.music_volume_gone(std::path::Path::new("/media/carnine/OTHER"));

        assert!(
            service.take_pending_music_volume().is_some(),
            "the offered volume is still mounted, so the offer has to stand"
        );

        let _ = std::fs::remove_dir_all(&directory);
    }

    #[tokio::test]
    async fn seek_moves_the_track_and_saves_the_position_at_once() {
        let database_path =
            std::env::temp_dir().join(format!("carnine-seek-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&database_path);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let status = service
            .seek(Request::new(SeekRequest { delta_ms: 30_000 }))
            .await
            .expect_err("nothing is loaded");
        assert_eq!(status.code(), tonic::Code::FailedPrecondition);

        // A loose file: the resume state refers to playlists by foreign key,
        // and this database has none.
        let track = std::env::temp_dir().join(format!("carnine-seek-{}.mp3", std::process::id()));
        std::fs::write(&track, b"not really audio").expect("track should be writable");
        service
            .player
            .execute("play", &track.to_string_lossy())
            .expect("the file should start");
        // Paused, so the position stands still while the test reads it back.
        service
            .player
            .execute("pause", "")
            .expect("the file should pause");
        // Under a loaded test run, play and pause can lie seconds apart.
        let paused_at = service.player.position_ms();
        service
            .seek(Request::new(SeekRequest { delta_ms: 10_000 }))
            .await
            .expect("seek should work");
        let response = service
            .seek(Request::new(SeekRequest { delta_ms: 30_000 }))
            .await
            .expect("seek should work")
            .into_inner();

        assert!(response.success);
        let state = service
            .get_player_state(Request::new(Empty {}))
            .await
            .expect("player state should load")
            .into_inner();
        assert_eq!(state.position_ms, paused_at + 40_000);
        let saved = database::Database::open(&database_path)
            .expect("database should open")
            .load_resume_state()
            .expect("resume state should load")
            .expect("the seek saved a resume state");
        assert_eq!(
            saved.position_ms,
            paused_at + 40_000,
            "saved without waiting for a stop"
        );

        let _ = std::fs::remove_file(&database_path);
        let _ = std::fs::remove_file(&track);
    }

    #[tokio::test]
    async fn set_repeat_mode_updates_player_state() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-repeat-mode-{}.sqlite3",
            std::process::id()
        ));
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let response = service
            .set_repeat_mode(Request::new(SetRepeatModeRequest {
                mode: RepeatMode::RepeatQueue as i32,
            }))
            .await
            .expect("repeat mode should be accepted")
            .into_inner();
        assert!(response.success);

        let state = service
            .get_player_state(Request::new(Empty {}))
            .await
            .expect("player state should load")
            .into_inner();
        assert_eq!(state.repeat_mode(), RepeatMode::RepeatQueue);
    }

    /// Collects what `tracing` writes while the returned guard lives, on this
    /// thread only, so a test can check a journal line.
    fn capture_logs() -> (
        Arc<std::sync::Mutex<Vec<u8>>>,
        tracing::subscriber::DefaultGuard,
    ) {
        struct Captured(Arc<std::sync::Mutex<Vec<u8>>>);
        impl std::io::Write for Captured {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let buffer = Arc::new(std::sync::Mutex::new(Vec::new()));
        let writer = Arc::clone(&buffer);
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || Captured(Arc::clone(&writer)))
            .finish();
        (buffer, tracing::subscriber::set_default(subscriber))
    }

    fn logged(buffer: &Arc<std::sync::Mutex<Vec<u8>>>) -> String {
        String::from_utf8_lossy(&buffer.lock().unwrap()).into_owned()
    }

    // 14.10. on jeep-pi one track played 96 times in a row: "repeat track"
    // was on, and nothing in the journal said so or when it changed.
    #[tokio::test]
    async fn setting_repeat_and_shuffle_writes_the_new_value_to_the_journal() {
        let database_path =
            std::env::temp_dir().join(format!("carnine-mode-log-{}.sqlite3", std::process::id()));
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));
        let (buffer, _guard) = capture_logs();

        service
            .set_repeat_mode(Request::new(SetRepeatModeRequest {
                mode: RepeatMode::RepeatTrack as i32,
            }))
            .await
            .expect("repeat mode should be accepted");
        service
            .set_shuffle_mode(Request::new(SetShuffleModeRequest { enabled: true }))
            .await
            .expect("shuffle mode should be accepted");

        let journal = logged(&buffer);
        assert!(
            journal.contains("repeat mode set mode=\"REPEAT_TRACK\""),
            "{journal}"
        );
        assert!(
            journal.contains("shuffle mode set enabled=true"),
            "{journal}"
        );
        let _ = std::fs::remove_file(&database_path);
    }

    #[test]
    fn the_restored_repeat_and_shuffle_modes_are_in_the_journal() {
        let (service, database_path, _, _) = service_with_two_track_playlist("mode-restore-log");
        service.player.set_repeat_mode(RepeatMode::RepeatTrack);
        service.player.set_shuffle_mode(true);
        service
            .save_resume_state()
            .expect("resume state should save");

        let restarted = MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            database_path.clone(),
            Vec::new(),
            Vec::new(),
            "restore_paused".to_string(),
            PathBuf::from("/tmp/carnine-covers"),
        );
        let (buffer, _guard) = capture_logs();
        restarted
            .restore_resume_state()
            .expect("resume state should restore");

        let journal = logged(&buffer);
        assert!(
            journal
                .contains("playback modes restored repeat_mode=REPEAT_TRACK shuffle_enabled=true"),
            "{journal}"
        );
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn set_shuffle_mode_updates_player_state() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-shuffle-mode-{}.sqlite3",
            std::process::id()
        ));
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let response = service
            .set_shuffle_mode(Request::new(SetShuffleModeRequest { enabled: true }))
            .await
            .expect("shuffle mode should be accepted")
            .into_inner();
        assert!(response.success);

        let state = service
            .get_player_state(Request::new(Empty {}))
            .await
            .expect("player state should load")
            .into_inner();
        assert!(state.shuffle_enabled);
    }

    #[tokio::test]
    async fn create_playlist_returns_new_playlist_without_entries_or_cover() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-create-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let playlist = service
            .create_playlist(Request::new(CreatePlaylistRequest {
                name: "Favorites".to_string(),
            }))
            .await
            .expect("playlist should be created")
            .into_inner();

        assert_eq!(playlist.name, "Favorites");
        assert!(playlist.entries.is_empty());
        assert!(!playlist.has_cover_art);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn create_playlist_emits_playlist_created_event() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-create-event-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));
        let mut events = service.library_events.subscribe();

        let playlist = service
            .create_playlist(Request::new(CreatePlaylistRequest {
                name: "Favorites".to_string(),
            }))
            .await
            .expect("playlist should be created")
            .into_inner();

        let event = events
            .try_recv()
            .expect("a playlist_created event should have been broadcast");
        assert_eq!(event.event, LibraryEventType::PlaylistCreated as i32);
        assert_eq!(event.playlist_id, playlist.id);
        assert_eq!(event.playlist_name, "Favorites");
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn create_playlist_rejects_empty_name() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-empty-name-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let status = service
            .create_playlist(Request::new(CreatePlaylistRequest {
                name: "  ".to_string(),
            }))
            .await
            .expect_err("empty playlist name should be rejected");

        assert_eq!(status.code(), tonic::Code::InvalidArgument);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn create_playlist_rejects_duplicate_name() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-duplicate-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));
        service
            .create_playlist(Request::new(CreatePlaylistRequest {
                name: "Favorites".to_string(),
            }))
            .await
            .expect("first playlist should be created");

        let status = service
            .create_playlist(Request::new(CreatePlaylistRequest {
                name: "Favorites".to_string(),
            }))
            .await
            .expect_err("duplicate playlist name should be rejected");

        assert_eq!(status.code(), tonic::Code::AlreadyExists);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn list_playlists_returns_created_playlists_in_stable_order() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-list-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));
        service
            .create_playlist(Request::new(CreatePlaylistRequest {
                name: "zeta".to_string(),
            }))
            .await
            .expect("first playlist should be created");
        service
            .create_playlist(Request::new(CreatePlaylistRequest {
                name: "Alpha".to_string(),
            }))
            .await
            .expect("second playlist should be created");

        let response = service
            .list_playlists(Request::new(Empty {}))
            .await
            .expect("playlists should be listed")
            .into_inner();

        assert_eq!(
            response
                .playlists
                .iter()
                .map(|playlist| playlist.name.as_str())
                .collect::<Vec<_>>(),
            ["Alpha", "zeta"]
        );
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn add_playlist_entry_returns_created_entry() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-add-entry-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should be stored");
        let media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/song.mp3".to_string(),
                title: "Song".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 1000,
                status: "AVAILABLE".to_string(),
                cover_path: None,
            })
            .expect("media should be stored");
        drop(database);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));
        let playlist = service
            .create_playlist(Request::new(CreatePlaylistRequest {
                name: "Favorites".to_string(),
            }))
            .await
            .expect("playlist should be created")
            .into_inner();

        let entry = service
            .add_playlist_entry(Request::new(AddPlaylistEntryRequest {
                playlist_id: playlist.id,
                media_id: media_id as u64,
            }))
            .await
            .expect("playlist entry should be added")
            .into_inner();

        assert_eq!(entry.playlist_id, playlist.id);
        assert_eq!(entry.media_id, media_id as u64);
        assert_eq!(entry.position, 0);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn add_playlist_entry_emits_playlist_entry_added_event() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-add-entry-event-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should be stored");
        let media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/song.mp3".to_string(),
                title: "Song".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 1000,
                status: "AVAILABLE".to_string(),
                cover_path: None,
            })
            .expect("media should be stored");
        drop(database);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));
        let playlist = service
            .create_playlist(Request::new(CreatePlaylistRequest {
                name: "Favorites".to_string(),
            }))
            .await
            .expect("playlist should be created")
            .into_inner();
        let mut events = service.library_events.subscribe();

        service
            .add_playlist_entry(Request::new(AddPlaylistEntryRequest {
                playlist_id: playlist.id,
                media_id: media_id as u64,
            }))
            .await
            .expect("playlist entry should be added");

        let event = events
            .try_recv()
            .expect("a playlist_entry_added event should have been broadcast");
        assert_eq!(event.event, LibraryEventType::PlaylistEntryAdded as i32);
        assert_eq!(event.playlist_id, playlist.id);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn add_playlist_entry_rejects_unknown_playlist() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-add-entry-unknown-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let status = service
            .add_playlist_entry(Request::new(AddPlaylistEntryRequest {
                playlist_id: 999,
                media_id: 1,
            }))
            .await
            .expect_err("unknown playlist should be rejected");

        assert_eq!(status.code(), tonic::Code::InvalidArgument);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn get_playlist_rejects_unknown_id() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-get-unknown-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let status = service
            .get_playlist(Request::new(GetPlaylistRequest { playlist_id: 999 }))
            .await
            .expect_err("unknown playlist id should be rejected");

        assert_eq!(status.code(), tonic::Code::NotFound);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn get_playlist_reports_has_cover_art_true_when_a_track_has_cover() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-cover-true-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should be stored");
        let media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/song.mp3".to_string(),
                title: "Song".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 1000,
                status: "AVAILABLE".to_string(),
                cover_path: Some("abc123.jpg".to_string()),
            })
            .expect("media should be stored");
        let playlist_id = database
            .create_playlist("Favorites")
            .expect("playlist should be created");
        database
            .add_playlist_entry(playlist_id, media_id)
            .expect("entry should be added");
        drop(database);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let playlist = service
            .get_playlist(Request::new(GetPlaylistRequest {
                playlist_id: playlist_id as u64,
            }))
            .await
            .expect("playlist should be found")
            .into_inner();

        assert_eq!(playlist.entries.len(), 1);
        assert!(playlist.has_cover_art);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn get_playlist_reports_has_cover_art_false_when_no_track_has_cover() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-playlist-cover-false-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should be stored");
        let media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/song.mp3".to_string(),
                title: "Song".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 1000,
                status: "AVAILABLE".to_string(),
                cover_path: None,
            })
            .expect("media should be stored");
        let playlist_id = database
            .create_playlist("Favorites")
            .expect("playlist should be created");
        database
            .add_playlist_entry(playlist_id, media_id)
            .expect("entry should be added");
        drop(database);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let playlist = service
            .get_playlist(Request::new(GetPlaylistRequest {
                playlist_id: playlist_id as u64,
            }))
            .await
            .expect("playlist should be found")
            .into_inner();

        assert!(!playlist.has_cover_art);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn get_cover_art_returns_bytes_and_mime_type_for_media_with_cover() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-cover-art-media-{}.sqlite3",
            std::process::id()
        ));
        let cover_cache_dir = std::env::temp_dir().join(format!(
            "carnine-cover-art-media-cache-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        std::fs::create_dir_all(&cover_cache_dir).expect("cover cache dir should be created");
        std::fs::write(cover_cache_dir.join("abc123.jpg"), b"fake-jpeg-bytes")
            .expect("fixture cover file should be written");
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should be stored");
        let media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/song.mp3".to_string(),
                title: "Song".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 1000,
                status: "AVAILABLE".to_string(),
                cover_path: Some("abc123.jpg".to_string()),
            })
            .expect("media should be stored");
        drop(database);
        let service = playlist_test_service(database_path.clone(), cover_cache_dir.clone());

        let response = service
            .get_cover_art(Request::new(GetCoverArtRequest {
                target: Some(CoverArtTarget::MediaId(media_id as u64)),
            }))
            .await
            .expect("cover art should be returned")
            .into_inner();

        assert_eq!(response.data, b"fake-jpeg-bytes");
        assert_eq!(response.mime_type, "image/jpeg");
        let _ = std::fs::remove_file(database_path);
        let _ = std::fs::remove_dir_all(cover_cache_dir);
    }

    #[tokio::test]
    async fn get_cover_art_infers_png_mime_type_from_extension() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-cover-art-png-{}.sqlite3",
            std::process::id()
        ));
        let cover_cache_dir = std::env::temp_dir().join(format!(
            "carnine-cover-art-png-cache-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        std::fs::create_dir_all(&cover_cache_dir).expect("cover cache dir should be created");
        std::fs::write(cover_cache_dir.join("abc123.png"), b"fake-png-bytes")
            .expect("fixture cover file should be written");
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should be stored");
        let media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/song.mp3".to_string(),
                title: "Song".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 1000,
                status: "AVAILABLE".to_string(),
                cover_path: Some("abc123.png".to_string()),
            })
            .expect("media should be stored");
        drop(database);
        let service = playlist_test_service(database_path.clone(), cover_cache_dir.clone());

        let response = service
            .get_cover_art(Request::new(GetCoverArtRequest {
                target: Some(CoverArtTarget::MediaId(media_id as u64)),
            }))
            .await
            .expect("cover art should be returned")
            .into_inner();

        assert_eq!(response.mime_type, "image/png");
        let _ = std::fs::remove_file(database_path);
        let _ = std::fs::remove_dir_all(cover_cache_dir);
    }

    #[tokio::test]
    async fn get_cover_art_returns_not_found_for_media_without_cover() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-cover-art-missing-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should be stored");
        let media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/song.mp3".to_string(),
                title: "Song".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 1000,
                status: "AVAILABLE".to_string(),
                cover_path: None,
            })
            .expect("media should be stored");
        drop(database);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let status = service
            .get_cover_art(Request::new(GetCoverArtRequest {
                target: Some(CoverArtTarget::MediaId(media_id as u64)),
            }))
            .await
            .expect_err("missing cover art should be reported as not found");

        assert_eq!(status.code(), tonic::Code::NotFound);
        let _ = std::fs::remove_file(database_path);
    }

    #[tokio::test]
    async fn get_cover_art_returns_bytes_for_playlist_via_first_covered_track() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-cover-art-playlist-{}.sqlite3",
            std::process::id()
        ));
        let cover_cache_dir = std::env::temp_dir().join(format!(
            "carnine-cover-art-playlist-cache-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        std::fs::create_dir_all(&cover_cache_dir).expect("cover cache dir should be created");
        std::fs::write(cover_cache_dir.join("cover.jpg"), b"fake-jpeg-bytes")
            .expect("fixture cover file should be written");
        let database = database::Database::open(&database_path).expect("database should open");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should be stored");
        let uncovered_media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/uncovered.mp3".to_string(),
                title: "Uncovered".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 1000,
                status: "AVAILABLE".to_string(),
                cover_path: None,
            })
            .expect("uncovered media should be stored");
        let covered_media_id = database
            .upsert_media(&database::MediaRecord {
                id: 0,
                source_id,
                path: "/music/covered.mp3".to_string(),
                title: "Covered".to_string(),
                artist: "Artist".to_string(),
                duration_ms: 1000,
                status: "AVAILABLE".to_string(),
                cover_path: Some("cover.jpg".to_string()),
            })
            .expect("covered media should be stored");
        let playlist_id = database
            .create_playlist("Favorites")
            .expect("playlist should be created");
        database
            .add_playlist_entry(playlist_id, uncovered_media_id)
            .expect("first entry should be added");
        database
            .add_playlist_entry(playlist_id, covered_media_id)
            .expect("second entry should be added");
        drop(database);
        let service = playlist_test_service(database_path.clone(), cover_cache_dir.clone());

        let response = service
            .get_cover_art(Request::new(GetCoverArtRequest {
                target: Some(CoverArtTarget::PlaylistId(playlist_id as u64)),
            }))
            .await
            .expect("playlist cover art should be returned")
            .into_inner();

        assert_eq!(response.data, b"fake-jpeg-bytes");
        assert_eq!(response.mime_type, "image/jpeg");
        let _ = std::fs::remove_file(database_path);
        let _ = std::fs::remove_dir_all(cover_cache_dir);
    }

    #[tokio::test]
    async fn get_cover_art_rejects_missing_target() {
        let database_path = std::env::temp_dir().join(format!(
            "carnine-cover-art-no-target-{}.sqlite3",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&database_path);
        let service =
            playlist_test_service(database_path.clone(), PathBuf::from("/tmp/carnine-covers"));

        let status = service
            .get_cover_art(Request::new(GetCoverArtRequest { target: None }))
            .await
            .expect_err("missing target should be rejected");

        assert_eq!(status.code(), tonic::Code::InvalidArgument);
        let _ = std::fs::remove_file(database_path);
    }

    /// A folder of its own below the temp directory, gone again when the
    /// test ends, also when it fails.
    struct TestFolder(PathBuf);

    impl TestFolder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("carnine-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("test folder should be creatable");
            Self(path)
        }

        fn write(&self, relative: &str, contents: &str) -> PathBuf {
            let path = self.0.join(relative);
            std::fs::create_dir_all(path.parent().expect("a file has a folder"))
                .expect("folder should be creatable");
            std::fs::write(&path, contents).expect("file should be writable");
            path
        }
    }

    impl Drop for TestFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn import_test_service(folder: &TestFolder, media_folders: Vec<PathBuf>) -> MediaServiceImpl {
        MediaServiceImpl::with_player(
            MediaPlayer::with_engine(Box::new(FakeAudioEngine)),
            folder.0.join("library.sqlite3"),
            media_folders,
            Vec::new(),
            "restore_paused".to_string(),
            folder.0.join("covers"),
        )
    }

    /// Only a volume the system mounted below /media may be imported; a
    /// relative path, another folder or a name that merely starts with
    /// "/media" is refused before anything is copied.
    #[test]
    fn an_import_only_takes_a_mounted_path_below_media() {
        let folder = TestFolder::new("import-path");
        let target = folder.0.join("music");
        let service = import_test_service(&folder, vec![target.clone()]);

        for source in ["media/MUSIK", "/home/pi/MUSIK", "/mediathek/MUSIK"] {
            let error = service
                .import_music_volume(PathBuf::from(source))
                .expect_err("a source outside /media should be refused");
            assert!(
                error.to_string().contains("below /media"),
                "{source}: unexpected error {error}"
            );
        }
        assert!(!target.exists(), "nothing should have been copied");
    }

    #[test]
    fn an_import_needs_an_internal_media_folder() {
        let folder = TestFolder::new("import-no-target");
        let service = import_test_service(&folder, Vec::new());

        let error = service
            .import_music_volume(PathBuf::from("/media/carnine/MUSIK"))
            .expect_err("without a media folder there is nowhere to copy to");

        assert!(
            error.to_string().contains("no internal media folder"),
            "unexpected error {error}"
        );
    }

    /// The MP3 files keep their folders below the first media folder, other
    /// files stay behind, and each folder's cover comes along once - an
    /// existing cover in the target is kept. The events count every file,
    /// and the offer of the volume is gone afterwards.
    #[test]
    fn an_import_copies_the_tracks_with_their_folders_and_covers() {
        let folder = TestFolder::new("import-copy");
        let source = folder.0.join("stick");
        let target = folder.0.join("music");
        folder.write("stick/Band/Erstes/01.mp3", "track 1");
        folder.write("stick/Band/Erstes/02.MP3", "track 2");
        folder.write("stick/Band/Erstes/cover.jpg", "cover of the first");
        folder.write("stick/Band/Zweites/01.mp3", "track 3");
        folder.write("stick/Band/Zweites/folder.jpg", "cover of the second");
        folder.write("stick/einzeln.mp3", "track 4");
        folder.write("stick/notizen.txt", "not music");
        folder.write("music/Band/Zweites/folder.jpg", "cover already there");
        let service = import_test_service(&folder, vec![target.clone()]);
        service
            .discover_music_volume("MUSIK".to_string(), source.clone())
            .expect("discovery should succeed");
        assert!(service.take_pending_music_volume().is_some());

        let events = service
            .copy_music_volume(source.clone())
            .expect("import should succeed");

        let read = |relative: &str| {
            std::fs::read_to_string(target.join(relative))
                .unwrap_or_else(|error| panic!("{relative} should have been copied: {error}"))
        };
        assert_eq!(read("Band/Erstes/01.mp3"), "track 1");
        assert_eq!(read("Band/Erstes/02.MP3"), "track 2");
        assert_eq!(read("Band/Zweites/01.mp3"), "track 3");
        assert_eq!(read("einzeln.mp3"), "track 4");
        assert_eq!(read("Band/Erstes/cover.jpg"), "cover of the first");
        assert_eq!(read("Band/Zweites/folder.jpg"), "cover already there");
        assert!(!target.join("notizen.txt").exists());

        let source_text = source.display().to_string();
        let scan_id = events[0].scan_id;
        assert!(events.iter().all(|event| event.scan_id == scan_id));
        assert!(events.iter().all(|event| event.source_path == source_text));
        assert_eq!(
            events.len(),
            6,
            "started, four files, completed: {events:?}"
        );
        assert_eq!(
            events[0].event,
            LibraryEventType::LibraryImportStarted as i32
        );
        assert_eq!(events[0].matching_files, 4);
        let mut copied = Vec::new();
        for (index, event) in events[1..5].iter().enumerate() {
            assert_eq!(event.event, LibraryEventType::LibraryImportProgress as i32);
            assert_eq!(event.processed, index as u64 + 1);
            assert_eq!(event.imported, index as u64 + 1);
            copied.push(PathBuf::from(&event.path));
        }
        copied.sort();
        assert_eq!(
            copied,
            [
                "Band/Erstes/01.mp3",
                "Band/Erstes/02.MP3",
                "Band/Zweites/01.mp3",
                "einzeln.mp3"
            ]
            .map(|relative| target.join(relative))
        );
        let completed = &events[5];
        assert_eq!(
            completed.event,
            LibraryEventType::LibraryImportCompleted as i32
        );
        assert_eq!((completed.processed, completed.imported), (4, 4));
        assert_eq!(completed.message, "imported 4 MP3 file(s)");
        assert!(
            service.take_pending_music_volume().is_none(),
            "an imported volume must not be offered again"
        );
    }

    /// While the backend shuts down an import stops before the next file
    /// (#43); the volume stays offered, as it was not taken over.
    #[test]
    fn a_cancelled_import_copies_nothing_more() {
        let folder = TestFolder::new("import-cancel");
        let source = folder.0.join("stick");
        let target = folder.0.join("music");
        folder.write("stick/01.mp3", "track 1");
        let service = import_test_service(&folder, vec![target.clone()]);
        service
            .discover_music_volume("MUSIK".to_string(), source.clone())
            .expect("discovery should succeed");
        service.cancel_scans();

        let error = service
            .copy_music_volume(source)
            .expect_err("a cancelled import should fail");

        assert!(
            error.to_string().contains("cancelled"),
            "unexpected error {error}"
        );
        assert!(!target.join("01.mp3").exists());
        assert!(service.take_pending_music_volume().is_some());
    }

    #[tokio::test]
    async fn an_import_request_without_a_path_is_invalid() {
        let folder = TestFolder::new("import-request-empty");
        let service = import_test_service(&folder, vec![folder.0.join("music")]);

        let status = match MediaService::import_music_volume(
            &service,
            Request::new(ImportMusicVolumeRequest {
                source_path: String::new(),
            }),
        )
        .await
        {
            Ok(_) => panic!("an empty path should be refused"),
            Err(status) => status,
        };

        assert_eq!(status.code(), tonic::Code::InvalidArgument);
    }

    /// A refused import ends the request with an error and tells the other
    /// clients nothing.
    #[tokio::test]
    async fn a_refused_import_request_announces_nothing() {
        let folder = TestFolder::new("import-request-refused");
        let service = import_test_service(&folder, vec![folder.0.join("music")]);
        let mut library_events = service.library_events.subscribe();

        let status = match MediaService::import_music_volume(
            &service,
            Request::new(ImportMusicVolumeRequest {
                source_path: "/home/pi/MUSIK".to_string(),
            }),
        )
        .await
        {
            Ok(_) => panic!("a path outside /media should be refused"),
            Err(status) => status,
        };

        assert_eq!(status.code(), tonic::Code::Internal);
        assert!(status.message().contains("below /media"));
        assert!(matches!(
            library_events.try_recv(),
            Err(tokio::sync::broadcast::error::TryRecvError::Empty)
        ));
    }

    /// The search looks at titles and artists regardless of case, sorts by
    /// artist and hands every field on; a cover path becomes has_cover_art.
    #[tokio::test]
    async fn the_search_finds_titles_and_artists_with_all_fields() {
        let folder = TestFolder::new("search");
        let database_path = folder.0.join("library.sqlite3");
        let database = database::Database::open(&database_path).expect("database should open");
        // A source first that holds nothing, so source and media ids differ.
        database
            .upsert_source("/media/carnine/MUSIK", "AVAILABLE")
            .expect("source should save");
        let source_id = database
            .upsert_source("/music", "AVAILABLE")
            .expect("source should save");
        let mut ids = Vec::new();
        for (title, artist, cover_path) in [
            ("Weit weg", "Queen", Some("/covers/1.jpg")),
            ("Queen of the Night", "Mozart", None),
            ("Anderes", "Niemand", None),
        ] {
            ids.push(
                database
                    .upsert_media(&database::MediaRecord {
                        id: 0,
                        source_id,
                        path: format!("/music/{title}.mp3"),
                        title: title.to_string(),
                        artist: artist.to_string(),
                        duration_ms: 180_000,
                        status: "AVAILABLE".to_string(),
                        cover_path: cover_path.map(str::to_string),
                    })
                    .expect("media should save"),
            );
        }
        drop(database);
        let service = import_test_service(&folder, Vec::new());

        let items = service
            .search_media(Request::new(SearchMediaRequest {
                query: "  QUEEN ".to_string(),
            }))
            .await
            .expect("search should succeed")
            .into_inner()
            .items;

        assert_eq!(
            items
                .iter()
                .map(|item| item.title.as_str())
                .collect::<Vec<_>>(),
            ["Queen of the Night", "Weit weg"]
        );
        let queen = &items[1];
        assert_eq!(queen.id, ids[0] as u64);
        assert_eq!(queen.source_id, source_id as u64);
        assert_eq!(queen.path, "/music/Weit weg.mp3");
        assert_eq!(queen.artist, "Queen");
        assert_eq!(queen.duration_ms, 180_000);
        assert_eq!(queen.status, "AVAILABLE");
        assert!(queen.has_cover_art);
        assert!(!items[0].has_cover_art);
    }

    /// A playlist without playable entries - also one that does not exist -
    /// is refused as a failed precondition, and nothing starts.
    #[tokio::test]
    async fn playing_a_playlist_without_entries_is_refused() {
        let folder = TestFolder::new("empty-playlist");
        let service = import_test_service(&folder, Vec::new());

        let status = match service
            .play_playlist(Request::new(PlayPlaylistRequest { playlist_id: 42 }))
            .await
        {
            Ok(_) => panic!("an empty playlist should be refused"),
            Err(status) => status,
        };

        assert_eq!(status.code(), tonic::Code::FailedPrecondition);
        assert!(status.message().contains("no playable entries"));
        assert_eq!(service.player.playlist_id(), None);
    }
}
