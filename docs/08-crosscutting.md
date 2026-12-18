# 08 Cross-cutting Concepts

This section describes architectural principles, patterns, and technologies that apply across multiple system components, ensuring consistency, maintainability, and reliability.

## 8.1 Logging and Monitoring

### Centralized Logging
- **Framework**: Rust backend uses `tracing` with compact text output, both to stdout (so systemd's journal gets it) and to `backend.log`
- **Flutter Frontend**: Uses `package:logging`; lines go to DevTools (`dart:developer`), to an in-memory buffer for the log viewer and to the file named by `CARNINE_LOG_PATH` (`/var/log/carnine/frontend.log` on the Pi). Forwarding to the backend is not implemented
- **Aggregation**: All logs collected in `/var/log/carnine/`. The backend caps its own `backend.log` at 50 MB and then moves it to `backend.log.1` (no `logrotate` needed, #59)
- **Levels**: ERROR, WARN, INFO, DEBUG, TRACE, set by `[logging] level` (default `info`, an `EnvFilter` expression); DEBUG/TRACE can be enabled in production for troubleshooting

### Health Monitoring
- **Backend Health Checks**: No gRPC health service. systemd restarts a failed service (`Restart=on-failure`), the frontend detects a lost or frozen backend through a heartbeat (`backend_heartbeat.dart`: every 5 s a `GetServiceVersion` call with a 3 s deadline) and shows a connection banner (#58); the long-lived gRPC channels run without HTTP/2 keepalive, and the UI reports its readiness with `SystemService.ReportUiReady`
- **System Metrics**: CPU temperature, load and disk usage, sampled inside the backend (`system_metrics.rs`, no Node/Prometheus) and served by `SystemService.GetSystemMetrics`/`StreamSystemMetrics`. RAM and CAN status are not collected yet
- **Alerting**: Critical errors are displayed on the UI and logged; user is notified directly rather than via external channels

## 8.2 Error Handling and Resilience

### Exception Handling
- **Rust Backend**: `Result<T, E>`, mostly with `anyhow` inside the backend and `tonic::Status` at the gRPC boundary (`NOT_FOUND`, `INVALID_ARGUMENT`, `UNAVAILABLE`, `PERMISSION_DENIED`, … as each RPC documents in `carnine.proto`). There is no panic hook: a panic that ends the process makes systemd start the backend again after 1 s (`Restart=on-failure`, `RestartSec=1`), well within the 3 s the power supply's watchdog waits for a sign of life
- **Flutter Frontend**: try-catch blocks with user-friendly error dialogs; a lost backend shows the connection banner (§8.1)
- **Recovery Strategies**: Hardware that is missing or goes away does not stop the backend; it runs on and reports the part as unavailable (see Fault Tolerance)

### Fault Tolerance
What the backend does when a part fails, as built:
- **Audio output**: `RetryingAudioEngine` keeps the backend running without a sound card and reports `AUDIO_OUTPUT_UNAVAILABLE`/`AVAILABLE` (#56)
- **Power supply**: the backend sends its sign of life (`+`) while it runs; if it stops, the supply cuts the Pi after about 3 s. A line that vanished or failed is opened again every 3 s. `POWEROFF` from the supply shuts the Pi down; `$` tells the supply when the Pi is about to power off (docs/23)
- **IO board, GPIO and CAN**: a MCP23017 that does not answer, the reverse gear line or its CAN interface is tried again every 5 s; a CAN message that stops coming makes the gear unknown, never out; the current values go onto the chip when it is back
- **MQTT broker** (#134): the connection is tried again after 1 s, then with growing waits up to 30 s; meanwhile the MQTT controls are unavailable. A reconnect sends nothing to the devices, it only subscribes again (ADR-040)
- **Optional parts**: Bluetooth, the voice and the power supply can be missing; the backend runs on without them and reports them as unavailable
- **GPS receiver**: a receiver that is missing or unplugged is tried again every 3 s; without a fix (RMC `V`, receiver gone, 5 s without an RMC) the position stream reports no fix instead of the last position (#406, [07](07-deployment.md#gps-receiver))
- **Music files**: a track ffmpeg cannot decode (missing, broken, stick not mounted) is reported as a player error with its path and skipped; after one full round of failures in a row (one try with repeat-track) the player stops instead of looping; Play or any other command tries again. A broken announcement file ends like a finished one, so the music comes back (#404)
- **Resume state**: if restoring the last playlist fails at start, the backend logs it and starts without it; the state is kept for the next start (#401). Auto-play that cannot start leaves the playlist loaded and paused
- **Database migration**: each schema step runs in one transaction, so a power cut during an update leaves the last complete version (#403)
- **Configuration** (#410): a wrong file does not stop the start, because in the car a refused start ends in a restart loop until the power supply cuts the Pi. A drop-in that cannot be read or makes the configuration invalid is left out and the backend starts with the others; if `config.toml` itself cannot be used, it runs on its built-in defaults with the drop-ins over them (safe mode). Each file left out is in the log and in `GetInstallSettings`; the start fails only when not even the built-in defaults work. An unknown `[media] resume_mode` is not even a wrong file: it falls back to `restore_paused` with a warning (#402). See [8.6](#a-wrong-file-at-start) and [07](07-deployment.md#configuration-and-drop-ins)
- **Frontend gRPC calls**: retries in fixed steps (for `ReportUiReady`: 250 ms, 500 ms, 1 s, then every 2 s); streams are opened again after a backend restart
- **Power interruptions**: state that must survive (playlists, resume, settings) is in SQLite; the hard power loss itself is a risk (11)
- **CAN Bus**: only the reverse gear is read so far (above); telemetry is planned

## 8.3 Security

### Authentication and Authorization
- **On-device IPC**: Frontend/backend over Unix domain socket; no user login flow on the device itself
- **Socket access**: the socket `/run/carnine/carnine.sock` has mode `0600` and lies in a directory only the user `carnine` can enter (`RuntimeDirectoryMode=0700`); only the backend's user can talk to it. The TCP listener (`[server] tcp_address`, for development) has no authentication and is off by default
- **Exit password**: "Exit" in the settings and the expert page ask for a password; the backend keeps only its Argon2id hash
- **Network endpoints**: the backend opens no network endpoint of its own today. A rule for remote control from the LAN (authentication, only from the local network) is a goal, not built
- **Network Security, as the image ships**: there is no firewall; SSH is on with password login for the user `pi` (the image warns about the default password); avahi announces the device in the LAN. Hardening is an open risk (11)
- **Outgoing**: the clock sync (systemd-timesyncd, NTP) when a network is there, and the optional traffic feed of the Autobahn GmbH (off by default, fetched by the frontend)
- **MQTT broker** (#134, ADR-040, only if configured): plain MQTT 3.1.1 without TLS, user and password optional and sent in clear text; the password is not given out: the expert page does not know the `[mqtt]` keys, and the configuration's debug output shows it as `<hidden>`. With `publish_controls` commands from the broker switch the controls like a touch; retained commands are ignored. Who may send them is decided by the broker's access control alone
- **Updates on request** (#148, ADR-027): outgoing to the GitHub API and release downloads over TLS, only at start and on request; installed only when `SHA256SUMS` carries a valid minisign signature of the main or emergency key; the root helper is reachable for `carnine` only through one polkit rule (§8.8)
- **Bluetooth pairing** (#225): only in a window the driver opens, by comparing a six-digit code on screen and phone; Just Works, PIN and passkey entry refused, Secure Connections on (not `only`, #327); services only for paired phones and only A2DP/AVRCP ([28](28-music-from-phone.md))

### Data Protection
- **Sensitive Data** (planned): Vehicle telemetry encrypted at rest using AES-256. Today no telemetry is stored
- **Input Validation**: All gRPC messages validated against protobuf schemas
- **Secure Boot**: Evaluate hardware/boot-chain support; treat as a hardening goal, not as a guaranteed baseline

## 8.4 Performance and Resource Management

### Resource Constraints
- **Memory**: <200MB RAM usage target; no memory leaks (Rust guarantees)
- **CPU**: <20% average load; the speech synthesis runs on its own core (`[voice] cpu`, default 3) so the map and the audio are not held up
- **Storage**: <1GB app data; compressed logs and media cache

### Optimization Patterns
- **Async Processing**: Tokio runtime for non-blocking I/O
- **Caching**: the map library caches rendered tiles on disk (`vector_map_tiles` in `/tmp/.vector_map`, §8.11); the spoken texts are cached as WAV files in `/run/carnine/voice`. SQLite holds the media library, playlists, resume state and the driver settings; installation values live in TOML (§8.6)
- **Lazy Loading**: UI components loaded on-demand to reduce startup time

## 8.5 Communication Protocols

### Inter-Process Communication
- **gRPC**: Primary IPC between frontend/backend; protobuf for type safety
- **Unix Domain Sockets**: Local communication for security and performance
- **CAN Bus**: SocketCAN, raw socket with a kernel filter; today only the reverse gear (#137, ADR-036), the backend only listens. Vehicle telemetry is planned: `CarnineService.GetCanData` exists in the contract but returns a fixed placeholder value; bitrate and adapter depend on the vehicle

### External Interfaces
- **Map tiles**: read locally from MBTiles, no network needed
- **Routing**: Valhalla, running locally on the device
- **Bluetooth** (#225): BlueZ and bluez-alsa over D-Bus (zbus); the phone's music is captured from bluealsa's ALSA PCM into the backend's mixer, its buttons go over AVRCP ([28](28-music-from-phone.md))
- **MQTT** (#134): `rumqttc` to one broker in the LAN for controls with `chip = "mqtt"` and Home Assistant discovery (ADR-040)
- **HTTPS**: GitHub's REST API and release downloads for the update on request (#148, ADR-027)

## 8.6 Configuration Management

### Configuration Sources
- **Static Config**: the backend is built with `resources/config/carnine.toml` compiled in; it is used only when `config.toml` cannot be (safe mode, below)
- **Runtime Config**: TOML file at `/etc/carnine/config.toml` for the installation values (set once per car), followed by the drop-ins in `/etc/carnine/config.d/*.toml` in name order. `99-ui.toml` (expert page) and `30-exit-password.toml` are written by the backend
- **Driver settings**: kept in SQLite, not in TOML: camera (`camera_settings`), switches and sliders (`control_state`), Bluetooth on/off (`bluetooth_state`), voice and lane display (`navigation_state`), page and language (`ui_state`). The volume has its own state file
- **Repository Template**: `resources/config/carnine.toml` and `resources/config/config.d/` are the versioned examples and image-install source
- **Environment Variables**: Only for deployment-specific overrides: `CARNINE_CONFIG`, `CARNINE_LOG_DIRECTORY`, `CARNINE_DATABASE_PATH`, `CARNINE_SOCKET_PATH`, `CARNINE_SOCKET_MODE`, `CARNINE_TCP_ADDRESS` (`carnine-backend --help` lists them)

### When a change takes effect
- **Installation values**: only when the backend starts. There is no hot reload of the TOML files
- **Driver settings**: at once; each service saves its own and applies it
- **Feature Flags**: Runtime toggles for experimental features (none exist yet)

### A wrong file at start
- The files are read one by one (#410): all together when the result is valid; otherwise each drop-in in name order as long as the configuration stays valid with it. A file left out gets another try once the others are in, in case it needs a later one.
- `config.toml` unusable: the built-in defaults take its place, the drop-ins go over them the same way (**safe mode**).
- The log names each file left out with the reason (`configuration drop-in left out: ...`, `configuration file unusable, running on the built-in defaults ...`). `ConfigService.GetInstallSettings` carries them as `config_problems` and `safe_mode`; the expert page already shows a `99-ui.toml` left out, the global notice for all others follows with #411.
- The start fails only when not even the built-in defaults give a valid configuration, e.g. with a broken `CARNINE_*` override.

### UI Configuration Changes
- The Flutter UI never writes `/etc/carnine/config.toml` directly.
- The expert page reads the installation values with
	`ConfigService.GetInstallSettings` (schema, value, source, "waits for a
	restart") and saves them with `SaveInstallSettings` (#138).
- `SaveInstallSettings` needs the exit password, checks the new values on top
	of the configuration that is active (files left out at start stay left out)
	and writes nothing when the result would be invalid (`INVALID_ARGUMENT`).
	Otherwise it writes `config.d/99-ui.toml` and keeps the previous file as
	`99-ui.toml.bak`. The values take effect when the backend
	starts again.
- `SystemService.SetExitPassword` writes `config.d/30-exit-password.toml` and
	applies at once.
- `UpdateConfiguration` was removed on 2026-11-20 (#192).
- Secrets are not stored in the repository configuration template, and
	`GetInstallSettings` never returns one.

## 8.7 Testing and Quality Assurance

### Unit Testing
- **Rust**: `cargo test`; hardware is replaced by fakes (for example a listening thread instead of the sound card in the queue tests). CI measures line coverage with `cargo llvm-cov` (89.8 % on 2026-11-15, test modules included)
- **Flutter**: Widget tests and unit tests with hand-written fakes (`test/fakes/`) and `fake_async`. CI measures line coverage with `flutter test --coverage` (88.1 % on 2026-11-15, generated gRPC code in `lib/lib/` left out)
- **Coverage report**: in the job overview of each CI run and as the artifacts `coverage-backend` and `coverage-frontend` (30 days); no threshold, it never fails a build. Running it locally: `resources/tools/coverage/README.md`

### Integration Testing
- **End-to-End** (planned): Automated tests on target hardware. Today the checks on the Pi are done by hand and recorded in the pull request or issue
- **CAN Simulation**: the reverse gear's CAN tests run against a virtual `vcan0` (`resources/tools/can/vcan-test.sh`, in a user namespace without root; in CI with `sudo`)

### Continuous Integration
- **Build Pipeline**: GitHub Actions (`.github/workflows/ci.yml`): backend `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`; frontend `flutter analyze` and `flutter test`; shellcheck and tests for the image scripts, the package checksums, the frontend package (start order and boot logo handover, ADR-026), the trade fair setup and the release scripts (#148); the tests of the demo tools, the ivi-homescreen SBOM script and the speech trial tools (Python); a native arm64 release build; an SBOM of our own dependencies (`Cargo.lock`, `pubspec.lock`) with syft, checked with grype, which fails only on a Critical finding that has a fix (#41, accepted findings in `.grype.yaml`)
- **Code Quality**: Clippy (Rust), Flutter analyze. No pre-commit hooks in the repository

## 8.8 Deployment and Updates

### Ways to update

- **Packages by hand**: `deploy_pi.sh` or `apt install ./*.deb` over SSH
- **New SD-card image**: for kernel, overlays, `config.txt` and when nothing else helps
- **Update on request** (#148, from 0.25.0): the backend installs signed GitHub releases (details: 07-deployment.md, "Updates on request from GitHub releases"; decision: ADR-027)
- **Map data**: `carnine-install-maps`, not through releases (several GB)

### Update on request

- **Never automatic**: the backend checks once after start and on request; download and install only on request (`SystemService` calls `CheckForUpdate`, `DownloadUpdate`, `InstallUpdate`, status as a stream)
- **Not while driving**: refused while the GPS receiver reports more than 1.5 m/s
- **Validation**: `SHA256SUMS` signed with minisign (main or emergency key), the signed comment names the release (`carnine2 X.Y.Z`), every package matches its checksum. Checked after the download by the backend and again by the root helper on its own copies before apt runs
- **Whole packages**: backend and frontend in every release, Valhalla and the voice only when changed; no delta updates, no A/B partitions
- **Power**: the power supply goes into service mode during the install, so its watchdog does not switch the Pi off while the backend is replaced

### Rollback Strategy
- **From the cache**: the last `keep_versions` releases (default 2, the installed one included) stay in `/var/cache/carnine/update/`; installing one of them goes back. An older release is never taken from GitHub
- **Failed install**: reported with the end of apt's output. There is no automatic rollback; going back is a request like any install, or by hand
- **Manual**: SSH access for emergency recovery; a new image when both release keys are lost

## 8.9 Internationalization (i18n)

### Language Support
- **Primary**: German (de) with English (en) fallback
- **Implementation**: The frontend has its own lookup in `lib/l10n/` with 15 languages (`lib/l10n/translations/`). The backend sends codes and event types for most things; some texts come from the backend in the requested language: the labels of the expert page (#217) and the spoken lane hints (German and English, docs/26)
- **Date/Number Formats**: Locale-aware formatting for vehicle data display

## 8.10 UI/UX Design Workflow

### Design Template Source
- **Tool**: Stitch
- **Project**: https://stitch.withgoogle.com/projects/11236860998423822860
- **Rule**: Stitch project is the source of truth for screens, components, spacing, and visual hierarchy.

### Handoff to Flutter
- **Implementation**: Flutter UI implementation follows approved Stitch templates.
- **Change Process**: Significant UI changes are first updated in Stitch, then implemented in Flutter.

### Deviation: One Accent in the Settings
- The Stitch templates (`docs/stitch_car_pc/`) use `secondary` (magenta) as
  a second accent. In the settings only `AppColors.primary` is used: every
  area tile, every area header and the System tile "Exit" (#310,
  2026-12-07). Two further accents looked foreign next to the cyan of the
  rest of the interface.
- `AppColors.error` is kept for errors (thermal warning, error messages),
  not for actions; "Exit" is guarded by its password instead.

## 8.11 Map Style

The maps page draws the MBTiles vector tiles with
`src/frontend/assets/maps/style_carnine_dark.json`, rendered by
`vector_map_tiles` and `vector_tile_renderer` 6.1 through `local_map`. Since
0.9.5 (`local_map-v0.6.0`) both come from forks pinned to commits in the
`dependency_overrides` of `src/frontend/pubspec.yaml`: the tiles are rendered
for the map rotation rounded to 45° steps (`labelRotationStep: 45` in
`maps_content.dart`), so labels are never upside down when the map follows
the heading (flutter_local_map #1). Measured on the Pi 4 (jeep-pi,
2026-09-30): 0–5 instead of 0–1 frames over 100 ms per drive and about
30 MB more resident. If that hurts, the one line `labelRotationStep` in
`maps_content.dart` switches it off again.

### Field Names in the Tiles
- The Hessen tiles are built with tilemaker in the OpenMapTiles schema, and
  names are stored **only as `name:latin`**. There is no `name` field.
- A text field of `{name}` therefore draws nothing. Until 2026-09-25 this is
  why the map showed not a single place, street or water name (#28).
- Labels use `["coalesce", ["get", "name:latin"], ["get", "name"]]`, so tiles
  that do carry `name` also work.
- To see what a tile really contains, decode one tile from the MBTiles file.
  The `vector_layers` list in the metadata can be incomplete.

### Style ID, Version and the Tile Cache
`vector_map_tiles` caches two things in `/tmp/.vector_map`, and both outlive
the app:

| Cache | Files | Key |
|---|---|---|
| Tile data, filtered for a style (only the layers and fields it uses) | `*.pbf` | tile and style `id` |
| Rendered tiles | `*.png` | style `id` and `metadata.version`, e.g. `carnine-dark-2-v3-…` |

A changed style that keeps both gets old cached data or old images. It then
looks like the previous one, although the log reports the new layer count
("Style aktiv: N Ebenen"). This happened twice on 2026-09-25: first with the
names, then with a colour-only change that did not show up on the panel at
all.

- **Every change** to the style: raise `metadata.version` (currently `3`).
- **Changes to layers, filters or queried fields:** also raise the number
  in `id` (currently `carnine-dark-2`).
- Both apply on the Pi too; without them an update keeps showing the old
  cached tiles until they expire.

### Supported Style Features
`vector_tile_renderer` 6.1 understands `get`, `has`, `coalesce`, `match`,
`case`, `step`, `interpolate`, `zoom`, comparisons, `in`/`!in` and
`all`/`any`. `line-dasharray` is not supported.

### Colour Rules
- The map background is `AppColors.surfaceContainer` (`#191919`), set both
  in the style and as `MapLayerStyle.backgroundColor`. It is lighter than the
  app's `surface`, because the 7-inch Waveshare panel shows nothing darker
  than a mid dark grey: on 2026-09-25 areas that looked fine on a desktop
  monitor were nearly invisible on the panel. Judge colours on the panel,
  not on the monitor.
- Roads and areas are never cyan or magenta. `AppColors.primary` marks the
  route and the own position, and `AppColors.secondary` marks the
  destination; both must stay the brightest things on the map.

### Checking a Change
- Locally with `./run_wsl.sh` (07-deployment.md §3.4). WSLg renders in
  software, so this judges appearance only, not speed.
- Speed on the Pi with the map in navigation mode and music playing, logged
  by `~/freeze/watch.log`. Reference from 2026-09-25 with `carnine-dark-2`
  (32 layers), which matches the old 21-layer style:
  - about 3350 commits per minute
  - no lost page flips
  - homescreen at about 72 % of one core
  - load 1.6–1.8, 37–38 °C, no throttling
