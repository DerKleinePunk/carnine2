//! Bluetooth for music from the phone (#225): pairing with passkey
//! comparison in a window the driver opens, the paired phones, and later
//! the phone as a sound source and AVRCP.
//! Plan: flutter_local_map docs/plan-musik-vom-handy.md.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;
use tracing::{info, warn};

use crate::config::BluetoothConfig;
use crate::database::{Database, SavedBluetoothState};
use crate::media_player::MediaPlayer;

pub mod api;
pub mod avrcp;
pub mod bluealsa;
pub mod capture;
pub mod dbus;
pub mod manager;
pub mod pacer;
pub mod phone_audio;
pub mod service;

#[allow(unused_imports)]
pub use manager::{
    BluetoothError, BluetoothEvent, BluetoothHandle, FailReason, Saved, Settings, Status,
};

/// Limit for each BlueZ call; bluetoothd answers in milliseconds when it
/// is well.
const CALL_TIMEOUT: Duration = Duration::from_secs(5);
/// Limit for reconnecting the last phone at start; a phone out of reach
/// takes BlueZ several seconds to give up on.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

pub fn settings(config: &BluetoothConfig) -> Settings {
    Settings {
        name: config.name.trim().to_owned(),
        pairing_window: Duration::from_secs(u64::from(config.pairing_window_seconds)),
        max_paired_devices: config.max_paired_devices,
        call_timeout: CALL_TIMEOUT,
        connect_timeout: CONNECT_TIMEOUT,
    }
}

fn saved_from(state: SavedBluetoothState) -> Saved {
    Saved {
        enabled: state.enabled,
        last_device: state.last_device,
    }
}

fn state_from(saved: &Saved) -> SavedBluetoothState {
    SavedBluetoothState {
        enabled: saved.enabled,
        last_device: saved.last_device.clone(),
    }
}

fn load(database: &Path) -> Saved {
    Database::open(database)
        .and_then(|database| database.load_bluetooth_state())
        .map(saved_from)
        .unwrap_or_else(|error| {
            warn!(error = %format!("{error:#}"), "bluetooth state not readable, using [bluetooth]");
            Saved::default()
        })
}

fn saver(database: PathBuf) -> manager::SaveFn {
    Box::new(move |saved| {
        let result = Database::open(&database)
            .and_then(|database| database.save_bluetooth_state(&state_from(saved)));
        if let Err(error) = result {
            warn!(error = %format!("{error:#}"), "bluetooth state not saved");
        }
    })
}

/// Starts Bluetooth on the system bus and returns its gRPC service. Without
/// a system bus (WSL, a container) there is no Bluetooth and the backend
/// runs on, the service saying so; without bluetoothd the manager waits for
/// its adapter to appear.
pub async fn start(
    config: &BluetoothConfig,
    database: &Path,
    player: Arc<MediaPlayer>,
) -> service::BluetoothServiceImpl {
    let without = service::BluetoothServiceImpl::new(None, config.max_paired_devices);
    let connection = match zbus::Connection::system().await {
        Ok(connection) => connection,
        Err(error) => {
            info!(%error, "bluetooth: no system bus, Bluetooth is off");
            return without;
        }
    };
    let (agent_requests, agent) = mpsc::channel(4);
    if let Err(error) = dbus::serve_agent(&connection, agent_requests).await {
        warn!(error = %format!("{error:#}"), "bluetooth: no agent, Bluetooth is off");
        return without;
    }
    let (signal_sender, signals) = mpsc::channel(32);
    dbus::spawn_signals(connection.clone(), signal_sender);
    let bluez = Arc::new(dbus::DbusBluez::new(connection.clone()));
    let mut phone = None;
    if config.a2dp {
        let remote = avrcp::DbusRemote::spawn(connection.clone());
        let playing_player = Arc::clone(&player);
        phone = Some((
            remote.clone(),
            Arc::new(move || playing_player.phone_address()) as service::PlayingPhone,
        ));
        player.set_phone_remote(Box::new(remote.clone()));
        let (pcm_sender, pcms) = mpsc::channel(16);
        bluealsa::spawn_watch(connection.clone(), pcm_sender);
        phone_audio::spawn(
            pcms,
            Arc::new(phone_audio::PlayerOutput::new(
                player,
                Some(remote),
                Some(name_lookup(Arc::clone(&bluez))),
                config,
            )),
        );
    } else {
        info!("bluetooth: music from the phone is off ([bluetooth] a2dp)");
    }
    let handle = manager::spawn(
        bluez,
        settings(config),
        config.enabled,
        load(database),
        saver(database.to_path_buf()),
        agent,
        signals,
    );
    let service = service::BluetoothServiceImpl::new(Some(handle), config.max_paired_devices);
    match phone {
        Some((remote, playing_phone)) => service.with_phone(remote, playing_phone),
        None => service,
    }
}

/// The phone's name from BlueZ, for the player state; asked from the
/// phone-audio thread, which is not one of the runtime's. The time limit is
/// made inside `block_on`: made outside, on that thread, it panics with "no
/// reactor running" (carnine-pc 04.12.2026, the phone never played).
fn name_lookup<B: api::Bluez>(bluez: Arc<B>) -> phone_audio::NameLookup {
    let runtime = tokio::runtime::Handle::current();
    Box::new(move |address| {
        let devices = runtime
            .block_on(async { tokio::time::timeout(CALL_TIMEOUT, bluez.devices()).await })
            .ok()?
            .ok()?;
        devices
            .into_iter()
            .find(|device| device.address.eq_ignore_ascii_case(address))
            .map(|device| device.name)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As in the backend: asked from a plain thread, not the runtime's.
    #[test]
    fn the_phone_name_is_found_from_a_plain_thread() {
        use crate::bluetooth::manager::tests::FakeBluez;

        let runtime = tokio::runtime::Runtime::new().unwrap();
        let fake = FakeBluez::default();
        fake.add_device("AA:BB:CC:DD:EE:0F", "Galaxy A55 5G", true);
        let lookup = runtime.block_on(async { name_lookup(Arc::new(fake)) });
        let found =
            std::thread::spawn(move || (lookup("aa:bb:cc:dd:ee:0f"), lookup("11:22:33:44:55:66")))
                .join()
                .expect("the lookup does not panic");
        assert_eq!(found, (Some("Galaxy A55 5G".to_string()), None));
    }

    #[test]
    fn settings_follow_the_configuration() {
        let config = BluetoothConfig {
            enabled: true,
            name: "  Jeep  ".into(),
            pairing_window_seconds: 90,
            max_paired_devices: 3,
            ..BluetoothConfig::default()
        };
        let settings = settings(&config);
        assert_eq!(settings.name, "Jeep");
        assert_eq!(settings.pairing_window, Duration::from_secs(90));
        assert_eq!(settings.max_paired_devices, 3);
        assert_eq!(settings.call_timeout, CALL_TIMEOUT);
        assert_eq!(settings.connect_timeout, CONNECT_TIMEOUT);
    }

    #[test]
    fn the_state_is_saved_and_read_back() {
        let path =
            std::env::temp_dir().join(format!("carnine-bluetooth-{}.sqlite3", std::process::id()));
        let _ = std::fs::remove_file(&path);
        assert_eq!(load(&path), Saved::default());
        let saved = Saved {
            enabled: Some(true),
            last_device: Some("AA:BB:CC:DD:EE:0F".into()),
        };
        saver(path.clone())(&saved);
        assert_eq!(load(&path), saved);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn an_unreadable_database_falls_back_to_the_configuration() {
        let dir =
            std::env::temp_dir().join(format!("carnine-bluetooth-dir-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // A directory is no database: nothing loaded, saving only warns.
        assert_eq!(load(&dir), Saved::default());
        saver(dir.clone())(&Saved {
            enabled: Some(true),
            last_device: None,
        });
        let _ = std::fs::remove_dir(&dir);
    }
}
