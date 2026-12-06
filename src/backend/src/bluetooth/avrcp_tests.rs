use zbus::zvariant::Value;

use super::*;

const PHONE: &str = "AA:BB:CC:DD:EE:0F";
const PLAYER: &str = "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F/player0";

fn owned(value: Value<'_>) -> OwnedValue {
    value.try_into().unwrap()
}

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

fn player_properties(status: &str) -> Properties {
    let track: HashMap<&str, Value<'_>> = HashMap::from([
        ("Title", Value::from("Hier kommt Alex")),
        ("Artist", Value::from("Die Toten Hosen")),
        ("Album", Value::from("Ein kleines bisschen Horrorschau")),
        ("Duration", Value::from(272_000u32)),
        ("TrackNumber", Value::from(3u32)),
    ]);
    HashMap::from([
        ("Status".to_string(), owned(Value::from(status))),
        ("Position".to_string(), owned(Value::from(61_500u32))),
        ("Track".to_string(), owned(Value::from(track))),
    ])
}

#[test]
fn the_phones_player_and_transport_are_found_below_it() {
    let objects = objects(&[
        ("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F", "org.bluez.Device1"),
        (
            "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F/player1",
            MEDIA_PLAYER,
        ),
        (PLAYER, MEDIA_PLAYER),
        ("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F/sep1/fd0", TRANSPORT),
        (
            "/org/bluez/hci0/dev_11_22_33_44_55_66/player0",
            MEDIA_PLAYER,
        ),
    ]);
    assert_eq!(
        object_below(&objects, PHONE, MEDIA_PLAYER).as_deref(),
        Some(PLAYER)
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

#[test]
fn a_player_path_names_its_phone() {
    assert_eq!(address_in_path(PLAYER).as_deref(), Some(PHONE));
    assert_eq!(
        address_in_path("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_0F").as_deref(),
        Some(PHONE)
    );
    assert_eq!(address_in_path("/org/bluez/hci0"), None);
    assert_eq!(address_in_path("/org/bluez/hci0/dev_XX/player0"), None);
}

#[test]
fn the_track_comes_from_the_players_properties() {
    let track = track_from(PHONE, &player_properties("playing"));
    assert_eq!(
        track,
        PhoneTrack {
            address: PHONE.into(),
            title: "Hier kommt Alex".into(),
            artist: "Die Toten Hosen".into(),
            album: "Ein kleines bisschen Horrorschau".into(),
            duration_ms: 272_000,
            position_ms: 61_500,
            status: "playing".into(),
        }
    );
    // A phone that tells nothing gives an empty track, not an error.
    assert_eq!(
        track_from(PHONE, &Properties::new()),
        PhoneTrack {
            address: PHONE.into(),
            ..PhoneTrack::default()
        }
    );
}

fn with_players(players: &[(&str, &str)]) -> Objects {
    let mut objects = Objects::new();
    for (path, status) in players {
        objects
            .entry(path.to_string())
            .or_default()
            .insert(MEDIA_PLAYER.to_string(), player_properties(status));
    }
    objects
}

#[test]
fn the_preferred_phone_then_the_playing_one_is_talked_to() {
    let objects = with_players(&[
        ("/org/bluez/hci0/dev_11_22_33_44_55_66/player0", "paused"),
        (PLAYER, "playing"),
    ]);
    assert_eq!(
        choose_player(&objects, None),
        Some((PLAYER.to_string(), PHONE.to_string()))
    );
    assert_eq!(
        choose_player(&objects, Some("11:22:33:44:55:66")),
        Some((
            "/org/bluez/hci0/dev_11_22_33_44_55_66/player0".to_string(),
            "11:22:33:44:55:66".to_string()
        ))
    );
    // Nobody plays: the lowest.
    let objects = with_players(&[
        (PLAYER, "paused"),
        ("/org/bluez/hci0/dev_11_22_33_44_55_66/player0", "stopped"),
    ]);
    assert_eq!(
        choose_player(&objects, None)
            .map(|(_, address)| address)
            .as_deref(),
        Some("11:22:33:44:55:66")
    );
    assert_eq!(choose_player(&Objects::new(), None), None);
}

#[tokio::test]
async fn commands_are_queued_without_waiting() {
    let (commands, mut receiver) = mpsc::unbounded_channel();
    let remote = DbusRemote {
        commands,
        connection: None,
        tracks: broadcast::channel(1).0,
    };
    remote.pause(PHONE);
    remote.play(PHONE);
    remote.control(PhoneCommand::Next, None);
    remote.stop(PHONE);
    remote.full_volume(PHONE);
    let expected = [
        RemoteCommand::Control {
            command: PhoneCommand::Pause,
            address: Some(PHONE.into()),
        },
        RemoteCommand::Control {
            command: PhoneCommand::Play,
            address: Some(PHONE.into()),
        },
        RemoteCommand::Control {
            command: PhoneCommand::Next,
            address: None,
        },
        RemoteCommand::Control {
            command: PhoneCommand::Stop,
            address: Some(PHONE.into()),
        },
        RemoteCommand::FullVolume(PHONE.into()),
    ];
    for command in expected {
        assert_eq!(receiver.recv().await, Some(command));
    }
    assert_eq!(remote.track(None).await.unwrap(), None, "no bus, no track");
}
