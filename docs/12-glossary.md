# 12 Glossary

Key terms used throughout the architecture documentation.

| Term | Definition |
|------|------------|
| **A/B Update** | Update strategy with two system partitions, enabling rollback if a new version fails. |
| **A2DP** | Bluetooth profile for streaming audio; the phone plays its music to the car PC over it (docs/28). |
| **ADR** | Architecture Decision Record: documented technical decision with context, alternatives, and consequences. |
| **Arc42** | Template structure used to document software architecture in a consistent way. |
| **AuPrV1_1** | The car power supply board: switches the Pi on with the ignition, watches its sign of life and cuts the power after shutdown (docs/23). |
| **AVRCP** | Bluetooth profile for remote control of a player: play, pause, next, previous and the track shown on the media page. |
| **BlueZ / bluez-alsa** | The Linux Bluetooth stack (D-Bus API) and the bridge that makes a Bluetooth audio stream an ALSA device. |
| **CAN Bus** | Vehicle communication bus used to transport telemetry and control messages between ECUs. |
| **CarPC** | The in-vehicle computer system described in this documentation. |
| **Delta Update** | OTA update containing only changed parts between software versions to reduce download size. |
| **Drop-in** | A `*.toml` file in `/etc/carnine/config.d/` read after `config.toml` in name order; it overrides single values without touching the main file (e.g. `99-ui.toml` from the expert page). |
| **emb / emb_cli** | Build tool that cross-builds the Flutter frontend for ivi-homescreen on the Pi (ADR-020). |
| **Flutter** | UI framework used for the frontend application in this project. |
| **gRPC** | Typed RPC framework using Protocol Buffers, used for frontend-backend communication. |
| **Heartbeat** | Periodic liveness signal between components to detect disconnects quickly. |
| **Home Assistant discovery** | Convention by which a device announces itself at an MQTT broker with a config under `homeassistant/.../config`; the backend reads it for other devices and writes it for its own controls (ADR-040). |
| **I2C** | Two-wire bus; here it drives the MCP23017 of the IO board (relays of the page "Controls"). |
| **IPC** | Inter-process communication between frontend and backend processes on the same device. |
| **ivi-homescreen** | Flutter embedder that runs the frontend directly on DRM/KMS without a desktop (ADR-020). |
| **KL15** | Terminal 15, the switched ignition line of the car; the power supply starts the Pi on it. |
| **MapLibre Native** | Map renderer the frontend can use instead of flutter_map, as a platform view (`CARNINE_MAP_RENDERER`, #270). |
| **MBTiles** | SQLite file with map tiles; the map is read from it on the device, no network needed. |
| **MCP23017** | 16-pin I²C port expander on the IO board; its pins switch the relays of the page "Controls". |
| **MQTT** | Lightweight publish/subscribe protocol over a broker; here the way to home automation devices on the page "Controls" (#134, ADR-040). |
| **NMEA** | Text protocol of GPS receivers; the backend reads position and time from the GPS mouse in it. |
| **OTA** | Over-the-air update mechanism for deploying software updates via network connection. |
| **Protocol Buffers (Protobuf)** | Interface definition and binary serialization format used by gRPC. |
| **RPi4** | Raspberry Pi 4, the target hardware platform for this system. |
| **RS232 / serial line** | Serial interface; the power supply talks over USB serial or the Pi's UART (`/dev/powersupply`), the GPS mouse over USB serial (`/dev/gps`). |
| **SocketCAN** | Linux CAN networking subsystem used to access CAN interfaces. |
| **Stitch** | UI/UX design tool used as source of truth for screen and component templates. |
| **Tokio** | Rust async runtime used in the backend for concurrent I/O and task scheduling. |
| **Unix Domain Socket (UDS)** | Local IPC socket type used as preferred transport for gRPC on-device communication. |
| **Valhalla** | Open-source routing engine; runs locally on the device and calculates the routes. |
