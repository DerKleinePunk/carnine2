//! The phone's remote control (#225): AVRCP through BlueZ. Play, pause,
//! next and previous go to the phone's `org.bluez.MediaPlayer1`, whose
//! properties also carry the track (title, artist, album, duration), the
//! status and the position. Its volume (AVRCP absolute volume,
//! `MediaTransport1.Volume`) is set to full when it starts playing, so the
//! level is the backend's `phone_gain_db` alone.
//!
//! Commands go through a queue to one task: the player asks from any
//! thread and never waits for the phone.

use std::collections::HashMap;
use std::time::Duration;

use anyhow::{anyhow, Result};
use futures_util::StreamExt;
use tokio::sync::{broadcast, mpsc};
use tokio::time::timeout;
use tracing::{debug, info, warn};
use zbus::fdo::ObjectManagerProxy;
use zbus::message::Type;
use zbus::proxy::CacheProperties;
use zbus::zvariant::OwnedValue;
use zbus::{Connection, MatchRule, MessageStream};

use super::dbus::address_from_path;
use crate::media_player::PhoneRemote;

const SERVICE: &str = "org.bluez";
const MEDIA_PLAYER: &str = "org.bluez.MediaPlayer1";
const TRANSPORT: &str = "org.bluez.MediaTransport1";
/// AVRCP's full volume.
pub const FULL_VOLUME: u16 = 127;
/// Limit for each call to the phone.
const CALL_TIMEOUT: Duration = Duration::from_secs(5);

#[zbus::proxy(interface = "org.bluez.MediaPlayer1", default_service = "org.bluez")]
trait MediaPlayer1 {
    fn play(&self) -> zbus::Result<()>;
    fn pause(&self) -> zbus::Result<()>;
    fn next(&self) -> zbus::Result<()>;
    fn previous(&self) -> zbus::Result<()>;
    fn stop(&self) -> zbus::Result<()>;
}

#[zbus::proxy(interface = "org.bluez.MediaTransport1", default_service = "org.bluez")]
trait MediaTransport1 {
    #[zbus(property)]
    fn set_volume(&self, value: u16) -> zbus::Result<()>;
}

type Properties = HashMap<String, OwnedValue>;
type Objects = HashMap<String, HashMap<String, Properties>>;

/// What the driver does with the phone's music.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneCommand {
    Play,
    Pause,
    Next,
    Previous,
    Stop,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteCommand {
    /// To the phone with this address, or without one to the phone that
    /// plays (else the first that has a player).
    Control {
        command: PhoneCommand,
        address: Option<String>,
    },
    FullVolume(String),
}

/// What the phone plays, as far as it tells.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PhoneTrack {
    pub address: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: u32,
    pub position_ms: u32,
    /// "playing", "paused", "stopped", ... as BlueZ says.
    pub status: String,
}

/// The path segment BlueZ gives the device with `address`.
fn device_segment(address: &str) -> String {
    format!("/dev_{}", address.to_ascii_uppercase().replace(':', "_"))
}

/// The lowest object below the phone with `interface`: its player
/// (`…/dev_…/player0`) or its transport (`…/dev_…/sep1/fd0`).
pub(crate) fn object_below(objects: &Objects, address: &str, interface: &str) -> Option<String> {
    let segment = format!("{}/", device_segment(address));
    objects
        .iter()
        .filter(|(path, interfaces)| path.contains(&segment) && interfaces.contains_key(interface))
        .map(|(path, _)| path.clone())
        .min()
}

/// The phone an object below a device belongs to.
pub(crate) fn address_in_path(path: &str) -> Option<String> {
    let start = path.find("/dev_")?;
    let end = path[start + 1..]
        .find('/')
        .map_or(path.len(), |offset| start + 1 + offset);
    address_from_path(&path[..end])
}

fn text(properties: &Properties, name: &str) -> String {
    properties
        .get(name)
        .and_then(|value| String::try_from(value.try_clone().ok()?).ok())
        .unwrap_or_default()
}

fn number(properties: &Properties, name: &str) -> u32 {
    properties
        .get(name)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(0)
}

/// A MediaPlayer1's properties as a [`PhoneTrack`].
pub(crate) fn track_from(address: &str, properties: &Properties) -> PhoneTrack {
    let track: Properties = properties
        .get("Track")
        .and_then(|value| HashMap::<String, OwnedValue>::try_from(value.try_clone().ok()?).ok())
        .unwrap_or_default();
    PhoneTrack {
        address: address.to_owned(),
        title: text(&track, "Title"),
        artist: text(&track, "Artist"),
        album: text(&track, "Album"),
        duration_ms: number(&track, "Duration"),
        position_ms: number(properties, "Position"),
        status: text(properties, "Status"),
    }
}

/// The player to talk to: the preferred phone's, else the one that plays,
/// else the lowest. Its path and the phone's address.
pub(crate) fn choose_player(
    objects: &Objects,
    preferred: Option<&str>,
) -> Option<(String, String)> {
    if let Some(address) = preferred {
        if let Some(path) = object_below(objects, address, MEDIA_PLAYER) {
            return Some((path, address.to_ascii_uppercase()));
        }
    }
    let mut players: Vec<(&String, &Properties)> = objects
        .iter()
        .filter_map(|(path, interfaces)| {
            interfaces
                .get(MEDIA_PLAYER)
                .map(|properties| (path, properties))
        })
        .collect();
    players.sort_by(|a, b| a.0.cmp(b.0));
    let chosen = players
        .iter()
        .find(|(_, properties)| text(properties, "Status") == "playing")
        .or_else(|| players.first())?;
    Some((chosen.0.clone(), address_in_path(chosen.0)?))
}

/// The phones' remote control over D-Bus.
#[derive(Clone)]
pub struct DbusRemote {
    commands: mpsc::UnboundedSender<RemoteCommand>,
    connection: Option<Connection>,
    tracks: broadcast::Sender<PhoneTrack>,
}

impl DbusRemote {
    pub fn spawn(connection: Connection) -> Self {
        let (commands, mut receiver) = mpsc::unbounded_channel();
        let (tracks, _) = broadcast::channel(16);
        let task_connection = connection.clone();
        tokio::spawn(async move {
            while let Some(command) = receiver.recv().await {
                let result = match timeout(CALL_TIMEOUT, run(&task_connection, &command)).await {
                    Ok(result) => result,
                    Err(_) => Err(anyhow!("no answer within {} s", CALL_TIMEOUT.as_secs())),
                };
                match result {
                    Ok(()) => debug!(?command, "phone: remote control"),
                    Err(error) => {
                        warn!(?command, error = %format!("{error:#}"), "phone: remote control failed")
                    }
                }
            }
        });
        let watch_connection = connection.clone();
        let watch_tracks = tracks.clone();
        tokio::spawn(async move {
            if let Err(error) = watch(&watch_connection, &watch_tracks).await {
                warn!(error = %format!("{error:#}"), "phone: track watch stopped");
            }
        });
        Self {
            commands,
            connection: Some(connection),
            tracks,
        }
    }

    pub fn full_volume(&self, address: &str) {
        let _ = self
            .commands
            .send(RemoteCommand::FullVolume(address.to_owned()));
    }

    pub fn control(&self, command: PhoneCommand, address: Option<String>) {
        let _ = self
            .commands
            .send(RemoteCommand::Control { command, address });
    }

    /// What the phone plays now: the preferred one's, else the one that
    /// plays. `None` without a phone that has a player.
    pub async fn track(&self, preferred: Option<&str>) -> Result<Option<PhoneTrack>> {
        let Some(connection) = &self.connection else {
            return Ok(None);
        };
        let objects = timeout(CALL_TIMEOUT, objects(connection))
            .await
            .map_err(|_| anyhow!("BlueZ did not answer"))??;
        Ok(choose_player(&objects, preferred)
            .map(|(path, address)| track_from(&address, &objects[&path][MEDIA_PLAYER])))
    }

    /// A remote without a bus: its commands and the track sender, for
    /// tests.
    #[cfg(test)]
    pub(crate) fn detached() -> (
        Self,
        mpsc::UnboundedReceiver<RemoteCommand>,
        broadcast::Sender<PhoneTrack>,
    ) {
        let (commands, receiver) = mpsc::unbounded_channel();
        let (tracks, _) = broadcast::channel(16);
        (
            Self {
                commands,
                connection: None,
                tracks: tracks.clone(),
            },
            receiver,
            tracks,
        )
    }

    /// Every change of a phone's track, status or position.
    pub fn subscribe_tracks(&self) -> broadcast::Receiver<PhoneTrack> {
        self.tracks.subscribe()
    }
}

impl PhoneRemote for DbusRemote {
    fn pause(&self, address: &str) {
        self.control(PhoneCommand::Pause, Some(address.to_owned()));
    }

    fn play(&self, address: &str) {
        self.control(PhoneCommand::Play, Some(address.to_owned()));
    }

    fn stop(&self, address: &str) {
        self.control(PhoneCommand::Stop, Some(address.to_owned()));
    }
}

async fn objects(connection: &Connection) -> Result<Objects> {
    let manager = ObjectManagerProxy::builder(connection)
        .destination(SERVICE)?
        .path("/")?
        .build()
        .await?;
    Ok(manager
        .get_managed_objects()
        .await?
        .into_iter()
        .map(|(path, interfaces)| {
            let interfaces = interfaces
                .into_iter()
                .map(|(name, properties)| (name.to_string(), properties))
                .collect();
            (path.to_string(), interfaces)
        })
        .collect())
}

async fn run(connection: &Connection, command: &RemoteCommand) -> Result<()> {
    let objects = objects(connection).await?;
    match command {
        RemoteCommand::Control { command, address } => {
            let (path, _) = choose_player(&objects, address.as_deref())
                .ok_or_else(|| anyhow!("no phone offers a remote control (AVRCP)"))?;
            if let Some(address) = address {
                // A phone that has no player of its own is not replaced by
                // another one.
                if object_below(&objects, address, MEDIA_PLAYER).is_none() {
                    return Err(anyhow!("{address} offers no remote control (AVRCP)"));
                }
            }
            let player = MediaPlayer1Proxy::builder(connection)
                .path(path)?
                .cache_properties(CacheProperties::No)
                .build()
                .await?;
            match command {
                PhoneCommand::Play => player.play().await?,
                PhoneCommand::Pause => player.pause().await?,
                PhoneCommand::Next => player.next().await?,
                PhoneCommand::Previous => player.previous().await?,
                PhoneCommand::Stop => player.stop().await?,
            }
        }
        RemoteCommand::FullVolume(address) => {
            let Some(path) = object_below(&objects, address, TRANSPORT) else {
                // No absolute volume: the phone's own setting stays.
                info!(%address, "phone: no volume to set");
                return Ok(());
            };
            let transport = MediaTransport1Proxy::builder(connection)
                .path(path)?
                .cache_properties(CacheProperties::No)
                .build()
                .await?;
            transport.set_volume(FULL_VOLUME).await?;
        }
    }
    Ok(())
}

/// Sends the track of every player whose properties change.
async fn watch(connection: &Connection, tracks: &broadcast::Sender<PhoneTrack>) -> Result<()> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SERVICE)?
        .path_namespace("/org/bluez")?
        .interface("org.freedesktop.DBus.Properties")?
        .member("PropertiesChanged")?
        .arg(0, MEDIA_PLAYER)?
        .build();
    let mut changes = MessageStream::for_match_rule(rule, connection, Some(16)).await?;
    while let Some(message) = changes.next().await {
        let message = message?;
        let Some(path) = message.header().path().map(|path| path.to_string()) else {
            continue;
        };
        let Some(address) = address_in_path(&path) else {
            continue;
        };
        match timeout(CALL_TIMEOUT, objects(connection)).await {
            Ok(Ok(objects)) => {
                if let Some(properties) = objects
                    .get(&path)
                    .and_then(|interfaces| interfaces.get(MEDIA_PLAYER))
                {
                    let _ = tracks.send(track_from(&address, properties));
                }
            }
            Ok(Err(error)) => debug!(error = %format!("{error:#}"), "phone: track not readable"),
            Err(_) => debug!("phone: track not readable in time"),
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "avrcp_tests.rs"]
mod tests;
