//! The phone's remote control (#225): AVRCP through BlueZ. Play and pause
//! go to the phone's `org.bluez.MediaPlayer1`; its volume (AVRCP absolute
//! volume, `MediaTransport1.Volume`) is set to full when it starts playing,
//! so the level is the backend's `phone_gain_db` alone.
//!
//! Calls go through a queue to one task: the player asks from any thread
//! and never waits for the phone.

use std::collections::HashMap;
use std::time::Duration;

use anyhow::{anyhow, Result};
use tokio::sync::mpsc;
use tokio::time::timeout;
use tracing::{debug, info, warn};
use zbus::fdo::ObjectManagerProxy;
use zbus::proxy::CacheProperties;
use zbus::zvariant::OwnedValue;
use zbus::Connection;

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
}

#[zbus::proxy(interface = "org.bluez.MediaTransport1", default_service = "org.bluez")]
trait MediaTransport1 {
    #[zbus(property)]
    fn set_volume(&self, value: u16) -> zbus::Result<()>;
}

type Objects = HashMap<String, HashMap<String, HashMap<String, OwnedValue>>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteCommand {
    Play(String),
    Pause(String),
    FullVolume(String),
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

/// The phones' remote control over D-Bus.
#[derive(Clone)]
pub struct DbusRemote {
    commands: mpsc::UnboundedSender<RemoteCommand>,
}

impl DbusRemote {
    pub fn spawn(connection: Connection) -> Self {
        let (commands, mut receiver) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            while let Some(command) = receiver.recv().await {
                let result = match timeout(CALL_TIMEOUT, run(&connection, &command)).await {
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
        Self { commands }
    }

    pub fn full_volume(&self, address: &str) {
        let _ = self
            .commands
            .send(RemoteCommand::FullVolume(address.to_owned()));
    }
}

impl PhoneRemote for DbusRemote {
    fn pause(&self, address: &str) {
        let _ = self.commands.send(RemoteCommand::Pause(address.to_owned()));
    }

    fn play(&self, address: &str) {
        let _ = self.commands.send(RemoteCommand::Play(address.to_owned()));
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
        RemoteCommand::Play(address) | RemoteCommand::Pause(address) => {
            let path = object_below(&objects, address, MEDIA_PLAYER)
                .ok_or_else(|| anyhow!("{address} offers no remote control (AVRCP)"))?;
            let player = MediaPlayer1Proxy::builder(connection)
                .path(path)?
                .cache_properties(CacheProperties::No)
                .build()
                .await?;
            if matches!(command, RemoteCommand::Play(_)) {
                player.play().await?;
            } else {
                player.pause().await?;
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

#[cfg(test)]
mod tests {
    use super::*;

    const PHONE: &str = "AA:BB:CC:DD:EE:0F";

    fn objects(paths: &[(&str, &str)]) -> Objects {
        let mut objects = Objects::new();
        for (path, interface) in paths {
            objects
                .entry(path.to_string())
                .or_default()
                .insert(interface.to_string(), HashMap::new());
        }
        objects
    }

    #[test]
    fn the_phones_player_and_transport_are_found_below_it() {
        let objects = objects(&[
            ("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F", "org.bluez.Device1"),
            (
                "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F/player1",
                MEDIA_PLAYER,
            ),
            (
                "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F/player0",
                MEDIA_PLAYER,
            ),
            ("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F/sep1/fd0", TRANSPORT),
            (
                "/org/bluez/hci0/dev_11_22_33_44_55_66/player0",
                MEDIA_PLAYER,
            ),
        ]);
        assert_eq!(
            object_below(&objects, PHONE, MEDIA_PLAYER).as_deref(),
            Some("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F/player0")
        );
        assert_eq!(
            object_below(&objects, "aa:bb:cc:dd:ee:0f", TRANSPORT).as_deref(),
            Some("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F/sep1/fd0")
        );
    }

    #[test]
    fn another_phone_or_the_device_itself_is_not_it() {
        let objects = objects(&[
            ("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F", MEDIA_PLAYER),
            (
                "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F1/player0",
                MEDIA_PLAYER,
            ),
            (
                "/org/bluez/hci0/dev_11_22_33_44_55_66/player0",
                MEDIA_PLAYER,
            ),
        ]);
        assert_eq!(object_below(&objects, PHONE, MEDIA_PLAYER), None);
    }

    #[tokio::test]
    async fn commands_are_queued_without_waiting() {
        let (commands, mut receiver) = mpsc::unbounded_channel();
        let remote = DbusRemote { commands };
        remote.pause(PHONE);
        remote.play(PHONE);
        remote.full_volume(PHONE);
        assert_eq!(
            receiver.recv().await,
            Some(RemoteCommand::Pause(PHONE.into()))
        );
        assert_eq!(
            receiver.recv().await,
            Some(RemoteCommand::Play(PHONE.into()))
        );
        assert_eq!(
            receiver.recv().await,
            Some(RemoteCommand::FullVolume(PHONE.into()))
        );
    }
}
