//! gRPC surface of navigation (ADR-021).

use std::collections::HashMap;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use tokio_stream::wrappers::WatchStream;
use tonic::{Request, Response, Status};
use tracing::{info, warn};

use super::location_name;
use super::places::{self, PlaceRecord};
use super::position::{Fix, PositionHub, PositionState, SourceKind};
use super::track::TrackRecorder;
use super::valhalla::{RouteData, RoutingError, Valhalla};
use super::word_index::SharedWordIndex;
use crate::carnine::navigation_service_server::NavigationService;
use crate::carnine::{
    AnnounceRequest, AnnouncementPriority as ProtoPriority, ComputeRouteRequest, Empty, FixState,
    GetLocationNameRequest, GetReplayRouteRequest, Lane, LatLon, LocationName, Maneuver,
    NavigationStatus, Place, PlaceType, PositionFix, PositionSourceKind,
    PrepareAnnouncementsRequest, Route, SearchPlacesRequest, SearchPlacesResponse, ServiceVersion,
    SetTrackRecordingRequest, SetVoiceSettingsRequest, VoiceSettings,
};
use crate::media_player::AnnouncementPriority;
use crate::voice::{VoiceControl, VoiceState};

/// How long the router probe may take before it counts as unavailable. The
/// frontend asks for the status when the map page opens, so this bounds how
/// long that call can hang.
const ROUTER_PROBE_TIMEOUT: Duration = Duration::from_millis(300);

/// From this speed on (5 km/h) the course of the own fix counts as the
/// direction of travel.
const MOVING_MPS: f64 = 1.4;

/// Instruction language when the request names none.
const DEFAULT_LANGUAGE: &str = "de-DE";

/// Why ComputeRoute refuses an own destination in trade fair mode (#174).
const TRADE_FAIR_ROUTE_REFUSED: &str = "trade fair mode: the tour drives its own route, so no route to another destination; switch off trade fair mode (90-messe.toml) for that";

#[derive(Debug, Clone)]
pub struct NavigationServiceImpl {
    positions: PositionHub,
    valhalla_url: String,
    map_region: String,
    names_database: Option<PathBuf>,
    /// Words of the names database for a search with typos; empty until the
    /// index is loaded or built (#172).
    word_index: SharedWordIndex,
    valhalla: Valhalla,
    /// Valid, deduplicated points of the running replay; `None` without one.
    replay_points: Option<Arc<Vec<(f64, f64)>>>,
    /// Map-matching the whole tour takes seconds, and its answer never
    /// changes; one route per instruction language is kept.
    replay_routes: Arc<tokio::sync::Mutex<HashMap<String, Route>>>,
    next_route_id: Arc<AtomicU64>,
    tracks: TrackRecorder,
    /// Configured name of the replay tour's end; `None` asks the names
    /// database.
    replay_destination_name: Option<String>,
    demo_mode: bool,
    /// Media database that keeps the recording switch; `None` in tests.
    database: Option<PathBuf>,
    /// Spoken turn announcements; `None` leaves the calls without effect.
    voice: Option<Arc<VoiceControl>>,
    /// Set once the replay route is there; a trade fair replay waits for it
    /// at its start (`position::ReplayStart`).
    replay_route_ready: Option<tokio::sync::watch::Sender<bool>>,
}

impl NavigationServiceImpl {
    /// The latest position, for others that need it (the update refuses to
    /// install while the car moves, #148).
    pub fn subscribe_positions(
        &self,
    ) -> tokio::sync::watch::Receiver<super::position::PositionState> {
        self.positions.subscribe()
    }

    pub fn new(positions: PositionHub, valhalla_url: String, map_region: String) -> Self {
        Self {
            valhalla: Valhalla::new(&valhalla_url),
            positions,
            valhalla_url,
            map_region,
            names_database: None,
            word_index: Arc::default(),
            replay_points: None,
            replay_routes: Arc::default(),
            next_route_id: Arc::new(AtomicU64::new(1)),
            tracks: TrackRecorder::new(None, false),
            replay_destination_name: None,
            demo_mode: false,
            database: None,
            voice: None,
            replay_route_ready: None,
        }
    }

    /// Keeps routes inside the countries whose routing packages are
    /// installed in `dir` (`carnine-install-maps --package routing-<land>`).
    pub fn with_routing_packages(mut self, dir: PathBuf) -> Self {
        self.valhalla = self
            .valhalla
            .with_border(Arc::new(super::border::BorderCache::new(dir)));
        self
    }

    pub fn with_replay_route_ready(mut self, ready: tokio::sync::watch::Sender<bool>) -> Self {
        self.replay_route_ready = Some(ready);
        self
    }

    fn report_replay_route_ready(&self) {
        if let Some(ready) = &self.replay_route_ready {
            ready.send_replace(true);
        }
    }

    pub fn with_voice(mut self, voice: Arc<VoiceControl>) -> Self {
        self.voice = Some(voice);
        self
    }

    pub fn with_tracks(mut self, tracks: TrackRecorder, database: PathBuf) -> Self {
        self.tracks = tracks;
        self.database = Some(database);
        self
    }

    async fn status(&self) -> NavigationStatus {
        let state = self.positions.current();
        let tracks = self.tracks.status();
        NavigationStatus {
            routing_available: self.router_reachable().await,
            position_source: source_kind(state.source) as i32,
            fix_state: fix_state(state.fix.as_ref()) as i32,
            map_region: self.map_region.clone(),
            track_recording_available: tracks.available,
            track_recording_enabled: tracks.enabled,
            track_file: tracks
                .file
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            replay_lap: state.replay_lap,
            demo_mode: self.demo_mode,
        }
    }

    pub fn with_replay_destination(mut self, name: Option<String>, demo_mode: bool) -> Self {
        self.replay_destination_name = name
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty());
        self.demo_mode = demo_mode;
        self
    }

    /// The configured name of the tour's end, else "street, locality" there
    /// from the names database; empty when neither knows one. A lookup that
    /// fails only costs the name, never the route.
    async fn replay_destination_name(&self, end: (f64, f64)) -> String {
        if let Some(name) = &self.replay_destination_name {
            return name.clone();
        }
        let Some(database) = self.names_database.clone() else {
            return String::new();
        };
        let found =
            tokio::task::spawn_blocking(move || location_name::name_at(&database, end.0, end.1))
                .await;
        match found {
            Ok(Ok(Some(name))) => [name.street, name.locality]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", "),
            Ok(Ok(None)) => String::new(),
            Ok(Err(err)) => {
                warn!(error = %format!("{err:#}"), "replay destination name not found");
                String::new()
            }
            Err(err) => {
                warn!(error = %err, "replay destination lookup panicked");
                String::new()
            }
        }
    }

    pub fn with_replay_points(mut self, points: Option<Vec<(f64, f64)>>) -> Self {
        // A tour without a single valid position has nothing to map-match.
        self.replay_points = points.filter(|points| !points.is_empty()).map(Arc::new);
        self
    }

    /// Adds the spoken lane hints (#159) when the options have them on.
    /// Applied on the way out, so the cached replay route follows the
    /// switch at once; without a voice nothing is spoken, so nothing is added.
    fn with_lane_hints(&self, mut route: Route, language: &str) -> Route {
        if self
            .voice
            .as_ref()
            .is_some_and(|voice| voice.state().lane_hints)
        {
            for maneuver in &mut route.maneuvers {
                super::lane_hint::add_lane_hint(maneuver, language);
            }
        }
        route
    }

    fn route_message(&self, data: RouteData) -> Route {
        let id = self.next_route_id.fetch_add(1, Ordering::Relaxed);
        Route {
            route_id: format!("route-{id}"),
            geometry: data
                .geometry
                .into_iter()
                .map(|(latitude, longitude)| LatLon {
                    latitude,
                    longitude,
                })
                .collect(),
            distance_meters: data.distance_meters,
            duration_seconds: data.duration_seconds,
            maneuvers: data
                .maneuvers
                .into_iter()
                .map(|maneuver| Maneuver {
                    instruction: maneuver.instruction,
                    length_meters: maneuver.length_meters,
                    time_seconds: maneuver.time_seconds,
                    r#type: maneuver.kind,
                    begin_shape_index: maneuver.begin_shape_index,
                    street_names: maneuver.street_names,
                    verbal_alert: maneuver.verbal_alert,
                    verbal_pre: maneuver.verbal_pre,
                    verbal_post: maneuver.verbal_post,
                    lanes: maneuver
                        .lanes
                        .into_iter()
                        .map(|lane| Lane {
                            directions: lane.directions,
                            valid: lane.valid,
                            active: lane.active,
                        })
                        .collect(),
                })
                .collect(),
            destination_name: String::new(),
        }
    }

    pub fn with_names_database(mut self, names_database: Option<PathBuf>) -> Self {
        self.names_database = names_database;
        self
    }

    pub fn with_word_index(mut self, word_index: SharedWordIndex) -> Self {
        self.word_index = word_index;
        self
    }

    /// Whether something accepts connections at the router's address. A full
    /// `/status` request follows once the backend has an HTTP client for the
    /// routing calls themselves.
    async fn router_reachable(&self) -> bool {
        let Some(address) = host_port(&self.valhalla_url) else {
            return false;
        };
        matches!(
            tokio::time::timeout(
                ROUTER_PROBE_TIMEOUT,
                tokio::net::TcpStream::connect(address)
            )
            .await,
            Ok(Ok(_))
        )
    }
}

fn routing_status(error: RoutingError) -> Status {
    match error {
        RoutingError::Unavailable(message) => Status::unavailable(message),
        RoutingError::NoRoute(message) => Status::not_found(message),
        RoutingError::Invalid(message) => Status::invalid_argument(message),
        RoutingError::Internal(message) => Status::internal(message),
    }
}

/// A usable (lat, lon), or INVALID_ARGUMENT naming the field.
fn coordinate(point: Option<LatLon>, field: &str) -> Result<(f64, f64), Status> {
    let point = point.ok_or_else(|| Status::invalid_argument(format!("{field} is required")))?;
    let valid = point.latitude.is_finite()
        && point.longitude.is_finite()
        && (-90.0..=90.0).contains(&point.latitude)
        && (-180.0..=180.0).contains(&point.longitude);
    if valid {
        Ok((point.latitude, point.longitude))
    } else {
        Err(Status::invalid_argument(format!(
            "{field} is not a WGS84 coordinate: {}, {}",
            point.latitude, point.longitude
        )))
    }
}

/// The BCP-47 tag for Valhalla, defaulting to German. Only the shape is
/// checked (letters, digits, hyphens); Valhalla falls back to English for a
/// language it does not know.
fn language(requested: Option<String>) -> Result<String, Status> {
    let Some(tag) = requested.filter(|tag| !tag.trim().is_empty()) else {
        return Ok(DEFAULT_LANGUAGE.to_string());
    };
    let tag = tag.trim();
    let well_formed = tag.len() <= 35
        && tag.split('-').all(|part| {
            !part.is_empty() && part.len() <= 8 && part.chars().all(|c| c.is_ascii_alphanumeric())
        });
    if well_formed {
        Ok(tag.to_string())
    } else {
        Err(Status::invalid_argument(format!(
            "language is not a BCP-47 tag: {tag}"
        )))
    }
}

/// `host:port` of a plain `http://` URL; port 80 when none is given.
fn host_port(url: &str) -> Option<String> {
    let authority = url.strip_prefix("http://")?.split('/').next()?;
    if authority.is_empty() {
        return None;
    }
    Some(if authority.contains(':') {
        authority.to_string()
    } else {
        format!("{authority}:80")
    })
}

fn source_kind(kind: SourceKind) -> PositionSourceKind {
    match kind {
        SourceKind::None => PositionSourceKind::PositionSourceNone,
        SourceKind::Serial => PositionSourceKind::PositionSourceSerial,
        SourceKind::Replay => PositionSourceKind::PositionSourceReplay,
    }
}

fn fix_state(fix: Option<&Fix>) -> FixState {
    match fix {
        Some(fix) if fix.valid => FixState::Fix,
        _ => FixState::NoFix,
    }
}

fn place_type(kind: &str) -> PlaceType {
    match kind {
        "place" => PlaceType::Place,
        "poi" => PlaceType::Poi,
        "mountain_peak" => PlaceType::MountainPeak,
        "water_name" => PlaceType::WaterName,
        "transportation_name" => PlaceType::TransportationName,
        _ => PlaceType::Unspecified,
    }
}

fn place(record: PlaceRecord) -> Place {
    Place {
        location: Some(LatLon {
            latitude: record.latitude,
            longitude: record.longitude,
        }),
        zoom: record.zoom,
        r#type: place_type(&record.kind) as i32,
        detail: record.detail.filter(|detail| !detail.is_empty()),
        area: record.area.filter(|area| !area.is_empty()),
        name: record.name,
    }
}

/// The wire form of a hub state, or `None` before the first sentence.
fn position_fix(state: &PositionState) -> Option<PositionFix> {
    let fix = state.fix.as_ref()?;
    let valid = fix.valid;
    Some(PositionFix {
        fix_state: fix_state(Some(fix)) as i32,
        // Without a fix the coordinates are stale; the contract leaves them unset.
        location: valid.then_some(LatLon {
            latitude: fix.latitude,
            longitude: fix.longitude,
        }),
        heading_degrees: fix.heading_degrees.filter(|_| valid),
        speed_mps: fix.speed_mps.filter(|_| valid),
        accuracy_meters: fix.accuracy_meters.filter(|_| valid),
        timestamp_utc_ms: fix.timestamp_utc_ms,
        source: source_kind(state.source) as i32,
    })
}

#[tonic::async_trait]
impl NavigationService for NavigationServiceImpl {
    type StreamPositionsStream =
        Pin<Box<dyn tokio_stream::Stream<Item = Result<PositionFix, Status>> + Send + 'static>>;

    async fn get_service_version(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ServiceVersion>, Status> {
        Ok(Response::new(crate::service_version()))
    }

    async fn get_navigation_status(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<NavigationStatus>, Status> {
        Ok(Response::new(self.status().await))
    }

    async fn prepare_announcements(
        &self,
        request: Request<PrepareAnnouncementsRequest>,
    ) -> Result<Response<Empty>, Status> {
        if let Some(voice) = &self.voice {
            let texts: Vec<String> = request
                .into_inner()
                .texts
                .into_iter()
                .filter(|text| !text.trim().is_empty())
                .collect();
            voice.prepare(texts);
        }
        Ok(Response::new(Empty {}))
    }

    async fn announce(&self, request: Request<AnnounceRequest>) -> Result<Response<Empty>, Status> {
        let request = request.into_inner();
        if let Some(voice) = &self.voice {
            let priority = match request.priority() {
                ProtoPriority::Info => AnnouncementPriority::Info,
                ProtoPriority::Maneuver | ProtoPriority::Unspecified => {
                    AnnouncementPriority::Maneuver
                }
            };
            voice.announce(request.text, priority);
        }
        Ok(Response::new(Empty {}))
    }

    async fn get_voice_settings(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<VoiceSettings>, Status> {
        Ok(Response::new(voice_settings(
            self.voice.as_ref().map(|voice| voice.state()),
        )))
    }

    async fn set_voice_settings(
        &self,
        request: Request<SetVoiceSettingsRequest>,
    ) -> Result<Response<VoiceSettings>, Status> {
        let request = request.into_inner();
        let voice = self
            .voice
            .as_ref()
            .ok_or_else(|| Status::failed_precondition("no speech output in this backend"))?;
        let state = voice
            .update(
                request.enabled,
                request.volume_percent,
                request.music_under_percent,
                request.lane_hints,
            )
            .map_err(|error| Status::invalid_argument(error.to_string()))?;
        Ok(Response::new(voice_settings(Some(state))))
    }

    async fn set_track_recording(
        &self,
        request: Request<SetTrackRecordingRequest>,
    ) -> Result<Response<NavigationStatus>, Status> {
        let enabled = request.into_inner().enabled;
        self.tracks
            .set_enabled(enabled)
            .map_err(|err| Status::failed_precondition(err.to_string()))?;
        info!(enabled, "track recording switched");
        if let Some(database) = &self.database {
            // Live already; a failed save only means the next start forgets it.
            if let Err(err) = crate::database::Database::open(database)
                .and_then(|database| database.save_track_recording(enabled))
            {
                warn!(error = %format!("{err:#}"), "track recording switch not saved");
            }
        }
        Ok(Response::new(self.status().await))
    }

    async fn search_places(
        &self,
        request: Request<SearchPlacesRequest>,
    ) -> Result<Response<SearchPlacesResponse>, Status> {
        let request = request.into_inner();
        let Some(database) = self.names_database.clone() else {
            return Err(Status::unavailable("no names database configured"));
        };
        let near = request
            .near
            .map(|near| (near.latitude, near.longitude))
            .filter(|(lat, lon)| lat.is_finite() && lon.is_finite());
        let query = request.query;
        let limit = usize::try_from(request.limit).unwrap_or(places::DEFAULT_LIMIT);
        let index = self.word_index.read().map_or(None, |slot| slot.clone());
        let hits = tokio::task::spawn_blocking(move || {
            places::search_with(&database, &query, limit, near, index.as_deref())
        })
        .await
        .map_err(|err| Status::internal(format!("place search panicked: {err}")))?
        .map_err(|err| {
            warn!(error = %format!("{err:#}"), "place search failed");
            Status::unavailable(format!("place search failed: {err:#}"))
        })?;
        Ok(Response::new(SearchPlacesResponse {
            places: hits.into_iter().map(place).collect(),
        }))
    }

    async fn get_location_name(
        &self,
        request: Request<GetLocationNameRequest>,
    ) -> Result<Response<LocationName>, Status> {
        let Some(database) = self.names_database.clone() else {
            return Err(Status::unavailable("no names database configured"));
        };
        let (lat, lon) = match request.into_inner().position {
            Some(position) => coordinate(Some(position), "position")?,
            None => match self.positions.current().fix {
                Some(fix) if fix.valid => (fix.latitude, fix.longitude),
                _ => {
                    return Err(Status::failed_precondition(
                        "no position given and no GPS fix",
                    ))
                }
            },
        };
        let name = tokio::task::spawn_blocking(move || location_name::name_at(&database, lat, lon))
            .await
            .map_err(|err| Status::internal(format!("location lookup panicked: {err}")))?
            .map_err(|err| {
                warn!(error = %format!("{err:#}"), "location lookup failed");
                Status::unavailable(format!("location lookup failed: {err:#}"))
            })?
            .unwrap_or_default();
        Ok(Response::new(LocationName {
            street: name.street,
            locality: name.locality,
            district: name.district,
        }))
    }

    async fn compute_route(
        &self,
        request: Request<ComputeRouteRequest>,
    ) -> Result<Response<Route>, Status> {
        let request = request.into_inner();
        let destination = coordinate(request.destination, "destination")?;
        // In trade fair mode the replay drives its fixed tour whatever route
        // is asked for, so an own destination leaves it at once and the map
        // computes the route again and again (#174: trade fair 07.11.,
        // carnine-pc 20.11.). The tour's own route comes from GetReplayRoute.
        // Other replays (the image's default tour, WSL, standstill demos)
        // stay free to route anywhere (Michael 20.11., variant B).
        if self.demo_mode && self.positions.current().source == SourceKind::Replay {
            warn!(
                ?destination,
                "route to an own destination refused in trade fair mode"
            );
            return Err(Status::permission_denied(TRADE_FAIR_ROUTE_REFUSED));
        }
        let heading = match request.origin_heading_degrees {
            Some(heading) if !heading.is_finite() => {
                return Err(Status::invalid_argument(format!(
                    "origin heading is not a number: {heading}"
                )))
            }
            Some(heading) => Some(heading.rem_euclid(360.0)),
            None => None,
        };
        let (origin, heading) = match request.origin {
            Some(origin) => (coordinate(Some(origin), "origin")?, heading),
            None => match self.positions.current().fix {
                // The own fix brings its course along while the car moves; at
                // a standstill the course of a GPS receiver is noise.
                Some(fix) if fix.valid => (
                    (fix.latitude, fix.longitude),
                    heading.or_else(|| {
                        fix.heading_degrees
                            .filter(|_| fix.speed_mps.unwrap_or(0.0) >= MOVING_MPS)
                            .map(|course| course.rem_euclid(360.0))
                    }),
                ),
                _ => {
                    return Err(Status::failed_precondition(
                        "no origin given and no GPS fix to start from",
                    ))
                }
            },
        };
        let language = language(request.language)?;
        info!(?origin, ?heading, ?destination, %language, "route requested");
        let data = self
            .valhalla
            .route(origin, heading, destination, &language)
            .await
            .map_err(|err| {
                warn!(error = ?err, "route failed");
                routing_status(err)
            })?;
        let route = self.route_message(data);
        info!(
            route_id = %route.route_id,
            distance_meters = route.distance_meters,
            maneuvers = route.maneuvers.len(),
            "route computed"
        );
        Ok(Response::new(self.with_lane_hints(route, &language)))
    }

    async fn get_replay_route(
        &self,
        request: Request<GetReplayRouteRequest>,
    ) -> Result<Response<Route>, Status> {
        let Some(points) = self.replay_points.clone() else {
            return Err(Status::not_found("no replay tour with positions is loaded"));
        };
        let language = language(request.into_inner().language)?;
        // Held across the Valhalla call, so a second caller waits for the
        // first result instead of starting another multi-second match.
        let mut cache = self.replay_routes.lock().await;
        if let Some(route) = cache.get(&language) {
            self.report_replay_route_ready();
            return Ok(Response::new(
                self.with_lane_hints(route.clone(), &language),
            ));
        }
        info!(points = points.len(), %language, "map-matching the replay tour");
        let data = self
            .valhalla
            .route_along_trace(&points, &language)
            .await
            .map_err(|err| {
                warn!(error = ?err, "replay route failed");
                routing_status(err)
            })?;
        let mut route = self.route_message(data);
        if let Some(&end) = points.last() {
            route.destination_name = self.replay_destination_name(end).await;
        }
        info!(
            route_id = %route.route_id,
            distance_meters = route.distance_meters,
            maneuvers = route.maneuvers.len(),
            destination = %route.destination_name,
            "replay route computed"
        );
        cache.insert(language.clone(), route.clone());
        self.report_replay_route_ready();
        Ok(Response::new(self.with_lane_hints(route, &language)))
    }

    async fn stream_positions(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Self::StreamPositionsStream>, Status> {
        info!("position stream opened");
        // WatchStream yields the current state first, so a client that opens
        // the map mid-drive gets the position at once instead of after a fix.
        let stream = WatchStream::new(self.positions.subscribe())
            .filter_map(|state| async move { position_fix(&state).map(Ok) });
        Ok(Response::new(Box::pin(stream)))
    }
}

fn voice_settings(state: Option<VoiceState>) -> VoiceSettings {
    match state {
        Some(state) => VoiceSettings {
            available: state.available,
            enabled: state.enabled,
            volume_percent: state.volume_percent,
            music_under_percent: state.music_under_percent,
            voice: state.voice,
            lane_hints: state.lane_hints,
        },
        None => VoiceSettings::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fix(valid: bool) -> Fix {
        Fix {
            valid,
            latitude: 50.41,
            longitude: 9.36,
            heading_degrees: Some(184.0),
            speed_mps: Some(11.5),
            accuracy_meters: Some(6.0),
            timestamp_utc_ms: Some(1_525_184_102_000),
        }
    }

    /// A Valhalla stand-in: takes one request, keeps its body and answers
    /// 500, so the route fails but what was asked can be checked.
    async fn capturing_valhalla() -> (String, tokio::task::JoinHandle<serde_json::Value>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let handle = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut buffer = [0u8; 4096];
            loop {
                let read = socket.read(&mut buffer).await.unwrap();
                request.extend_from_slice(&buffer[..read]);
                let text = String::from_utf8_lossy(&request);
                if let Some(split) = text.find("\r\n\r\n") {
                    let length = text[..split]
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|value| value.trim().parse::<usize>().unwrap())
                        })
                        .unwrap_or(0);
                    if request.len() >= split + 4 + length {
                        let body = request[split + 4..split + 4 + length].to_vec();
                        socket
                            .write_all(
                                b"HTTP/1.1 500 Internal Server Error\r\ncontent-length: 0\r\n\r\n",
                            )
                            .await
                            .unwrap();
                        return serde_json::from_slice(&body).unwrap();
                    }
                }
                if read == 0 {
                    panic!("connection closed before the body");
                }
            }
        });
        (url, handle)
    }

    /// A Valhalla that answers every request with a one-leg trip.
    async fn answering_valhalla() -> String {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let trip = serde_json::json!({"trip": {
            "summary": {"length": 1.2, "time": 60.0},
            "legs": [{"shape": "_p~iF~ps|U_ulLnnqC", "maneuvers": [
                {"instruction": "Fahren Sie Richtung Norden.", "length": 1.2, "time": 60.0,
                 "type": 1, "begin_shape_index": 0},
                {"instruction": "Sie haben Ihr Ziel erreicht.", "length": 0.0, "time": 0.0,
                 "type": 4, "begin_shape_index": 1}]}]}})
        .to_string();
        tokio::spawn(async move {
            loop {
                let (mut socket, _) = listener.accept().await.unwrap();
                let trip = trip.clone();
                tokio::spawn(async move {
                    // Reads until the request has ended; the body is not needed.
                    let mut request = Vec::new();
                    let mut buffer = [0u8; 4096];
                    loop {
                        let read = socket.read(&mut buffer).await.unwrap();
                        request.extend_from_slice(&buffer[..read]);
                        let text = String::from_utf8_lossy(&request);
                        let complete = text.find("\r\n\r\n").is_some_and(|split| {
                            let length = text[..split]
                                .lines()
                                .find_map(|line| {
                                    line.to_ascii_lowercase()
                                        .strip_prefix("content-length:")
                                        .map(|value| value.trim().parse::<usize>().unwrap())
                                })
                                .unwrap_or(0);
                            request.len() >= split + 4 + length
                        });
                        if complete || read == 0 {
                            break;
                        }
                    }
                    let answer = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{trip}",
                        trip.len()
                    );
                    let _ = socket.write_all(answer.as_bytes()).await;
                });
            }
        });
        url
    }

    #[tokio::test]
    async fn the_replay_route_carries_its_destination_and_a_typed_route_none() {
        let url = answering_valhalla().await;
        let service =
            NavigationServiceImpl::new(PositionHub::new(SourceKind::Replay), url, String::new())
                .with_replay_points(Some(vec![(50.10572, 8.66410), (50.10818, 8.71014)]))
                .with_replay_destination(Some("Kunsthalle Montez".to_string()), true);
        let replay = service
            .get_replay_route(Request::new(GetReplayRouteRequest { language: None }))
            .await
            .expect("the fake answers")
            .into_inner();
        assert_eq!(replay.destination_name, "Kunsthalle Montez");
        assert_eq!(replay.maneuvers.len(), 2);
        // The cached route keeps it.
        let again = service
            .get_replay_route(Request::new(GetReplayRouteRequest { language: None }))
            .await
            .expect("cached")
            .into_inner();
        assert_eq!(again.destination_name, "Kunsthalle Montez");

        // In trade fair mode an own destination is refused (#174).
        let refused = service
            .compute_route(Request::new(ComputeRouteRequest {
                origin: Some(LatLon {
                    latitude: 50.10572,
                    longitude: 8.66410,
                }),
                destination: Some(LatLon {
                    latitude: 50.11022,
                    longitude: 8.68354,
                }),
                language: None,
                origin_heading_degrees: None,
            }))
            .await
            .expect_err("no own destination while the tour drives");
        assert_eq!(refused.code(), tonic::Code::PermissionDenied);
        assert_eq!(refused.message(), TRADE_FAIR_ROUTE_REFUSED);

        // A replay outside trade fair mode (the image's default tour, WSL)
        // still routes anywhere.
        let free = NavigationServiceImpl::new(
            PositionHub::new(SourceKind::Replay),
            answering_valhalla().await,
            String::new(),
        )
        .with_replay_destination(None, false)
        .compute_route(Request::new(ComputeRouteRequest {
            origin: Some(LatLon {
                latitude: 50.10572,
                longitude: 8.66410,
            }),
            destination: Some(LatLon {
                latitude: 50.11022,
                longitude: 8.68354,
            }),
            language: None,
            origin_heading_degrees: None,
        }))
        .await;
        assert!(free.is_ok(), "{free:?}");

        // With a GPS receiver an own destination is routed, and unnamed.
        let typed = NavigationServiceImpl::new(
            PositionHub::new(SourceKind::Serial),
            answering_valhalla().await,
            String::new(),
        )
        .with_replay_destination(Some("Kunsthalle Montez".to_string()), true)
        .compute_route(Request::new(ComputeRouteRequest {
            origin: Some(LatLon {
                latitude: 50.10572,
                longitude: 8.66410,
            }),
            destination: Some(LatLon {
                latitude: 50.10818,
                longitude: 8.71014,
            }),
            language: None,
            origin_heading_degrees: None,
        }))
        .await
        .expect("the fake answers")
        .into_inner();
        assert_eq!(typed.destination_name, "", "only the replay route is named");
    }

    #[tokio::test]
    async fn the_replay_route_lets_a_waiting_tour_drive_off() {
        let url = answering_valhalla().await;
        let (ready, route_ready) = tokio::sync::watch::channel(false);
        let service =
            NavigationServiceImpl::new(PositionHub::new(SourceKind::Replay), url, String::new())
                .with_replay_points(Some(vec![(50.10572, 8.66410), (50.10818, 8.71014)]))
                .with_replay_route_ready(ready);
        assert!(!*route_ready.borrow(), "no route asked for yet");
        service
            .get_replay_route(Request::new(GetReplayRouteRequest { language: None }))
            .await
            .expect("the fake answers");
        assert!(*route_ready.borrow());
    }

    #[tokio::test]
    async fn a_failed_replay_route_keeps_the_tour_waiting() {
        let (ready, route_ready) = tokio::sync::watch::channel(false);
        // Nothing listens there: Valhalla is not up yet.
        let service = NavigationServiceImpl::new(
            PositionHub::new(SourceKind::Replay),
            "http://127.0.0.1:9".to_string(),
            String::new(),
        )
        .with_replay_points(Some(vec![(50.10572, 8.66410), (50.10818, 8.71014)]))
        .with_replay_route_ready(ready);
        assert!(service
            .get_replay_route(Request::new(GetReplayRouteRequest { language: None }))
            .await
            .is_err());
        assert!(
            !*route_ready.borrow(),
            "the tour waits on (at most its wait)"
        );
    }

    async fn route_request(
        hub: PositionHub,
        origin: Option<LatLon>,
        heading: Option<f64>,
    ) -> serde_json::Value {
        let (url, handle) = capturing_valhalla().await;
        let service = NavigationServiceImpl::new(hub, url, String::new());
        let _ = service
            .compute_route(Request::new(ComputeRouteRequest {
                origin,
                destination: Some(LatLon {
                    latitude: 50.5,
                    longitude: 9.4,
                }),
                language: None,
                origin_heading_degrees: heading,
            }))
            .await;
        handle.await.unwrap()
    }

    #[tokio::test]
    async fn the_course_at_the_start_reaches_valhalla() {
        let origin = Some(LatLon {
            latitude: 50.41,
            longitude: 9.36,
        });
        // Given by the client, brought into 0-360.
        let body = route_request(PositionHub::new(SourceKind::Serial), origin, Some(-10.0)).await;
        assert_eq!(body["locations"][0]["heading"], serde_json::json!(350.0));

        // Not given, origin given: no course.
        let body = route_request(PositionHub::new(SourceKind::Serial), origin, None).await;
        assert!(body["locations"][0].get("heading").is_none());

        // Not given, no origin: the course of the own fix while it moves.
        let moving = PositionHub::new(SourceKind::Serial);
        moving.publish(fix(true));
        let body = route_request(moving, None, None).await;
        assert_eq!(body["locations"][0]["heading"], serde_json::json!(184.0));

        // ... but not at a standstill.
        let standing = PositionHub::new(SourceKind::Serial);
        standing.publish(Fix {
            speed_mps: Some(0.3),
            ..fix(true)
        });
        let body = route_request(standing, None, None).await;
        assert!(body["locations"][0].get("heading").is_none());
    }

    #[tokio::test]
    async fn a_course_that_is_not_a_number_is_refused() {
        let status = service(PositionHub::new(SourceKind::Serial))
            .compute_route(Request::new(ComputeRouteRequest {
                origin: Some(LatLon {
                    latitude: 50.41,
                    longitude: 9.36,
                }),
                destination: Some(LatLon {
                    latitude: 50.5,
                    longitude: 9.4,
                }),
                language: None,
                origin_heading_degrees: Some(f64::NAN),
            }))
            .await
            .expect_err("NaN is no course");
        assert_eq!(status.code(), tonic::Code::InvalidArgument);
    }

    #[test]
    fn host_port_accepts_plain_http_only() {
        assert_eq!(
            host_port("http://127.0.0.1:8002"),
            Some("127.0.0.1:8002".to_string())
        );
        assert_eq!(
            host_port("http://localhost/route"),
            Some("localhost:80".to_string())
        );
        assert_eq!(host_port("https://127.0.0.1:8002"), None);
        assert_eq!(host_port("http://"), None);
    }

    #[test]
    fn a_valid_fix_goes_out_complete() {
        let state = PositionState {
            source: SourceKind::Replay,
            fix: Some(fix(true)),
            replay_lap: 1,
        };
        let wire = position_fix(&state).expect("a fix is sent");
        assert_eq!(wire.fix_state, FixState::Fix as i32);
        assert_eq!(wire.source, PositionSourceKind::PositionSourceReplay as i32);
        let location = wire.location.expect("location is set");
        assert_eq!((location.latitude, location.longitude), (50.41, 9.36));
        assert_eq!(wire.heading_degrees, Some(184.0));
    }

    #[test]
    fn no_fix_leaves_location_and_motion_unset() {
        let state = PositionState {
            source: SourceKind::Serial,
            fix: Some(fix(false)),
            replay_lap: 0,
        };
        let wire = position_fix(&state).expect("the no-fix state is still sent");
        assert_eq!(wire.fix_state, FixState::NoFix as i32);
        assert_eq!(wire.location, None);
        assert_eq!(wire.heading_degrees, None);
        assert_eq!(wire.speed_mps, None);
    }

    #[test]
    fn nothing_is_sent_before_the_first_sentence() {
        let state = PositionState {
            source: SourceKind::None,
            fix: None,
            replay_lap: 0,
        };
        assert_eq!(position_fix(&state), None);
    }

    fn service(hub: PositionHub) -> NavigationServiceImpl {
        NavigationServiceImpl::new(hub, "http://127.0.0.1:9".to_string(), String::new())
    }

    /// The recorded Frankfurt–Wiesbaden route (#159) through the service:
    /// with the switch on the clear lane maneuvers get their sentence,
    /// switched off every text stays as Valhalla gave it.
    #[test]
    fn lane_hints_follow_the_switch() {
        let data = super::super::valhalla::parse_trip(
            &serde_json::from_str(include_str!(
                "testdata/valhalla-route-frankfurt-wiesbaden-lanes.json"
            ))
            .unwrap(),
        )
        .expect("parses");
        let voice = crate::voice::Voice::start(
            Box::new(|| anyhow::bail!("no voice in tests")),
            std::env::temp_dir().join("carnine-voice-lane-hints"),
            None,
            false,
            Vec::new(),
            Box::new(|_, _| {}),
        );
        let control = Arc::new(VoiceControl::new(
            voice,
            &crate::config::VoiceConfig::default(),
            crate::database::SavedVoiceSettings::default(),
            Box::new(|_| {}),
            None,
        ));
        let service =
            service(PositionHub::new(SourceKind::Serial)).with_voice(Arc::clone(&control));
        let plain = service.route_message(data);

        let hinted = service.with_lane_hints(plain.clone(), "de-DE");
        let changed: Vec<_> = hinted
            .maneuvers
            .iter()
            .zip(&plain.maneuvers)
            .filter(|(hinted, plain)| hinted != plain)
            .map(|(hinted, _)| hinted.verbal_alert.clone().or(hinted.verbal_pre.clone()))
            .collect();
        assert!(!changed.is_empty(), "the clear lane maneuvers get a hint");
        assert!(
            changed
                .iter()
                .flatten()
                .all(|text| text.ends_with(" benutzen.")),
            "{changed:?}"
        );
        // The fork to the Festhalle: the middle of three lanes.
        assert!(
            hinted.maneuvers[8]
                .verbal_alert
                .as_deref()
                .unwrap_or_default()
                .ends_with("Die mittlere Spur benutzen."),
            "{:?}",
            hinted.maneuvers[8]
        );
        assert_eq!(hinted.maneuvers[0], plain.maneuvers[0], "no lanes, no hint");

        control.update(None, None, None, Some(false)).unwrap();
        assert_eq!(service.with_lane_hints(plain.clone(), "de-DE"), plain);
    }

    #[tokio::test]
    async fn without_a_voice_the_announcement_calls_do_nothing_but_answer() {
        use crate::carnine::navigation_service_server::NavigationService;
        let service = service(PositionHub::new(SourceKind::Serial));
        service
            .prepare_announcements(Request::new(PrepareAnnouncementsRequest {
                texts: vec!["In 300 Metern rechts abbiegen.".into()],
            }))
            .await
            .expect("prepare answers");
        service
            .announce(Request::new(AnnounceRequest {
                text: "Jetzt rechts abbiegen.".into(),
                priority: ProtoPriority::Maneuver as i32,
            }))
            .await
            .expect("announce answers");
        let settings = service
            .get_voice_settings(Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        assert!(!settings.available && !settings.enabled);
        let status = service
            .set_voice_settings(Request::new(SetVoiceSettingsRequest {
                enabled: Some(true),
                ..Default::default()
            }))
            .await
            .expect_err("nothing to switch");
        assert_eq!(status.code(), tonic::Code::FailedPrecondition);
    }

    #[tokio::test]
    async fn voice_settings_go_through_the_service() {
        use crate::carnine::navigation_service_server::NavigationService;
        let voice = crate::voice::Voice::start(
            Box::new(|| anyhow::bail!("no voice in tests")),
            std::env::temp_dir().join("carnine-voice-service"),
            None,
            false,
            Vec::new(),
            Box::new(|_, _| {}),
        );
        let control = VoiceControl::new(
            voice,
            &crate::config::VoiceConfig::default(),
            crate::database::SavedVoiceSettings::default(),
            Box::new(|_| {}),
            None,
        );
        let service = service(PositionHub::new(SourceKind::Serial)).with_voice(Arc::new(control));
        let settings = service
            .set_voice_settings(Request::new(SetVoiceSettingsRequest {
                enabled: Some(false),
                volume_percent: Some(60),
                music_under_percent: Some(0),
                lane_hints: Some(false),
            }))
            .await
            .unwrap()
            .into_inner();
        assert!(!settings.enabled);
        assert_eq!(settings.volume_percent, 60);
        assert_eq!(settings.music_under_percent, 0);
        assert!(!settings.lane_hints);
        assert_eq!(settings.voice, "thorsten-medium");
        let refused = service
            .set_voice_settings(Request::new(SetVoiceSettingsRequest {
                volume_percent: Some(150),
                ..Default::default()
            }))
            .await
            .expect_err("above 100");
        assert_eq!(refused.code(), tonic::Code::InvalidArgument);
        let refused = service
            .set_voice_settings(Request::new(SetVoiceSettingsRequest {
                music_under_percent: Some(101),
                ..Default::default()
            }))
            .await
            .expect_err("above 100");
        assert_eq!(refused.code(), tonic::Code::InvalidArgument);
        let settings = service
            .get_voice_settings(Request::new(Empty {}))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(settings.music_under_percent, 0, "kept after the refusal");
    }

    #[test]
    fn the_route_carries_the_spoken_texts_and_lanes_to_the_client() {
        let data = RouteData {
            geometry: vec![(50.0, 9.0), (50.1, 9.0)],
            distance_meters: 1000.0,
            duration_seconds: 60.0,
            maneuvers: vec![crate::navigation::valhalla::ManeuverData {
                instruction: "Biegen Sie links ab.".to_string(),
                length_meters: 1000.0,
                time_seconds: 60.0,
                kind: 15,
                begin_shape_index: 0,
                street_names: vec!["Schellengasse".to_string()],
                verbal_alert: Some("Links auf Schellengasse abbiegen.".to_string()),
                verbal_pre: Some(
                    "Links auf Schellengasse abbiegen. Dann weiter auf B 62.".to_string(),
                ),
                verbal_post: None,
                lanes: vec![
                    crate::navigation::valhalla::LaneData {
                        directions: 16,
                        valid: 16,
                        active: 0,
                    },
                    crate::navigation::valhalla::LaneData {
                        directions: 48,
                        valid: 0,
                        active: 16,
                    },
                ],
            }],
        };
        let route = service(PositionHub::new(SourceKind::Serial)).route_message(data);
        let maneuver = &route.maneuvers[0];
        assert_eq!(
            maneuver.verbal_alert.as_deref(),
            Some("Links auf Schellengasse abbiegen.")
        );
        assert_eq!(
            maneuver.verbal_pre.as_deref(),
            Some("Links auf Schellengasse abbiegen. Dann weiter auf B 62.")
        );
        assert!(maneuver.verbal_post.is_none());
        assert_eq!(
            maneuver.lanes,
            [
                Lane {
                    directions: 16,
                    valid: 16,
                    active: 0
                },
                Lane {
                    directions: 48,
                    valid: 0,
                    active: 16
                }
            ],
            "the lanes reach the client left to right, untouched"
        );
    }

    #[tokio::test]
    async fn route_without_origin_needs_a_fix() {
        let status = service(PositionHub::new(SourceKind::Serial))
            .compute_route(Request::new(ComputeRouteRequest {
                origin: None,
                destination: Some(LatLon {
                    latitude: 50.75,
                    longitude: 9.27,
                }),
                language: None,
                origin_heading_degrees: None,
            }))
            .await
            .expect_err("no fix yet");
        assert_eq!(status.code(), tonic::Code::FailedPrecondition);
    }

    #[tokio::test]
    async fn route_checks_coordinates_and_language_before_asking_valhalla() {
        let service = service(PositionHub::new(SourceKind::None));
        let request = |destination: Option<LatLon>, language: Option<&str>| ComputeRouteRequest {
            origin: Some(LatLon {
                latitude: 50.41,
                longitude: 9.36,
            }),
            destination,
            language: language.map(str::to_string),
            origin_heading_degrees: None,
        };
        for bad in [
            request(None, None),
            request(
                Some(LatLon {
                    latitude: 95.0,
                    longitude: 9.0,
                }),
                None,
            ),
            request(
                Some(LatLon {
                    latitude: 50.0,
                    longitude: f64::NAN,
                }),
                None,
            ),
            request(
                Some(LatLon {
                    latitude: 50.0,
                    longitude: 9.0,
                }),
                Some("de_DE; drop"),
            ),
        ] {
            let status = service
                .compute_route(Request::new(bad))
                .await
                .expect_err("rejected up front");
            assert_eq!(status.code(), tonic::Code::InvalidArgument);
        }
    }

    #[tokio::test]
    async fn route_with_the_router_down_is_unavailable() {
        let status = service(PositionHub::new(SourceKind::None))
            .compute_route(Request::new(ComputeRouteRequest {
                origin: Some(LatLon {
                    latitude: 50.41,
                    longitude: 9.36,
                }),
                destination: Some(LatLon {
                    latitude: 50.75,
                    longitude: 9.27,
                }),
                language: Some("en-US".to_string()),
                origin_heading_degrees: None,
            }))
            .await
            .expect_err("nothing listens on port 9");
        assert_eq!(status.code(), tonic::Code::Unavailable);
    }

    #[tokio::test]
    async fn replay_route_needs_a_replay() {
        let status = service(PositionHub::new(SourceKind::Serial))
            .get_replay_route(Request::new(GetReplayRouteRequest { language: None }))
            .await
            .expect_err("no replay running");
        assert_eq!(status.code(), tonic::Code::NotFound);
    }

    #[tokio::test]
    async fn the_replay_destination_is_the_configured_name_else_street_and_locality() {
        use super::super::location_name::tests::{reverse_db, STATION};
        let db = reverse_db();
        let hub = || PositionHub::new(SourceKind::Replay);

        let named = service(hub())
            .with_names_database(Some(db.path.clone()))
            .with_replay_destination(Some(" Kunsthalle Montez ".to_string()), false);
        assert_eq!(
            named.replay_destination_name(STATION).await,
            "Kunsthalle Montez"
        );

        // A blank name counts as none; the names database answers.
        let looked_up = service(hub())
            .with_names_database(Some(db.path.clone()))
            .with_replay_destination(Some("  ".to_string()), false);
        assert_eq!(
            looked_up.replay_destination_name(STATION).await,
            "Willy-Brandt-Platz, Braunschweig"
        );

        // Nothing known: no name, and no error either.
        assert_eq!(service(hub()).replay_destination_name(STATION).await, "");
        let empty = super::super::places::tests::TempDb::new();
        rusqlite::Connection::open(&empty.path)
            .expect("create db")
            .execute_batch("CREATE TABLE names_meta (id INTEGER PRIMARY KEY)")
            .expect("schema");
        let old_database = service(hub()).with_names_database(Some(empty.path.clone()));
        assert_eq!(old_database.replay_destination_name(STATION).await, "");
    }

    #[tokio::test]
    async fn the_status_reports_the_replay_lap_and_the_trade_fair_mode() {
        let hub = PositionHub::new(SourceKind::Replay);
        let plain = service(hub.clone())
            .get_navigation_status(Request::new(Empty {}))
            .await
            .expect("status always answers")
            .into_inner();
        assert_eq!((plain.replay_lap, plain.demo_mode), (0, false));

        hub.start_replay_lap();
        hub.start_replay_lap();
        let fair = service(hub)
            .with_replay_destination(None, true)
            .get_navigation_status(Request::new(Empty {}))
            .await
            .expect("status always answers")
            .into_inner();
        assert_eq!((fair.replay_lap, fair.demo_mode), (2, true));
    }

    #[tokio::test]
    async fn replay_route_needs_valid_positions() {
        let status = service(PositionHub::new(SourceKind::Replay))
            .with_replay_points(Some(Vec::new()))
            .get_replay_route(Request::new(GetReplayRouteRequest { language: None }))
            .await
            .expect_err("a tour without valid positions has no route");
        assert_eq!(status.code(), tonic::Code::NotFound);
    }

    #[test]
    fn language_defaults_to_german_and_accepts_tags() {
        assert_eq!(language(None).unwrap(), "de-DE");
        assert_eq!(language(Some("  ".to_string())).unwrap(), "de-DE");
        assert_eq!(
            language(Some("zh-Hans-CN".to_string())).unwrap(),
            "zh-Hans-CN"
        );
        assert!(language(Some("de--DE".to_string())).is_err());
    }

    #[tokio::test]
    async fn search_without_a_names_database_is_unavailable() {
        let service = NavigationServiceImpl::new(
            PositionHub::new(SourceKind::None),
            "http://127.0.0.1:9".to_string(),
            String::new(),
        );
        let status = service
            .search_places(Request::new(SearchPlacesRequest {
                query: "Alsfeld".to_string(),
                limit: 0,
                near: None,
            }))
            .await
            .expect_err("no database configured");
        assert_eq!(status.code(), tonic::Code::Unavailable);
    }

    #[test]
    fn records_map_to_places_with_their_type() {
        let wire = place(PlaceRecord {
            name: "Alsfeld".to_string(),
            latitude: 50.75,
            longitude: 9.27,
            zoom: 12,
            kind: "place".to_string(),
            detail: Some(String::new()),
            area: Some("Vogelsbergkreis".to_string()),
        });
        assert_eq!(wire.r#type, PlaceType::Place as i32);
        assert_eq!(wire.detail, None, "an empty detail is left out");
        assert_eq!(wire.zoom, 12);
        assert_eq!(wire.area.as_deref(), Some("Vogelsbergkreis"));
    }

    #[tokio::test]
    async fn location_name_needs_a_database_and_a_position() {
        let service = NavigationServiceImpl::new(
            PositionHub::new(SourceKind::None),
            "http://127.0.0.1:9".to_string(),
            String::new(),
        );
        let status = service
            .get_location_name(Request::new(GetLocationNameRequest { position: None }))
            .await
            .expect_err("no database configured");
        assert_eq!(status.code(), tonic::Code::Unavailable);

        let db = super::places::tests::TempDb::new();
        rusqlite::Connection::open(&db.path)
            .expect("create db")
            .execute_batch("CREATE TABLE names_meta (id INTEGER PRIMARY KEY)")
            .expect("schema");
        let service = service.with_names_database(Some(db.path.clone()));
        let status = service
            .get_location_name(Request::new(GetLocationNameRequest { position: None }))
            .await
            .expect_err("no fix");
        assert_eq!(status.code(), tonic::Code::FailedPrecondition);
        let name = service
            .get_location_name(Request::new(GetLocationNameRequest {
                position: Some(LatLon {
                    latitude: 50.75,
                    longitude: 9.27,
                }),
            }))
            .await
            .expect("an old database answers with nothing")
            .into_inner();
        assert_eq!(name, LocationName::default());
    }

    #[tokio::test]
    async fn track_recording_needs_a_directory_and_is_kept_in_the_database() {
        let service = NavigationServiceImpl::new(
            PositionHub::new(SourceKind::Serial),
            "http://127.0.0.1:9".to_string(),
            String::new(),
        );
        let status = service
            .set_track_recording(Request::new(SetTrackRecordingRequest { enabled: true }))
            .await
            .expect_err("no track directory configured");
        assert_eq!(status.code(), tonic::Code::FailedPrecondition);

        let base = std::env::temp_dir().join(format!("carnine-track-rpc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let database = base.join("media.sqlite3");
        let service = service.with_tracks(
            TrackRecorder::new(Some(base.join("tracks")), false),
            database.clone(),
        );
        let status = service
            .set_track_recording(Request::new(SetTrackRecordingRequest { enabled: true }))
            .await
            .expect("recording switches on")
            .into_inner();
        assert!(status.track_recording_available);
        assert!(status.track_recording_enabled);
        assert_eq!(
            status.track_file, "",
            "nothing written before the first line"
        );
        assert!(crate::database::Database::open(&database)
            .unwrap()
            .load_track_recording()
            .unwrap());
        std::fs::remove_dir_all(base).unwrap();
    }

    #[tokio::test]
    async fn status_reports_an_unreachable_router_and_the_source() {
        // Port 9 (discard) on loopback is closed on any sane test machine.
        let service = NavigationServiceImpl::new(
            PositionHub::new(SourceKind::Replay),
            "http://127.0.0.1:9".to_string(),
            "hessen".to_string(),
        );
        let status = service
            .get_navigation_status(Request::new(Empty {}))
            .await
            .expect("status always answers")
            .into_inner();
        assert!(!status.routing_available);
        assert_eq!(
            status.position_source,
            PositionSourceKind::PositionSourceReplay as i32
        );
        assert_eq!(status.fix_state, FixState::NoFix as i32);
        assert_eq!(status.map_region, "hessen");
    }

    #[tokio::test]
    async fn stream_starts_with_the_current_fix_and_follows_updates() {
        let hub = PositionHub::new(SourceKind::Replay);
        hub.publish(fix(false));
        let service = NavigationServiceImpl::new(
            hub.clone(),
            "http://127.0.0.1:9".to_string(),
            String::new(),
        );
        let mut stream = service
            .stream_positions(Request::new(Empty {}))
            .await
            .expect("stream opens")
            .into_inner();

        let first = stream.next().await.expect("current state").expect("ok");
        assert_eq!(first.fix_state, FixState::NoFix as i32);

        hub.publish(fix(true));
        let second = stream.next().await.expect("update").expect("ok");
        assert_eq!(second.fix_state, FixState::Fix as i32);
    }

    #[test]
    fn routing_errors_become_the_matching_grpc_codes() {
        for (error, code) in [
            (
                RoutingError::Unavailable("router down".to_string()),
                tonic::Code::Unavailable,
            ),
            (
                RoutingError::NoRoute("no way".to_string()),
                tonic::Code::NotFound,
            ),
            (
                RoutingError::Invalid("bad point".to_string()),
                tonic::Code::InvalidArgument,
            ),
            (
                RoutingError::Internal("broken answer".to_string()),
                tonic::Code::Internal,
            ),
        ] {
            let message = format!("{error:?}");
            let status = routing_status(error);
            assert_eq!(status.code(), code, "{message}");
            assert!(message.contains(status.message()), "{message}");
        }
    }

    #[test]
    fn every_kind_of_the_names_database_has_its_place_type() {
        for (kind, expected) in [
            ("place", PlaceType::Place),
            ("poi", PlaceType::Poi),
            ("mountain_peak", PlaceType::MountainPeak),
            ("water_name", PlaceType::WaterName),
            ("transportation_name", PlaceType::TransportationName),
            ("housenumber", PlaceType::Unspecified),
            ("", PlaceType::Unspecified),
        ] {
            assert_eq!(place_type(kind), expected, "{kind:?}");
        }
    }

    /// A names database that is not one (a broken download): the search and
    /// the location lookup answer UNAVAILABLE with the reason, and the
    /// replay destination stays without a name.
    #[tokio::test]
    async fn a_broken_names_database_is_unavailable() {
        let db = super::places::tests::TempDb::new();
        std::fs::write(&db.path, b"not a database at all, just some bytes").expect("write");
        let service = NavigationServiceImpl::new(
            PositionHub::new(SourceKind::Replay),
            "http://127.0.0.1:9".to_string(),
            String::new(),
        )
        .with_names_database(Some(db.path.clone()));

        let status = service
            .search_places(Request::new(SearchPlacesRequest {
                query: "Alsfeld".to_string(),
                limit: 0,
                near: None,
            }))
            .await
            .expect_err("a broken database cannot be searched");
        assert_eq!(status.code(), tonic::Code::Unavailable);
        assert!(status.message().starts_with("place search failed"));

        let status = service
            .get_location_name(Request::new(GetLocationNameRequest {
                position: Some(LatLon {
                    latitude: 50.75,
                    longitude: 9.27,
                }),
            }))
            .await
            .expect_err("a broken database cannot be asked");
        assert_eq!(status.code(), tonic::Code::Unavailable);
        assert!(status.message().starts_with("location lookup failed"));

        assert_eq!(service.replay_destination_name((50.75, 9.27)).await, "");
    }
}
