# 05 Building Block View

The Building Block View describes the static structure of the system by decomposing it into hierarchical building blocks. These building blocks represent modules, components, and their relationships. The view starts with a blackbox view of the entire system and refines into levels down to detailed components.

## Level 1: Overall System (Blackbox View)

The CarPC system runs as a standalone unit on the Raspberry Pi 4. It consists of two main building blocks:

- **Flutter Frontend**: Responsible for the user interface and interaction.
- **Rust Backend**: Handles business logic, data processing, and external interfaces.

Relationship: Communication via gRPC over a local Unix domain socket.

Next to them run helpers the backend or the frontend uses, each in its own process: a local Valhalla for routing, BlueZ and bluez-alsa for the phone ([28 – Music from the Phone](28-music-from-phone.md)), and the firmware of the car power supply ([23 – Power Supply](23-power-supply.md)).

## Level 2: Flutter Frontend (Whitebox View)

The Flutter Frontend is a Dart application. On the Pi it runs in ivi-homescreen (emb), on a PC as a Linux window ([19 – ivi-homescreen](19-ivi-homescreen-evaluation.md)).

- **Features** (`lib/features/`): `dashboard`, `maps` (map, search, routing, guidance, lane hints), `media` (player, library, playlists, the phone as a source), `camera` (reversing camera), `controls` (switches and sliders of the page "Controls", in the German UI "Technik"), `bluetooth` (pairing, paired phones) and `settings` (including the expert page and the licences).
- **State**: one controller per feature, built on Flutter's own `ChangeNotifier`; no state management package (provider, riverpod, bloc).
- **gRPC Client** (`lib/data/services/carnine_grpc_service.dart`): the one connection to the backend. When the backend restarts, the controllers open their streams again.
- **Map**: drawn by the map library local_map, with flutter_map or, when `CARNINE_MAP_RENDERER` says so, MapLibre Native as a platform view (#270).
- **Reversing camera**: the plugin video_grabber, a platform view that reads the V4L2 device itself; the backend only says when reverse gear is in and which device to use.

Relationships: Widgets listen to their controller; controllers call the gRPC client. Map and camera are the two places where the frontend draws outside Flutter's own rendering.

## Level 2: Rust Backend (Whitebox View)

The Rust Backend is a headless service executing the core logic.

- **gRPC Server** (`main.rs`, `server_transport.rs`): Serves `CarnineService`, `MediaService`, `AudioService`, `ConfigService`, `SystemService`, `NavigationService`, `CameraService`, `ControlService` and `BluetoothService` (src/proto/carnine.proto) on a Unix domain socket. A TCP listener exists only as an opt-in for development (`[server] tcp_address`, `CARNINE_TCP_ADDRESS`).
- **Media Player** (`media_player.rs`): Queue, playlists, repeat and shuffle, seek, resume after restart (each playlist keeps its own place, a loose track comes back too); publishes `PlayerEvent`s. Knows which source plays: the own music or the phone.
- **Audio Engine** (`audio_engine.rs`, `cpal_audio_engine.rs`, `audio_source.rs`, `audio_mixer.rs`, `audio_volume.rs`): Decodes with FFmpeg into a ring buffer and plays through ALSA via cpal. The mixer puts the turn announcements over the music or the phone and turns those down meanwhile; a new announcement fades out the one it replaces (#234). With four channels the announcements play only in front, and the music goes down only there. `RetryingAudioEngine` keeps the backend running without an audio device, and the player reports a missing or returning output as `AUDIO_OUTPUT_UNAVAILABLE`/`AUDIO_OUTPUT_AVAILABLE` (#56). A track counts as finished only when the buffer has played out. Volume goes through the ALSA softvol control (`amixer -M`).
- **Audio Output** (`audio_output.rs`): Picks the sound card by its ALSA name (`[audio] output_card`) before any thread runs (#48).
- **Voice** (`voice.rs`): Turns the texts of the turn announcements into speech with sherpa-onnx and a Piper voice, loaded at run time; without them the backend runs on without speech ([26 – Turn Announcements](26-turn-announcements.md)).
- **Bluetooth** (`bluetooth/`): The phone as a music source. Talks to BlueZ over D-Bus (zbus) for pairing and AVRCP, takes the audio from bluez-alsa with the `alsa` crate and paces it into the mixer; serves `BluetoothService` ([28 – Music from the Phone](28-music-from-phone.md)).
- **Media Library** (`database.rs`, `storage_events.rs`): Scans music folders and USB sticks (UDisks2 over D-Bus) into SQLite and reports progress as `LibraryEvent`s.
- **Data Storage** (`database.rs`, schema 18): SQLite for the media library, playlists and their places, resume state, UI state (page and language), navigation and voice settings, camera settings, the state of the controls and the Bluetooth switch. A database newer than the backend is refused, so a downgrade does not damage it.
- **Configuration** (`config.rs`, `install_settings.rs`, `exit_password.rs`): Loads `/etc/carnine/config.toml` and its `config.d` drop-ins and applies `CARNINE_*` overrides. A file that cannot be read or makes the configuration invalid is left out instead of stopping the start; an unusable `config.toml` gives way to the built-in defaults (#410, [08](08-crosscutting.md#a-wrong-file-at-start)). The expert page reads and changes installation values over `ConfigService`; they are written to `config.d/99-ui.toml` and take effect after a restart. The exit password is kept as an Argon2id hash in `config.d/30-exit-password.toml`.
- **Navigation** (`navigation/`): GPS mouse over NMEA (`nmea.rs`, `position.rs`), system clock from GPS (`clock.rs`), place search with FTS5 and a typo-tolerant word index (`places.rs`, `word_index.rs`), location names (`location_name.rs`), route calculation with a local Valhalla (`valhalla.rs`) that stays inside the installed countries (`border.rs`), spoken lane hints (`lane_hint.rs`) and track recording (`track.rs`).
- **Controls** (`controls.rs`): Switches and sliders of the page "Controls" (`ControlService`). Switches are pins of an MCP23017 port expander on I²C, sliders are sysfs PWM channels (e.g. the case fan); a `demo` chip keeps only the state. Devices at an MQTT broker (`chip = "mqtt"`) are controls as well. The display backlight is a hidden PWM control behind `SystemService.Get/SetDisplayBrightness`. The state is kept in the database and set again at start.
- **MQTT Link** (`mqtt.rs`, `mqtt_discovery.rs`, `mqtt_foreign.rs`, #134): One connection to the broker of `[mqtt]`. It sends what the MQTT controls are set to and follows their state topics. It reads the Home Assistant discovery configs of other devices (`discovery_id`). With `publish_controls` it announces our own controls and hands commands for them to the controls like a touch (ADR-040).
- **Reverse Gear and Camera** (`reverse_gear.rs`, `reverse_gear_can.rs`, `camera.rs`): Reverse gear from a GPIO input, a CAN message over SocketCAN or a demo source (#137), served as one status; the camera settings and the list of video devices for the frontend (`CameraService`).
- **Power Supply Link** (`power_supply.rs`, `serial_line.rs`): Talks to the car power supply AuPrV1_1 on `/dev/powersupply` (USB serial or UART), sends the sign of life, publishes its state, holds the service mode and switches the amplifier relay Rel3 (docs/23).
- **System Metrics Sampler** (`system_metrics.rs`): Reads CPU temperature, CPU utilisation and load average from `/sys` and `/proc` on a short cadence, and disk usage per filesystem on a slower one. Holds the latest snapshot for `SystemService.GetSystemMetrics` and pushes it to `StreamSystemMetrics` subscribers. Decides with hysteresis whether the CPU is overheated and serves it as `GetThermalStatus`/`StreamThermalStatus` (#70).
- **Licences** (`licenses.rs`): Reads the licence texts the packages install under `/usr/share/doc` and serves them as `SystemService.GetLicenses` (#123).
- **Updates** (`update/`, #148): Checks GitHub for a newer release (60 s after start and on request), downloads it into `/var/cache/carnine/update/`, verifies the minisign signature over `SHA256SUMS` and every package, and installs on request through the root helper `carnine-update@<version>.service` (`carnine-backend update-install`). Serves `SystemService.GetUpdateStatus`/`StreamUpdateStatus`/`CheckForUpdate`/`DownloadUpdate`/`InstallUpdate` (ADR-027).
- **Process plumbing** (`systemd_notify.rs`, `size_capped_log.rs`, `stream_stop.rs`): readiness and watchdog for systemd, the log file with its size cap, ending the streams at shutdown.
- **CAN-Bus Handler** (planned): `CarnineService.GetCanData` returns a fixed placeholder today; the only CAN code so far reads the reverse gear (see above). Prepared: pins for an MCP2515 on SPI0 with its interrupt on GPIO 25 ([24 – CAN Adapter](24-can-adapter-mcp2515.md)); the adapter itself depends on the vehicle.

Relationships: The gRPC server connects to the frontend and delegates to the other blocks. The audio engine, media library, Bluetooth, navigation, controls, reverse gear and power supply link access hardware (sound card, USB storage, Bluetooth adapter, GPS mouse, I²C and PWM, GPIO, serial line). The MQTT link is the controls' way to an MQTT broker in the LAN.

Who switches which relay: the backend switches the pins of the MCP23017 directly over I²C, and the amplifier relay Rel3 on the power supply with the commands `3` and `6`. The other relays of the power supply (the Pi's own power) are switched by its firmware alone.

## Level 3: Detailed Components (Examples)

- **Navigation Service** (`navigation/service.rs`): Serves `NavigationService`; calculates routes with Valhalla, searches places, streams positions, prepares and plays the spoken announcements, keeps the voice settings.
- **Media Library** (`database.rs`, `media_player.rs`): Indexes local media and plays it.
- **Settings**: Two kinds, kept in two places.
  - *Installation values* (set once per car: audio output, reverse gear source, power supply, …) live in TOML: `carnine.toml` plus the drop-ins in `config.d`. The expert page changes them with `ConfigService.SaveInstallSettings`, which checks the whole configuration with the new values, keeps the previous file as `99-ui.toml.bak` and needs the exit password. They take effect after a restart of the backend.
  - *Driver settings* (camera, voice, controls, Bluetooth on/off, page and language) live in SQLite and are saved by the service they belong to; they take effect at once. The volume has its own state file `/var/lib/carnine/audio-volume`.

This level can be further refined depending on implementation complexity.
