# 09 Architecture Decisions

Record important decisions made during the design process, including alternatives and rationale.

## ADR-001: Technology Stack - Flutter Frontend + Rust Backend

**Status:** Accepted

**Context:**
The CarPC project requires a modern UI with hot-reload capability for rapid development, combined with high-performance backend processing for vehicle telemetry, CAN-bus communication, and media handling. The system runs on resource-constrained hardware (Raspberry Pi 4) and must handle real-time data streams.

**Decision:**
Use Flutter (Dart) for the frontend UI and Rust for the backend business logic. Communication between them via gRPC.

**Rationale:**
- **Flutter**: Hot-reload enables faster iteration; cross-platform widget library; strong type safety in Dart; can easily port to mobile later
- **Rust**: Memory safety without garbage collection; excellent performance for real-time tasks; strong ecosystem for systems programming (CAN, async I/O)
- **Separation of concerns**: Clear boundary between UI and business logic enables independent testing and deployment

**Alternatives considered:**
- Qt/C++ for both frontend and backend – would require more boilerplate; less rapid development cycle
- Python backend – insufficient performance for real-time CAN processing and concurrent connections
- Web-based frontend (React/Vue) – adds unnecessary complexity on embedded Linux; Flutter provides better control

**Consequences:**
- Requires learning both Dart and Rust; increased initial development time
- Need to maintain IPC layer (gRPC) between processes
- Better long-term maintainability and testability

---

## ADR-002: Inter-Process Communication - gRPC over Unix Domain Socket

**Status:** Accepted

**Context:**
Frontend (Flutter) and backend (Rust) run as separate processes. Need a reliable, strongly-typed communication mechanism with good performance and minimal latency.

**Decision:**
Use gRPC with Protocol Buffers for IPC, primarily over Unix domain sockets (fallback to TCP loopback).

**Rationale:**
- **Strong typing**: Proto definitions auto-generate client/server stubs in both languages; compile-time checking
- **Performance**: Binary serialization (Protocol Buffers) is faster than JSON
- **Streaming support**: gRPC streaming enables real-time data flows (e.g., vehicle telemetry updates)
- **Unix domain sockets**: Lower latency than TCP; no network stack overhead; filesystem-based security
- **Maturity**: Proven in production; libraries available for both Dart (gRPC Dart) and Rust (tonic)

**Alternatives considered:**
- REST over HTTP – less efficient; no built-in streaming; loosely typed
- Message queues (RabbitMQ, ZeroMQ) – overkill for local IPC; adds operational complexity
- Shared memory – unsafe without careful synchronization; harder to debug

**Consequences:**
- Need to define and maintain `.proto` files; code generation step in build process
- Slightly steeper learning curve than REST
- Excellent debugging and monitoring capabilities via gRPC tools

---

## ADR-003: Backend Language - Rust with Tokio Async Runtime

**Status:** Accepted

**Context:**
The backend must handle multiple concurrent tasks: CAN-bus polling, network requests, gRPC server, media processing. Resource constraints (Raspberry Pi 4) demand efficient concurrency without runtime overhead.

**Decision:**
Implement backend in Rust using Tokio for async I/O and task spawning.

**Rationale:**
- **Memory safety**: No garbage collector; predictable performance; no null pointer exceptions
- **Concurrency**: Async/await with Tokio enables handling hundreds of concurrent connections with minimal overhead
- **Type system**: Strong compile-time guarantees reduce runtime errors
- **Performance**: Zero-cost abstractions; codegen optimization at compile time
- **Error handling**: Rust's `Result` type with `anyhow::Result` and `?` operator ensures errors are not silently ignored

**Alternatives considered:**
- Go – good concurrency model but less control over memory; simpler but less safe
- C++ – full control but higher safety risks; more development time

**Consequences:**
- Steeper learning curve; longer initial development time
- Excellent runtime reliability and performance
- Compilation times are longer but provide strong guarantees

---

## ADR-004: Data Persistence - SQLite for Offline Data

**Status:** Accepted

**Context:**
System must work offline with cached data (maps, preferences, vehicle history). Needs a lightweight, self-contained database suitable for embedded systems.

**Decision:**
Use SQLite for local data storage, with synchronization logic for online reconciliation.

**Rationale:**
- **Lightweight**: Single file database; no server process required; perfect for Raspberry Pi
- **Offline support**: Data available even without network connectivity
- **Query capability**: Better than flat file storage for complex data access patterns
- **Reliability**: ACID transactions ensure data integrity during power loss scenarios
- **Embedded-friendly**: Widely used in automotive and embedded systems

**Alternatives considered:**
- PostgreSQL – overkill for single-device system; requires running server
- Firebase – tight coupling to cloud; problematic offline behavior
- Custom binary format – difficult to query; higher maintenance burden

**Consequences:**
- Need to manage database schema migrations
- Must implement offline-first sync logic for network data
- Excellent local performance and data integrity

**Implementation note (v0.9.3):** SQLite holds the media library, playlists,
resume state, UI state and navigation state (`database.rs`, schema 6). There
is no online reconciliation yet, since nothing is fetched from the network.

**Update (December 2026):** Schema 18. Besides the above, SQLite now keeps
the driver settings: camera (`camera_settings`), switches and sliders
(`control_state`), Bluetooth on/off (`bluetooth_state`), voice and lane
display (in `navigation_state`). A database newer than the backend is
refused, so a downgrade does not touch it. Still no online reconciliation
(see ADR-023).

---

## ADR-005: Real-time Data Streaming - gRPC Streaming for Vehicle Telemetry

**Status:** Accepted

**Context:**
Vehicle telemetry (speed, RPM, temperatures) must update the UI in real-time (<50ms latency). Traditional request-reply patterns introduce unnecessary latency.

**Decision:**
Use server-side gRPC streaming to push vehicle data updates from backend to frontend.

**Rationale:**
- **Low latency**: Server pushes data immediately; no polling overhead
- **Efficient**: Only transmits when data changes (with configurable update intervals)
- **Backpressure handling**: gRPC manages flow control automatically
- **Natural fit**: Rust Tokio streams map directly to gRPC streaming

**Alternatives considered:**
- Polling – excessive CPU usage on Raspberry Pi for frequent updates
- WebSockets – adds HTTP layer; less strongly typed
- Message queue – introduces latency; overkill for local IPC

**Consequences:**
- Requires implementing streaming handlers on backend
- Frontend must manage stream subscriptions and lifecycle
- Excellent real-time responsiveness

**Implementation note (v0.9.3):** Server streaming is used for player,
library, audio, system metrics, power supply and position events. Vehicle
telemetry itself is not implemented: `CarnineService.GetCanData` is a unary
placeholder.

---

## ADR-006: CAN-Bus Integration - Direct RS232 via Custom Driver

**Status:** Superseded in practice, not yet replaced by a new ADR. The
first CAN code, the reverse gear (#137, ADR-036), uses SocketCAN, not
RS232, and the pins prepared for an MCP2515 on SPI0 (docs/24) point the
same way. `GetCanData` still returns a fixed placeholder value. A decision
for CAN telemetry replaces this one when that work starts.

**Context:**
Vehicle provides diagnostic and telemetry data over CAN-bus interface. System needs low-latency access to this data with minimal dependencies.

**Decision:**
Implement custom CAN-bus handler in Rust backend with direct RS232 communication to CAN interface hardware.

**Rationale:**
- **Control**: Custom driver allows optimization for specific hardware
- **Minimal dependencies**: Avoid heavy embedded libraries
- **Async-friendly**: Can be integrated into Tokio event loop
- **Performance**: Direct communication without middleware layers

**Alternatives considered:**
- SocketCAN (Linux kernel layer) – good but less portable; may not be available on all embedded Linux variants
- High-level CAN libraries – often include unnecessary features; harder to debug

**Consequences:**
- Increased complexity of backend implementation
- Deep knowledge of CAN protocol and RS232 communication required
- Complete control over data flow and timing

---

## ADR-007: Configuration Management - TOML Files with Typed gRPC Service

**Status:** Accepted

**Context:**
System needs configuration for hardware, media, audio, logging, and deployment-specific parameters. The configuration must be readable, validated, persistable, and changeable through the frontend without allowing the UI to write system files directly.

**Decision:**
Use TOML files for configuration storage. The versioned template is located at `resources/config/carnine.toml`; the installed system uses `/etc/carnine/config.toml`, overlaid by every `*.toml` in `/etc/carnine/config.d/` in name order (device-specific settings that `deploy_pi.sh` must not overwrite, e.g. `10-navigation.toml`). The Rust backend loads the configuration at startup and exposes it through the typed gRPC `ConfigService`, which owns validated updates and atomic persistence.

**Rationale:**
- **Human-readable**: TOML is easy to inspect and edit for deployment and hardware settings
- **Type-safe**: Rust deserialization and validation reject invalid configuration at startup or update time
- **Controlled writes**: The backend owns persistence, preventing direct UI access to the system configuration file
- **Atomic updates**: Accepted changes are written to a temporary file and renamed into place
- **Thread-safe service state**: `ConfigServiceImpl` protects the active configuration with a mutex

**Alternatives considered:**
- Environment variables – fine for simple settings; difficult for nested configs
- JSON – less readable; more verbose
- Global `LazyLock` state – unsuitable for the mutable configuration exposed by the update service
- Direct UI file access – unsafe and couples the frontend to filesystem permissions and paths

**Consequences:**
- Config must be valid TOML and pass backend validation; errors halt startup or reject an update
- The current update service persists changes atomically and reports that a restart is required
- The frontend remains independent of the file format and filesystem path
- Secrets are not stored in the versioned configuration template

**Update (December 2026):** The general update service is gone:
`UpdateConfiguration` was removed on 2026-11-20 (#192), because no client used
it and it wrote back empty the sections its message did not carry. What
stands today:
- TOML holds only *installation values* (set once per car). The expert page
  changes them with `ConfigService.SaveInstallSettings` (#138): it needs the
  exit password, checks the whole configuration with the new values, writes
  `config.d/99-ui.toml` and keeps the previous file as `99-ui.toml.bak`. The
  values take effect when the backend starts again; there is no hot reload.
  A `99-ui.toml` that would not start the backend is left out at start.
- Since #410 (2026-12-18) no file stops the start any more: a wrong drop-in
  is left out, an unusable `config.toml` is replaced by the built-in
  defaults (safe mode), and both are logged and reported by
  `GetInstallSettings`. The start fails only when not even the built-in
  defaults work. The consequence above ("errors halt startup") holds only
  for that last case and for `SaveInstallSettings`, which still refuses an
  invalid result.
- *Driver settings* (camera, voice, controls, Bluetooth, page and language)
  are not TOML; each service saves them in SQLite (ADR-004).
- The exit password is written by `SystemService.SetExitPassword` to
  `config.d/30-exit-password.toml` (Argon2id hash).

---

## ADR-008: Error Handling - `anyhow::Result` with Context

**Status:** Accepted

**Context:**
Rust provides multiple error handling approaches. Need a strategy that provides good error context for debugging while remaining concise in code.

**Decision:**
Use `anyhow::Result<T>` for fallible operations, with `.context()` for adding contextual information at each level.

**Rationale:**
- **Context preservation**: Each layer can add context; final error includes full chain
- **Concise syntax**: `?` operator works naturally; avoids verbose error handling
- **Debugging**: Stack traces and context messages aid troubleshooting
- **Consistency**: Single error handling pattern across codebase

**Alternatives considered:**
- Custom error enums – more boilerplate; better type safety but harder to use
- Simple `Option<T>` – loses all error context
- `thiserror` crate – more structured but more verbose

**Consequences:**
- Errors are mostly strings with context; the few cases that need a distinct reaction use a small error type and `downcast_ref` (e.g. `AudioOutputUnavailable`)
- Excellent for system services where all errors should be logged
- Simpler error handling paths in code

---

## ADR-009: Code Organization - Modular Structure with `mod.rs` Files

**Status:** Accepted

**Context:**
Backend will grow to handle CAN, networking, media, storage, and other concerns. Need a clear structure that scales.

**Decision:**
Organize backend as modules with `mod.rs` files declaring submodules; each major concern (e.g., `can_handler`, `media`, `storage`) gets its own module directory.

**Implementation note (v0.9.3):** Most concerns are single files at the top
level (`media_player.rs`, `database.rs`, `storage_events.rs`,
`power_supply.rs`, …, declared in `main.rs`). A concern that grew into several
files became a directory with `mod.rs` (`navigation/`).

**Rationale:**
- **Scoping**: Modules control visibility; public APIs are explicit
- **Encapsulation**: Internal implementation details remain private
- **Scalability**: Works well as codebase grows
- **Testing**: Modular structure supports unit testing of individual modules

**Alternatives considered:**
- Single file (like simple Python scripts) – unmaintainable at scale
- Flat file structure – no encapsulation; namespace pollution

**Consequences:**
- Clear boundaries between subsystems
- Easier to test components in isolation
- Well-defined interfaces between modules

---

## ADR-010: Logging and Tracing - `tracing` Crate for Structured Logging

**Status:** Accepted

**Context:**
System needs observability for debugging and monitoring. Traditional printf-style logging is insufficient for troubleshooting async/concurrent code.

**Decision:**
Use the `tracing` crate for structured logging with `debug!`, `info!`, and `error!` macros. Output to stdout/logs with filters for different verbosity levels.

**Rationale:**
- **Structured logging**: Logs include metadata and context; easier to parse and analyze
- **Async-aware**: Designed for async Rust code; tracks spans across await points
- **Performance**: Macros optimize away disabled levels
- **Ecosystem**: Integrates well with Tokio and other async crates

**Alternatives considered:**
- `log` crate – simpler but less powerful; lacks async awareness
- `println!` debugging – fine for development; poor for production observability
- `slog` – more complex configuration

**Consequences:**
- Structured logs can be filtered and analyzed programmatically
- Better visibility into system behavior in production
- Slight performance overhead (negligible on Raspberry Pi 4)

---

## ADR-011: Testing Strategy - Unit Tests in Module, Integration via gRPC

**Status:** Accepted

**Context:**
Need to validate backend functionality without running the full graphical application. Must support testing of business logic and IPC independently.

**Decision:**
Write unit tests directly in Rust modules for business logic. Integration tests call backend via gRPC client. Prefer tests over manual verification.

**Implementation note (v0.9.3):** The tests call the service implementations
in-process (for example the queue tests with real audio files in
`queue_playback_tests.rs`). There is no test over a real gRPC connection yet;
`examples/media_grpc_client.rs` is a manual tool.

**Rationale:**
- **Avoiding UI**: Graphical testing is slow and error-prone; prefer automated tests
- **Unit tests**: Fast feedback loop; test individual components in isolation
- **Integration tests**: Verify IPC contract and end-to-end behavior
- **Regression prevention**: Test suite catches regressions early

**Alternatives considered:**
- Only integration tests – slower; harder to isolate issues
- Manual testing – time-consuming; unreliable

**Consequences:**
- Higher initial development time
- Test-driven development becomes natural
- System reliability significantly improved

---

## ADR-012: Concurrency Model - Tokio Tasks with `tokio::sync` Primitives

**Status:** Accepted

**Context:**
Multiple subsystems (CAN polling, gRPC server, media playback, network I/O) must execute concurrently without blocking.

**Decision:**
Use Tokio tasks for concurrent work; synchronize via `tokio::sync` channels and mutexes (Mutex, RwLock). Avoid blocking operations in async code.

**Implementation note (v0.9.3):** Channels are from `tokio::sync`
(broadcast, watch, oneshot, mpsc). Shared state mostly uses `std::sync::Mutex`
for short critical sections. The audio decoder and
output run on their own OS threads, and scans use `spawn_blocking`.

**Rationale:**
- **Scalability**: Thousands of tasks share few OS threads; minimal overhead
- **Type safety**: Rust's ownership system prevents data races
- **Composability**: Tokio integrates seamlessly with async/await syntax
- **Well-tested**: Tokio is battle-tested in production systems

**Alternatives considered:**
- OS threads – higher memory overhead per task; more complex synchronization
- Futures without Tokio – requires managing executor; less integrated

**Consequences:**
- Must understand async/await patterns and Tokio APIs
- Excellent runtime efficiency
- No data races possible (enforced by compiler)

---

## ADR-013: Frontend Architecture - Widget-based with State Management

**Status:** Accepted

**Context:**
Flutter frontend must display multiple screens (navigation, media, settings, diagnostics). Need to manage shared state and navigate between screens efficiently.

**Decision:**
Use Flutter's widget composition model with a state management approach (Provider pattern or similar). Keep UI stateless where possible; manage shared state centrally.

**Update (December 2026):** No state management package was adopted. Each
feature has its own controller built on Flutter's `ChangeNotifier`
(e.g. `player_controller.dart`, `bluetooth_controller.dart`), and the widgets
listen to it.

**Rationale:**
- **Widget composition**: Declarative UI; changes naturally flow from state updates
- **Hot reload**: Enables rapid iteration during development
- **Separation**: Business logic remains in backend via gRPC; frontend focuses on presentation
- **Testability**: UI statelessness improves testability

**Alternatives considered:**
- Stateful widgets everywhere – difficult to manage complex state
- Custom state management – reinventing the wheel

**Consequences:**
- Clear data flow from state to UI makes debugging easier
- Hot reload shortens development cycle
- Lower coupling between UI components

---

## ADR-014: Removable Media Detection - UDisks2 over D-Bus

**Status:** Accepted

**Context:**
The media library must react when removable storage is added, removed, or
mounted. Polling the filesystem is inefficient and cannot reliably distinguish
device and mount state changes on the Raspberry Pi.

**Decision:**
The Rust backend listens on the system D-Bus for signals from `udisks2`. The
listener reacts to `InterfacesAdded`, `InterfacesRemoved`, and
`PropertiesChanged` signals below `/org/freedesktop/UDisks2`, then detects and
mounts eligible music volumes. It does not start the database rescan.
The `udisks2` package is part of the Raspberry Pi image.

**Rationale:**
- **Standard Linux integration**: UDisks2 provides the platform service for block devices and mount state
- **Event-driven behavior**: The backend does not need to poll for new media
- **Single process**: The listener remains inside the backend and avoids another IPC protocol
- **Graceful degradation**: A missing D-Bus or UDisks2 service disables automatic detection but does not stop the backend

**Alternatives considered:**
- Filesystem polling – wastes resources and has race conditions around mounts
- Direct udev monitoring – exposes device events but not the complete user-space mount state
- Separate storage-monitor process – adds process and IPC complexity for a feature owned by the media service

**Consequences:**
- The image must install and run `udisks2` with a system D-Bus
- A storage signal can trigger more than one inspection; a burst of signals is settled into one inspection and already known volumes are not reported again (#25)
- Automatic detection is limited to events visible through UDisks2
- A mounted volume is eligible for automatic music discovery only when its
  label equals `MUSIK` case-insensitively
- If the eligible volume is not mounted, the backend requests the mount through
  UDisks2. The image includes `polkitd` and a restricted rule for the `carnine`
  service user because the headless DRM setup has no desktop automount session.
- Matching `.mp3` files are counted and reported through the existing
  `MediaService.StreamLibraryEvents` contract as `LIBRARY_MUSIC_FOUND`; the
  event carries the source label, mount path, and number of matching files.
  When the volume goes away, `LIBRARY_MUSIC_GONE` withdraws the offer
- Detection does not write SQLite and does not copy files
- The frontend confirmation starts a separate import operation; after the
  import completes, the frontend explicitly requests `RescanMedia`
- Only `RescanMedia` updates SQLite and reads audio metadata

---

## ADR-015: Communication Protocol Strategy - gRPC as Unified API, Cap'n Proto by Measured Need

**Status:** Accepted

**Context:**
The system uses Flutter (Dart) frontend and Rust backend on Raspberry Pi 4. Local IPC must be efficient, and a future companion mobile app should be able to remotely control backend features. A suggestion was made to use Cap'n Proto for local communication while keeping gRPC for remote control. This introduces a potential dual-protocol architecture.

**Decision:**
Use gRPC (protobuf) as the single communication contract for both local frontend-backend communication and future remote control APIs. Keep Cap'n Proto as a fallback optimization option only if measurements prove gRPC IPC is a critical bottleneck on target hardware.

**Rationale:**
- **Single source of truth**: One IDL (`.proto`) and one generated client/server contract across Rust and Dart
- **Lower complexity**: Avoid parallel schema maintenance, duplicate codegen pipelines, and protocol translation layers
- **Ecosystem maturity**: gRPC in Dart/Flutter and Rust is actively maintained and production-proven
- **Future readiness**: Remote access via mobile app can reuse existing service contracts instead of introducing a second API surface
- **Resource balance on RPi4**: gRPC over Unix domain sockets with streaming/channel reuse is typically sufficient for control/state traffic while keeping maintenance cost low

**Alternatives considered:**
- **Hybrid model (Cap'n Proto local + gRPC remote)**
	- **Pros**: Potentially lower local serialization overhead in selected high-throughput paths
	- **Cons**: Two protocol ecosystems, schema drift risk, more testing burden, higher long-term maintenance effort
- **Cap'n Proto-only end-to-end**
	- **Pros**: High performance serialization and rich RPC model
	- **Cons**: No mature official Dart path in current ecosystem strategy; higher adoption and tooling risk for Flutter frontend and mobile roadmap

**Consequences:**
- IPC and remote APIs share the same contract lifecycle and versioning process
- Performance tuning focuses first on transport and usage patterns (UDS, streaming, channel reuse, deadlines, backpressure)
- Team can move faster with fewer integration failure modes
- If performance issues occur, optimization is evidence-driven rather than speculative

**Revisit / Trigger Conditions (Cap'n Proto Re-evaluation):**
- Profiling on Raspberry Pi 4 shows sustained CPU or latency bottlenecks where gRPC serialization/transport is the dominant cost
- The bottleneck cannot be solved by gRPC-level tuning and message design improvements
- A production-viable Dart strategy for Cap'n Proto exists (maintenance, tooling, compatibility, security posture)
- Team accepts and plans explicit long-term ownership of a dual-protocol architecture

**Related decisions:**
- ADR-002 (gRPC over Unix domain socket)
- ADR-005 (gRPC streaming for telemetry)
- ADR-011 (integration testing via gRPC)

**Quality linkage:**
- See Chapter 10 (Quality Requirements), section "Communication Protocol Strategy (linked to ADR-015)" for weighted decision matrix, measurable thresholds, and protocol re-evaluation triggers.

---

## ADR-016: Media Architecture Baseline

**Status:** Accepted

**Context:**
The first media feature is an audio-only player for local files. The Flutter
media screen currently contains presentation state and mock data, while the
backend must own playback, media indexing, persistence, and recovery state.
The contract must support future USB media, navigation audio, and additional
media features without using untyped command strings.

**Decision:**
Keep the protobuf contract in the single shared `src/proto/carnine.proto`
file, but define separate fachliche gRPC services for `CarnineService`,
`MediaService`, and `AudioService`. `MediaService` owns the media library,
search, playlists, queue, playback commands, player state, and player events.
`AudioService` represents the central backend audio manager and its audio
events; it does not transport audio data.

The generic `SendCommand` RPC is not part of the contract. Future vehicle
data and vehicle-control APIs will use separate fachliche services instead of
an untyped command endpoint.

The first implementation targets multiple configured local folders, including
the internal disk and later USB-mounted media. A complete library rescan is an
explicit backend operation. It updates SQLite and reports progress and errors
on a dedicated library stream. Rescans do not run during playback.

Audio files are inspected for metadata when they are imported. Title, artist,
and source URI/path are required. Unreadable files are not inserted into the
media database; the error is reported on the library stream. A missing file on
an available source is represented as `MISSING`. A detached source is
represented as `OFFLINE` so playlists can be restored and shown.

Playlists have a persistent name and ordered entries. The same media item may
occur more than once. Loading a playlist stops playback, clears the current
queue, replaces it with the playlist, selects the saved entry and position,
and leaves playback paused. Starting one media item creates a temporary queue.
The temporary queue is empty after restart. The active playlist, current
entry, and resume position are persisted in SQLite.

The initial playback commands are play, pause, stop, next, and previous.
Stop ends audio output and resets the current track to its beginning without
changing the queue. Repeat supports off, queue, and track. Concurrent control
requests are not solved in the first version; there is one controlling client
and the effective behavior is last-wins without crashing the backend.

The player operates independently of Flutter. A player event stream sends an
initial complete state followed by updates. A separate library event stream
reports scan activity, and a separate audio event stream reports central
audio-manager events such as interruption and ducking. These are control and
state streams, not audio streams. Each service exposes a three-part interface
version (`major`, `minor`, `patch`). Supported capabilities remain documented,
not queried programmatically.

The initial decoder/output decision is deferred until a local WSL FFmpeg
spike. The spike must validate the Debian package path, MP3/FLAC/OGG support,
process or library integration options, and system audio output before any
Raspberry Pi implementation. Equalizer/SoundCurve, gapless playback,
cross-fading, party mode, video, and M3U remain future work.

The first WSL2 check on Ubuntu 24.04 succeeded with the WSLg-provided
PulseAudio server: FFmpeg decoded MP3, FLAC, and OGG test files, and a WAV
test file was accepted by the `RDPSink`. WSLg exposes the server through
`PULSE_SERVER=unix:/mnt/wslg/PulseServer`. The WSL instance did not expose a
physical ALSA device, so audible output, Raspberry Pi packaging, and target
audio hardware remain unverified. A separate Windows PulseAudio server is
therefore not required for the current WSLg setup and should only be treated
as a fallback for environments without WSLg.

The repository contains `resources/musik/1-Here We Go Now (Single Edit).mp3`
as a test medium. Its embedded metadata identifies the title as `Here We Go
Now (Single Edit)`, the artist as `Kensington Road`, and the album as `Here We
Go Now`; the file is an MP3 at 128 kbit/s and 44.1 kHz with a duration of about
175 seconds. The user confirmed that the band has granted permission for this
file to be distributed with the repository. The file was successfully
decoded with FFmpeg and played for five seconds through the WSLg PulseAudio
output. `paplay` should receive decoded PCM from FFmpeg for MP3 playback; a
direct MP3 handoff to `paplay` is not the supported test path.

The isolated Rust external-process spike was subsequently validated with this
track. It streamed FFmpeg PCM output into `paplay`, played the complete track,
and exited successfully after about 176 seconds. A missing input file produced
a controlled error and exit status 1; PulseAudio registered and removed the
playback stream normally. This validates the basic process-and-pipe approach,
including process-level pause/resume and stop control. Pause responsiveness
and occasional audio dropouts still need to be isolated between WSLg/
PulseAudio, process signalling, and the PCM pipe. Long-running resource
behavior and the direct FFmpeg-library alternative remain unverified.

The follow-up isolation tests decoded the same MP3 to a five-second PCM-WAV
without errors, played that WAV through `paplay`, and played the MP3 through
FFmpeg directly to the WSLg PulseAudio sink. These paths completed
successfully. The current audio-dropout investigation is therefore narrowed
to the Rust PCM pipe and process-level signal handling, especially the joint
pause/resume control; this is not yet proof that WSLg is uninvolved.

An additional 60-second test sent the MP3 directly from FFmpeg to the WSLg
PulseAudio sink without any Rust code. The user heard clear dropouts there as
well, while Windows audio output itself is otherwise good. WSLg/PulseAudio is
therefore a confirmed limitation of subjective playback tests in this WSL
environment. Further Rust comparisons should use decoder-only checks, PCM
byte-count and timing checks, or a captured file/null sink. Final audible
quality must be verified later on the Debian/Raspberry Pi audio stack.

The first direct-library comparison is complete at decoder level. An isolated
`ffmpeg-next` example decoded the repository MP3 directly in Rust to the same
packed `s16le`, stereo, 44.1 kHz PCM format. It processed about 174.85 seconds
of audio in about 0.22 seconds and produced 30,844,288 bytes. FFmpeg validated
the resulting raw PCM without errors. The normal backend build does not enable
this dependency; the experiment is behind the optional Cargo feature
`direct-ffmpeg-library-spike`. Live PulseAudio output, pause/resume, stop
semantics, and long-running behavior still need a like-for-like comparison
before selecting the production adapter.

**Audio output rewrite decision:**

The current external-process path is retained as a temporary compatibility
implementation only. It starts a new `aplay` or `paplay` process for each
track and controls pause and stop through process lifetime and signals. This
caused audible clicks, ALSA underruns, and broken-pipe noise on the Raspberry
Pi during pause, resume, and track changes.

The replacement will use `cpal` for one long-lived output stream. A backend
owned audio manager will mix independent source buffers for music,
navigation, speech, and system sounds into fixed-size output blocks. Decoders
run outside the real-time output callback and write to bounded source buffers.
Pause and ducking change source gain; stop and track changes fade a source and
remove it without closing the hardware stream.

The `cpal` callback must not perform file I/O, decoding, blocking operations,
unbounded allocation, logging, or gRPC calls. Hardware-specific failures are
reported to the audio manager through an error path outside the callback.
The existing `AudioEngine` interface remains the first integration boundary,
so the spike can be evaluated without changing the protobuf contract or the
Flutter frontend.

This decision follows the existing working C++ audio-manager concept in
`SDL2GuiHelper`: one persistent device, a mixer, and independently managed
sources. The Rust implementation is a new implementation, not a source-code
port.

Validation proceeds in stages: synthetic `cpal` stream and software mixer,
decoder-backed source, Raspberry Pi ALSA tests, and only then integration into
`MediaPlayer`. The current process path stays available until the hardware
acceptance criteria are met.

**Implementation status (v0.9.3):** The rewrite is done and some first-version
rules above changed in the code:
- `cpal` is the only playback engine (b3bd847); the `aplay`/`paplay` process
  path is gone from the backend and survives only in
  `examples/external_ffmpeg_spike.rs`. Decoding runs as an external FFmpeg
  process that fills a bounded ring buffer (`audio_source.rs`); a track counts
  as finished only when that buffer has played out (0277d28).
  `RetryingAudioEngine` keeps the backend running without an audio device.
- A rescan is not blocked during playback.
- Files whose metadata cannot be read are still added, with the file name as
  title and an empty artist; an earlier title and cover are kept. Without
  `ffprobe` the library reports `LIBRARY_METADATA_TOOL_MISSING` once and imports
  file names only.
- `OFFLINE` exists in the schema but is never set; USB music is copied into
  the internal folder (ADR-014) instead of being played from the stick.
- Loading a playlist leaves playback paused unless `[media] resume_mode` is
  `auto-play`.
- `GetServiceVersion` exists on `MediaService`, `AudioService` and
  `NavigationService`, not on every service.
- The audio event stream reports `AUDIO_READY`, source start, pause, resume,
  stop and removal and `AUDIO_DECODER_STOPPED`. Since v0.9.4 a missing output
  is a state, not an error: `AUDIO_OUTPUT_UNAVAILABLE` (a new stream starts
  with it instead of `AUDIO_READY`) until `AUDIO_OUTPUT_AVAILABLE` (#56);
  `AUDIO_ERROR` is no longer sent. *Update (December 2026):* ducking is
  built. Turn announcements play over the music and the phone, which go down
  meanwhile (ADR-025, docs/26); a new announcement fades out the one it
  replaces (#234). With four channels the announcements play only in front.
  The phone is a second, live source next to the own music (docs/28).
- USB discovery (ADR-014), seek (#8), shuffle (#9) and a settings page exist;
  queue editing does not.

**Rationale:**
- Typed media operations are safer and easier to evolve than generic command
	strings.
- Separate services preserve fachliche boundaries while one proto file keeps
	code generation manageable.
- SQLite provides durable playlist and resume state on an embedded system.
- Explicit source and media statuses distinguish an unavailable device from a
	file removed from an available device.
- A local FFmpeg spike reduces the risk of choosing an audio stack before
	validating Debian and Raspberry Pi packaging constraints.

**Consequences:**
- The proto contract must define three independent event streams and stable
	identifiers for media, playlist entries, and scans.
- The backend needs a media library, playback manager, central audio manager,
	SQLite persistence, and a decoder/output adapter.
- USB discovery, settings UI, and advanced queue editing are separate follow-up
	work and must not be smuggled into the first playback contract.

**Related decisions:**
- ADR-001 (Flutter frontend and Rust backend)
- ADR-002 (gRPC over Unix domain socket)
- ADR-004 (SQLite persistence)
- ADR-005 (gRPC streaming)
- ADR-009 (module organization)
- ADR-015 (single protobuf communication contract)

---

## ADR-017: UI Readiness and Plymouth Handoff

**Status:** Superseded by ADR-019 (September 2026)

**Context:**
The DRM/KMS frontend must replace the Plymouth splash without briefly exposing
the `getty` login console. The frontend also needs a bounded failure path when
it cannot start.

**Decision:**
Expose `SystemService.ReportUiReady` over the existing gRPC channel. Flutter
calls it after its first frame has been rendered. After the backend acknowledges
the call, Flutter sends `READY=1` to systemd. The frontend unit uses
`Type=notify` with a 30-second startup timeout, and `plymouth-quit.service` is
ordered after it.

**Rationale:**
- The UI is the only component that can verify that a frame is visible.
- The backend receives an explicit lifecycle event without gaining root
  privileges.
- systemd remains responsible for service state, timeouts, restarts, and the
  privileged Plymouth operation.
- A failed or stalled UI cannot leave Plymouth visible forever.

**Consequences:**
- The shared protobuf schema and generated clients must be regenerated when the
  system service changes.
- The frontend package requires `/usr/bin/systemd-notify` at runtime.
- The 30-second timeout releases Plymouth to the usable virtual console when
  the UI does not become ready.
- Future power-management events can use the same `SystemService` boundary;
  shutdown execution should remain in a dedicated privileged systemd unit.

**Why superseded:** on the Waveshare panel (`vc4-fkms-v3d`, firmware KMS) only
one process can hold DRM master at a time. Ordering `plymouth-quit.service`
after the frontend's readiness signal created a deadlock, not just a race:
Plymouth would not release the display until Flutter reported a rendered
frame, but flutter-pi cannot actually present a frame while Plymouth still
holds DRM master. See ADR-019.

---

## ADR-018: Single Release Version Source

**Status:** Accepted

**Context:**
The release version was duplicated in Cargo, Flutter, Debian metadata, the
Plymouth theme, and backend service responses.

**Decision:**
The repository-root `VERSION` file is the single release-version source. The
Pi build passes it to Cargo, Flutter, Debian packaging, and Debos. Rust embeds
the same value for every `GetServiceVersion` RPC (media, audio, navigation). Plymouth replaces
its template token from the Debos `version` parameter.

**Consequences:**
- Release builds must pass `-t version:$(cat ../VERSION)` to Debos.
- Flutter's technical build number remains independent from the release
  version and can be added separately when needed.
- Build scripts can reject malformed versions before producing artifacts.

---

## ADR-019: Decouple Plymouth Handoff from UI Readiness

**Status:** Accepted (September 2026); the Plymouth part is superseded by
ADR-026 (October 2026), the `getty@tty1` part stays

**Context:**
ADR-017's design ordered `plymouth-quit.service` after the frontend's
`READY=1` signal, so the boot splash would only disappear once Flutter
reported a rendered frame. On the Waveshare panel, the display runs on
`vc4-fkms-v3d` (firmware KMS), where only one process can hold DRM master at
a time. This turned the intended safeguard into a deadlock: Plymouth kept DRM
master until Flutter reported readiness, but flutter-pi cannot actually
present a frame — and therefore never legitimately becomes ready — while
Plymouth still holds the display. In practice the frontend's readiness signal
fires from `WidgetsBinding.addPostFrameCallback`/`SchedulerBinding`
timing callbacks regardless of whether flutter-pi's native DRM commit
actually succeeded (flutter-pi logs "Commit requested, but drmdev is paused
right now." and drops the frame silently; it does not retry and does not
surface the failure to the engine). Depending on exact timing this either
raced to a working frame or left the screen permanently black after boot,
confirmed via repeated reboots and live testing on the physical device.

**Decision:**
Remove the ordering between `plymouth-quit.service`/`plymouth-quit-wait.service`
and `carnine-frontend.service` entirely. Plymouth now quits on its own,
independent default timing, releasing DRM master early and unconditionally
during boot — well before the frontend attempts its first render. Hiding the
`getty` login console until the UI is actually usable is handled by a
separate, unrelated mechanism (ADR still tracked here as part of this change):
`carnine-frontend.service` declares `Before=getty@tty1.service` and
`Conflicts=getty@tty1.service`, so `getty@tty1` can never run while the
frontend is starting or active. When the frontend stops (crash or deliberate
stop), `ExecStopPost` arms an independent 5-second transient timer
(`systemd-run --on-active=5s --unit=carnine-getty-fallback`) that starts
`getty@tty1` as a fallback console; `ExecStartPre` cancels that timer on the
next successful start. Five seconds is chosen to comfortably exceed the
frontend's own `RestartSec=3` auto-recovery window, so a transient crash
recovers without ever flashing the console.

Separately, `src/frontend/lib/main.dart` no longer reports UI readiness from
a single `addPostFrameCallback`. It now forces additional frames for up to
5 seconds (`SchedulerBinding.scheduleFrame()` every 100 ms) and waits for
multiple `SchedulerBinding.addTimingsCallback` reports before reporting
ready. This does not verify on-screen presentation (flutter-pi does not
expose that), but it gives the commit path repeated chances to succeed
instead of one, compensating in practice for flutter-pi's missing retry.
*Removed in 0.23.0 (#37):* under ivi-homescreen (ADR-020)
no frames are forced any more. `UiReadyDetector`
(`src/frontend/lib/app/ui_ready_detector.dart`) reports ready with the first
`FrameTiming`, i.e. the first rasterized frame, with the 5-second safety net
kept. Measured on carnine-pc (Pi 4, 2026-11-23): 10 frontend restarts with
the old forcing took 1.1–1.5 s from the embedder's first page flip to
systemd's READY, 10 without it 91–114 ms; three cold boots without it were
all clean (frontend active, no getty fallback, no failed commit, Plymouth
quit with the first frame). READY, the end of the boot logo and the
amplifier relay therefore come about a second earlier.

**Rationale:**
- A splash screen that quits on a fixed, independent schedule is a
  well-understood, safe default; the console-hiding guarantee the project
  actually needs is provided by the `getty@tty1` conflict/ordering
  mechanism, not by gating Plymouth on the frontend.
- Removing the circular dependency removes the deadlock's root cause, not
  just its symptom; verified clean (zero failed DRM commits) across multiple
  consecutive physical reboots after the change, versus consistent failures
  before it.
- A real fix for flutter-pi's silent, non-retried commit failures would
  require forking flutter-pi (it is consumed as a prebuilt binary via
  `flutterpi_tool`, not vendored in this repository) — out of scope here;
  tracked as an open risk in `resources/debos/TODO.md` and as an explicit
  question for the ivi-homescreen spike in
  `docs/19-ivi-homescreen-evaluation.md`.

**Consequences:**
- Between Plymouth quitting and the frontend's first successful frame, the
  physical display can briefly show a blank/black screen during boot (no
  login prompt, since `getty@tty1` remains blocked) — an accepted trade-off
  versus the previous risk of a permanently black screen.
- `carnine-frontend.service` now depends on `systemd-run` at runtime (part of
  `systemd`, already a base dependency) for the deferred fallback-console
  timer.
- If flutter-pi is ever forked/patched to retry commits and surface real
  presentation feedback, the Dart-side frame-forcing mitigation in
  `main.dart` can be simplified back to a single verified callback.
- Since ADR-020 the frontend runs under ivi-homescreen, not flutter-pi. The
  Plymouth and `getty@tty1` part of this decision does not depend on the
  embedder and stays. The frame forcing in `main.dart` answers a flutter-pi
  bug and can go once the display is confirmed to come up reliably without
  it under ivi-homescreen.
- Since ADR-026 Plymouth no longer quits on its own timing: it lets go of the
  display before the frontend takes it and quits after the frontend, so the
  black screen named above is gone.

---

## ADR-020: Frontend Embedder - ivi-homescreen via emb_cli instead of flutter-pi

**Status:** Accepted (September 2026); the switch is complete, flutter-pi is no longer used

**Context:**
The offline map (`local_map` from `DerKleinePunk/flutter_local_map`) is
planned as the navigation page for the trade fair on 6 November 2026. It has
been developed and measured on the Pi 4 under ivi-homescreen, cross-built
with `emb_cli` (Flutter 3.47.x, backend `drm-kms-egl`). flutter-pi lags
behind current Flutter releases with no date for catching up, and it has the
silent, non-retried DRM commit failure described in ADR-019. The go/no-go
protocol in `docs/19-ivi-homescreen-evaluation.md` was not carried out; this
decision replaces it.

**Decision:**
Build the frontend with `emb cross --target rpi4-trixie --backend drm-kms-egl`
and run it under ivi-homescreen (`homescreen -b /opt/carnine/frontend -f -c`, `-c` for touch only),
replacing `flutterpi_tool` and flutter-pi. The switch is taken ahead of the
evaluation protocol because of the fair deadline; the product owner accepts
that risk. Embedder plugins stay disabled (`DISABLE_PLUGINS=ON`): the frontend
uses no native plugin on the Pi, and `window_manager` is skipped when
`CARNINE_EMBEDDED` is set (formerly `CARNINE_FLUTTER_PI`). The Flutter SDK is
the one pinned in the emb workspace, not the one on `PATH`.

**Rationale:**
- Map and Carnine2 run on the same chain, so the map measurements taken on
  that chain stay valid.
- ivi-homescreen is actively developed, tracks current Flutter, and exposes
  its DRM pipeline options (`--drm-pipeline-depth`, `--drm-async-flip`).

**Consequences:**
- A build host needs an emb workspace (`CARNINE_EMB_WORKSPACE`, default
  `~/develop/emb-workspace`) with the Flutter SDK and an ivi-homescreen
  checkout; see `docs/07-deployment.md`.
- The target needs `seatd` running; `drm-kms-egl` otherwise hangs silently
  on `libseat`. The frontend package depends on it.
- emb's AOT step has no `--dart-define`; `build_pi.sh` stamps the version into
  a staged copy of the frontend instead.
- Under ivi-homescreen the map demo once stopped presenting frames after a
  long run (page-flip events reported lost). Long runs on the test Pi on
  2026-09-24 and 2026-09-25 (freeze-watch, music and map for hours) showed
  no freeze. ADR-019's frame forcing in `main.dart` was a flutter-pi
  workaround; ivi-homescreen does not need it, it was removed in 0.23.0
  (#37, see ADR-019).
- There is no rollback path any more: `main` builds with emb_cli too, and the
  flutter-pi packaging is gone.

**Update (December 2026):** "No native plugin on the Pi" no longer holds.
Embedder plugins are still disabled (`DISABLE_PLUGINS=ON`), but two platform
views come in past emb: `video_grabber` (the reversing camera) and
`ihs_maplibre_view` (the map drawn by MapLibre Native, #269, #270). Neither is
an in-tree ivi-homescreen plugin, so `build_pi.sh` builds each against the
same shell build emb used and puts it into the bundle's `lib/`. The MapLibre
map is chosen with `CARNINE_MAP_RENDERER`; flutter_map stays the default.

---

## ADR-021: NavigationService - Routing, Position and Place Search in the Backend

**Status:** Accepted (September 2026)

**Context:**
The navigation page embeds the offline map `local_map` from
`DerKleinePunk/flutter_local_map` (plan: `docs/plan-carnine2-integration.md`
there; trade fair on 6 November 2026). The library calls routing, position
and place search only through its own interfaces (`RoutingProvider`,
`PositionSource`, `PlaceSearch`). ADR-013 keeps logic out of the frontend,
and ADR-015 makes gRPC the only contract, so these three belong in the
backend behind a new service. The contract was agreed with the map library's
maintainers before any code was written.

**Decision:**
Add `NavigationService` to `carnine.proto`:

- `GetNavigationStatus` - whether the router answers, which position source
  is active (none, serial GPS mouse, NMEA replay) and whether it has a fix.
- `SearchPlaces` - name search over `germany_names.db` (rusqlite, FTS5).
  `near` is part of the request from the start; the backend may ignore it
  in v1. Since 2026-09-26 ranked as `OfflineGeocoder` in local_map 0.5.0,
  with each hit's `area` (the locality it belongs to) and `near` searching
  50 km around first, given a names database built since September 2026.
- `GetLocationName` (added 2026-09-26) - street, locality and district at a
  position (default: current fix), for "where am I" without a route. The
  library's `ReverseGeocoder` interface in the frontend asks it, so the
  names database keeps a single reader, the backend.
- `ComputeRoute` - origin (default: current fix) to destination, with the
  instruction language (BCP-47, default `de-DE`).
- `GetReplayRoute` - the route of the running NMEA replay, map-matched with
  Valhalla's `/trace_route`, so position and route on the fair stand come
  from the same recording. A configured replay whose tour cannot be read
  (the image before the map data is installed) runs no source: status and
  fixes report `POSITION_SOURCE_NONE`, not a replay the map keeps asking for.

  Both ask Valhalla with `turn_lanes` (#159): each `Maneuver` carries the
  lanes before it, left to right, as Valhalla's raw bit masks
  (`directions`, `valid`, `active`; lanes without arrows left out). Which
  lane to light up is the map library's rule (`RoutingLane.fromMasks`,
  `LaneGuidance`), not the backend's. The frontend shows the lanes only if
  at least one lane is valid, by default in the turn card from 2 km before
  the maneuver (`turn_by_turn_card.dart`, 0.24.0). Since #305 the driver can
  show them large over the map instead and from 500 m or 1 km; the choice is
  kept in `UiState` (#304, docs/06 scenario 3d point 8). No second
  request is needed; the answer only grows a little (Frankfurt-Wiesbaden:
  7 %).
- `StreamPositions` - fixes at the source's rate (1 Hz), heading unsmoothed.
- `SetTrackRecording` - switches recording of the driven track on or off
  (`[navigation] track_directory`, see docs/07 "Recording drives").

Conventions: SI units (metres, seconds, degrees, m/s); failures as gRPC
status codes (`UNAVAILABLE` router down, `NOT_FOUND` no route or no replay,
`FAILED_PRECONDITION` no origin and no fix, `INVALID_ARGUMENT` bad
coordinates); maneuver types are Valhalla's numbering passed through;
timestamps are GPS time, because the Pi has no RTC. Route progress, heading
smoothing and off-route handling stay in the map library for v1 (since
local_map 0.7.0 it detects leaving the route and asks `ComputeRoute` again,
with the course at the start in `origin_heading_degrees`, so Valhalla does not
send the driver back to turn);
`StreamGuidance` is reserved for after the fair.

For the fair the backend talks to a native `valhalla_service` on
`127.0.0.1:8002` (systemd, no container). Linking `libvalhalla` into the
backend follows later and does not change this contract.

Exception to "the frontend only speaks gRPC": the map reads its vector tiles
directly from the MBTiles file. Rendering needs thousands of tile reads per
second of panning; routing them through gRPC would add latency without any
logic to protect.

**Rationale:**
- The library's data models already fit; the gRPC adapters in the frontend
  stay thin and hold no logic.
- One source of routing and position keeps voice guidance (ADR-024/025) able
  to use the same route in the backend later.
- Map-matching the replay avoids a demo where the arrow runs beside the line.

**Consequences:**
- New backend dependencies: an HTTP client for Valhalla, NMEA parsing,
  serial port access, rusqlite with FTS5 for the names database.
- Map data (MBTiles, names, Valhalla tiles) must be deployed to the target
  and needs a larger SD card than the 4 GB one in the test device. The image
  ships Valhalla as `carnine-valhalla.deb` and the `[navigation]` drop-in, but
  not the data: about 7.5 GB come separately through `deploy_maps.sh`
  (`resources/debos/README.md`).
- The example client `media_grpc_client` gets a command for every new RPC.

**Update (December 2026):** Map data now comes as country packages
(`carnine-install-maps`, #184, #187, #194); routes stay inside the installed
countries (`navigation/border.rs`). All of DACH is about 31 GB. Besides FTS5,
the place search has a typo-tolerant word index (`navigation/word_index.rs`,
`fst`, #172). The clock comes from GPS (`navigation/clock.rs`); a DS3231 RTC
is optional.

---

## ADR-022: Backend Runtime Identity - Dedicated System User

**Status:** Accepted

(Numbered ADR-013 until 2026-09-30, when the duplicate numbers were resolved.)

**Context:**
The backend needs access to audio hardware, media data, logs, and its runtime
configuration. Running it as `root` would provide unnecessary privileges, while
using the interactive `pi` account would couple the service to a human login.

**Decision:**
Run the backend as the dedicated system user `carnine`, without an interactive
login. The user is a member of the `audio` group and owns the backend's media
and log directories. (Current state: the image adds it to `audio`, `render`,
`video` and `input`; the backend unit adds `dialout` and `CAP_SYS_TIME`, the
frontend runs as `carnine` too, see docs/07.) The configuration directory is owned by `root:carnine`
and is group-writable so the backend can persist validated updates atomically.

**Rationale:**
- **Least privilege**: The backend does not need a root shell or unrestricted filesystem access
- **Stable deployment**: Service permissions do not depend on the `pi` user's login
- **Hardware access**: Audio access is explicit through the `audio` group
- **Atomic configuration updates**: Group write access to `/etc/carnine` permits temporary-file replacement without making the file world-writable

**Alternatives considered:**
- `root` – unnecessary privileges and greater impact of a backend vulnerability
- `pi` – interactive account and unclear service ownership
- World-writable configuration – insecure and not acceptable for a service that accepts remote configuration requests

**Consequences:**
- The system image must create the `carnine` user and required directories
- The systemd units (`carnine-backend.service`, `carnine-frontend.service`) run with `User=carnine` and `Group=carnine`
- Changes to the backend's required device or filesystem access must be reflected in the image recipe and this decision

---

## ADR-023: Offline-First Data Strategy - Cache with Sync

**Status:** Accepted

(Numbered ADR-014 until 2026-09-30, when the duplicate numbers were resolved.)

**Context:**
Connectivity is intermittent (vehicle may lose signal). Navigation maps, preferences, and vehicle history must remain available offline.

**Decision:**
Backend caches all necessary data locally (SQLite) and syncs with remote services when connectivity is available. UI always reads from cache; background sync keeps cache updated.

**Implementation note (v0.9.3):** The system is fully offline today: maps
(MBTiles, read by the frontend) and routing (local Valhalla) are on the
device, and there is no remote service to sync with yet.

**Update (December 2026):** The first connection to the internet exists:
traffic on German motorways from the Autobahn GmbH, fetched by the frontend
every 5 minutes, and **off by default** (opt-in,
403a845). It is not cached and not synced; without a network the route just
has no traffic. "Cache with sync" as decided here was never built: everything
the car PC needs is on the device, and nothing is synced.

**Rationale:**
- **Reliability**: System works without network; critical for in-vehicle use
- **Performance**: Local cache is faster than network requests
- **Resilience**: Graceful degradation when offline; data converges when rejoined

**Alternatives considered:**
- Cloud-only – fails without network; unacceptable for vehicle environment
- No caching – forces network dependency; poor performance

**Consequences:**
- Need to implement sync logic and conflict resolution
- Data consistency complexity (what if offline changes conflict with server state?)
- Excellent user resilience and performance

---

## ADR-024: Speech Recognition and Voice Control - sherpa-onnx for Offline ASR

**Status:** Accepted, not implemented (v0.15.0: no microphone input, no
`SpeechService`, no `[speech]` configuration). Refined on 2026-10-10 after
measurements with recordings (see "Findings 2026-10-10" below): wake word
"Hey Navi", no push-to-talk, music turned down for the command. Building it
waits for a USB microphone in the car; the measurements are to be repeated
with it. The proto sketch below predates the current contract: `AudioEvent`
is now `AudioEventType event` plus `message`, so new audio events would be
new `AudioEventType` values rather than `oneof` fields.

(Numbered ADR-017 until 2026-09-30, when the duplicate numbers were resolved.)

**Context:**
Voice control is a natural interaction method for in-vehicle systems, allowing hands-free operation while driving. The system requires speech recognition that works offline (no cloud dependency), respects privacy (GDPR-compliant), runs efficiently on Raspberry Pi 4, and integrates with the existing audio architecture.

**Decision:**
Use [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) as the speech processing toolkit for offline Automatic Speech Recognition (ASR), Voice Activity Detection (VAD), and optional keyword spotting (wake-word detection). Integrate microphone input into the existing audio manager architecture.

Refined on 2026-10-10:
1. **Activation by wake word "Hey Navi"**, detected by sherpa-onnx keyword
   spotting with the English gigaspeech model (3.3 M parameters, about 15 MB),
   which listens all the time. No push-to-talk: a button while driving is not
   practical, and steering-wheel buttons are not reachable in every car, old
   cars often have none.
2. **On the wake word, turn the music down or pause it** (the way
   `music_under_percent` does for turn announcements, docs/26), so the
   command is heard without music.
3. **The command is read by the German NeMo FastConformer model**
   (`sherpa-onnx-nemo-stt_de_fastconformer_hybrid_large_pc-int8`, 99 MB) up to
   the end of speech (VAD), then matched fuzzily against the known commands
   ("Naviigere" → navigiere, "zwölf" → 12). Afterwards the music returns.
4. **Microphone over USB**, addressed by ALSA card name, not number (see
   Consequences).

**Rationale:**
- **Fully offline**: No cloud dependency; all processing on-device ensures privacy and eliminates network latency
- **GDPR-compliant**: No voice data leaves the device
- **ARM64/Raspberry Pi support**: Proven to run efficiently on embedded ARM processors
- **Comprehensive feature set**: Provides ASR, VAD, keyword spotting, speaker diarization, and TTS in one toolkit
- **ONNX Runtime**: Uses optimized neural models with low latency
- **Rust bindings available**: Can be integrated directly into the Rust backend
- **Active maintenance**: Regular updates and model releases via GitHub and Hugging Face
- **Multi-language**: Supports German and English models

**Alternatives considered:**
- **CMU Sphinx / Pocketsphinx** – older technology; less accurate; limited model updates
- **Vosk** – good offline option but heavier resource footprint; less modular than sherpa-onnx
- **Mozilla DeepSpeech** – no longer actively maintained (archived project)
- **Google Cloud Speech / AWS Transcribe** – requires network; privacy concerns; violates offline-first principle
- **Whisper (OpenAI)** – excellent accuracy but too resource-intensive for Raspberry Pi 4 real-time use; `whisper-base`, small enough for the Pi, was unusable on the German recordings of 2026-10-10
- **Canary 180M** (sherpa-onnx, German among four languages) – the best texts on 2026-10-10, also for free destinations, but slower than real time on the Pi 4 (see Findings); kept in mind for destinations if they become important
- **Push-to-talk** (on screen or a steering-wheel button) – rejected 2026-10-10, see Decision
- **A wake word of our own, "Hey Carnine"** – not a German word, and no ready model knows it: the English keyword model found none of about 40 spoken, and the German models wrote everyday words ("kann nein", "Hey, Königin"), which would trigger in normal talk; only a model trained for it would do, which is a large effort
- **"Hey Kit"** – one short syllable, found 1–2 times out of 5–7 by the English model and never by NeMo-de; dropped
- **Echo cancellation instead of turning the music down** – PipeWire's `echo-cancel` does not fit: carnine-pc runs neither PipeWire nor PulseAudio, the backend plays through cpal straight to ALSA. The WebRTC echo canceller as a library inside the backend could work, since the backend produces the music and announcements itself; not tried. USB microphone arrays with built-in echo cancellation need the playback to run through them, which ours does not (HDMI or jack)
- **I2S MEMS microphone** – the Pi's PCM/I2S pins are taken: GPIO 18 (fan PWM) and GPIO 19 (backlight PWM), and the other hardware PWM pins, GPIO 12/13, are UART5 to the power supply. I2S also only reaches a few centimetres, while the microphone belongs near the driver

**Findings 2026-10-10:**
Recordings on jeep-pi with the microphone of the USB reversing
camera (16 kHz mono, in a room, near 30 cm and far 1–2 m), evaluated with
sherpa-onnx 1.13.8, one thread. The tools, with model downloads and how to
repeat the measurements, are in `resources/tools/speech/`; the recordings
and full output stay on the shared drive (`mikrofon-test-2026-10-10/`), not
in the repository.

| What | Result |
|---|---|
| Commands, 38 pieces, 179 s speech | NeMo-de: commands mostly right, spelling bumpy ("Naviigere zu Frankfurt am Main", "Hauptstrae"); Canary best ("Liederbach Hauptstraße"); whisper-base unusable |
| Speed on carnine-pc (Pi 4, one thread on core 2, frontend and backend running) | NeMo-de RTF 0.35: a 2 s command in 0.6–0.7 s, 5–6 s commands in 1.8–2.1 s. Canary RTF 1.55: 2.0–2.3 s and 7.1–7.5 s. 32 °C, `throttled=0x0` |
| "Hey Navi", keyword model, music at moderate level | 4 of 5–7 |
| "Hey Navi", keyword model, loud music through an amplifier (about as loud at the microphone as speech from 30 cm) | 5 of 10, so said twice at times |
| "Hey Navi", NeMo-de with loud music | mangled ("Heyna wie", "Herry Navi"); the VAD takes music for speech (43 s in 361 s), so NeMo-de is not a wake-word detector |
| False triggers | 0 in about 10 min of music and 2 min of talk with traps such as "das Navi sagt links" or "hey, ich hab Hunger" |

Not measured yet: "Hey Navi" without music, the keyword spotter's CPU load
next to the map, engine noise, and a microphone close to the driver.

**Audio Architecture Integration:**
The existing audio manager (see ADR-016 and `docs/20-media-backend-plan.md`) must be extended to coordinate multiple audio sources:

**Audio sources with priorities:**
- **Critical (highest)**: Navigation announcements, system sounds
- **Interactive (medium)**: Speech recognition (microphone input + processing)
- **Background (lowest)**: Media player (music/audio)

**Ducking strategies** (configurable in `carnine.toml`):
- **Pause**: Lower-priority source is paused during higher-priority activity
- **Duck**: Lower-priority source volume reduced to configurable level (e.g., -20dB)
- **Mix**: Both sources play simultaneously (only for compatible combinations)

When speech recognition is active, the audio manager:
1. Signals the media player to duck or pause (via audio manager events)
2. Grants exclusive microphone access to the speech service
3. Processes audio through sherpa-onnx ASR pipeline
4. After speech ends (VAD-detected or manual stop), releases microphone
5. Signals media player to resume normal volume/playback

**Proto Contract:**
Introduce a new `SpeechService` in `carnine.proto` alongside `MediaService` and `AudioService`:

```protobuf
service SpeechService {
  rpc GetVersion(VersionRequest) returns (VersionResponse);
  rpc StartListening(StartListeningRequest) returns (StartListeningResponse);
  rpc StopListening(StopListeningRequest) returns (StopListeningResponse);
  rpc StreamSpeechEvents(StreamSpeechEventsRequest) returns (stream SpeechEvent);
  rpc SetLanguage(SetLanguageRequest) returns (SetLanguageResponse);
  rpc ExecuteCommand(ExecuteCommandRequest) returns (ExecuteCommandResponse);
}

message SpeechEvent {
  oneof event {
    TranscriptionUpdate transcription = 1;    // Live transcription during speech
    CommandRecognized command = 2;            // Recognized command with intent
    CommandExecuted executed = 3;             // Confirmation of execution
    SpeechError error = 4;                    // Error during recognition
  }
}

message CommandRecognized {
  string intent = 1;                          // e.g., "play_media", "navigate_to"
  map<string, string> entities = 2;           // e.g., {"artist": "Kensington Road"}
  float confidence = 3;                       // 0.0 - 1.0
}
```

Extend `AudioService` events:
```protobuf
message AudioEvent {
  oneof event {
    // ... existing events ...
    MicrophoneStarted microphone_started = 7;
    MicrophoneStopped microphone_stopped = 8;
    SpeechDetected speech_detected = 9;
    SpeechEnded speech_ended = 10;
  }
}
```

**Command routing:**
A `CommandRouter` component in the backend maps recognized intents to service actions:
- `"play_media"` + `{"artist": "X"}` → `MediaService.SearchMedia` + `PlayMedia`
- `"pause"` → `MediaService.Pause`
- `"navigate_to"` + `{"location": "Y"}` → `NavigationService.StartRoute` (future)
- `"volume_up"` → Audio system volume control (future)

**Configuration in `carnine.toml`:**
```toml
[audio]
backend = "alsa"         # or "pulse"
output_device = "plughw:0,0"
input_device = "plughw:CARD=<name>,DEV=0"  # Microphone by ALSA card name; plug converts to 16 kHz mono
ducking_behavior = "duck"    # or "pause", "mix"
ducking_level_db = -20       # Volume reduction during ducking

[speech]
enabled = true
language = "de-DE"           # or "en-US"
model_path = "/usr/share/carnine/speech-models"
vad_threshold = 0.5          # Voice Activity Detection sensitivity
wake_word = "Hey Navi"       # keyword spotting, English model (see Findings)
```

**Implementation phases:**
Reordered on 2026-10-10, since without push-to-talk the wake word comes first:
1. **Phase 1**: USB microphone input, "Hey Navi" keyword spotting, music down,
   NeMo-de for the command, fuzzy matching of fixed commands (louder, quieter,
   next track, end navigation, how far is it)
2. **Phase 2**: destinations ("navigiere nach …", "fahre nach Hause") through
   the place search, which needs a home address; maybe Canary for free
   destinations if NeMo-de's spelling is not good enough
3. **Phase 3**: echo cancellation in the backend, advanced NLU, spoken
   confirmations (TTS, ADR-025)

Estimate of 2026-10-10: phase 1 and 2 together about
6–9 days backend, 1.5–2.5 days UI, 2–2.5 days documentation; after the trade
fair on 6 Nov 2026, like BLE (#71) and the audio device choice (#48), because
it touches audio and CPU where announcements and map are stable now.

**Consequences:**
- A USB microphone must be present: a clip-on microphone near the driver (sun visor, headliner), on a USB extension if needed, not on the USB hub with the SSD. The first one to try is a USB lavalier microphone (MillSO MUSBWhx-200B, ordered 2026-10-10). It becomes another ALSA card, so it is addressed by card name: the card order of the outputs (docs/07, "Audio output") must not shift when it is plugged in
- The backend has no PipeWire or PulseAudio; microphone input would go through cpal/ALSA like the output. Without a microphone, library or model the backend runs on without speech, as with the announcements (ADR-025)
- `libsherpa-onnx-c-api.so` from the `carnine-voice` package (1.13.8) already contains keyword spotter, recognizer and VAD; the models (keyword about 15 MB, NeMo-de 99 MB, silero VAD 0.6 MB) must be packaged in the image
- Audio manager becomes more complex (coordinates output + input, multiple source priorities)
- Speech recognition adds CPU/memory load; must be profiled on Raspberry Pi 4. NeMo-de runs only for a command; the keyword spotter listens all the time and has not been measured next to the map yet. Turn announcements use core 3, so the cores must be chosen with care
- Tested with German speech only: the English keyword model hears "Hey Navi" in German pronunciation, and NeMo-de only reads German. An English user interface would need its own model and test
- Privacy-friendly: all voice data stays on-device; no cloud API keys needed
- Commands are processed in real-time without network latency
- Future TTS integration (sherpa-onnx also supports TTS) enables full voice assistant experience;
  TTS is in use for turn announcements since 2026-10-06 (ADR-025)

**Related decisions:**
- ADR-016 (Media Architecture) – audio manager concept, event streams
- ADR-004 (SQLite) – potential for voice command history/preferences storage
- ADR-008 (Error handling) – speech errors propagate via `anyhow::Result`
- ADR-010 (Logging) – speech processing logged via `tracing`

**References:**
- [sherpa-onnx GitHub](https://github.com/k2-fsa/sherpa-onnx)
- [sherpa-onnx Rust bindings](https://github.com/k2-fsa/sherpa-onnx/tree/master/sherpa-onnx/rust)
- Issues: #15 (Microphone/Speech Backend), #16 (Audio Manager), #17 (Command Parser), #18 (Speech UI)

---

## ADR-025: Spoken Turn Announcements - On-Device TTS with sherpa-onnx

**Status:** Accepted, implemented (feature/backend 2e65a6f, 2026-10-06; first
in the release after 0.13.0)

**Context:**
For the trade fair on 2026-11-06 navigation should speak its turn
instructions, offline and in German, on the Raspberry Pi 4 that also renders
the map. Two variants were weighed: recorded clips put together (A, low risk,
fixed phrases only) and real speech synthesis (B, any street name, risk of
CPU load and late sentences). A measurement on carnine-pc came first.

**Decision:**
Variant B (Michael, 2026-10-06):
- sherpa-onnx 1.13.8 with the Piper voice "thorsten" (CC0), loaded by the
  backend at run time (`dlopen`), packaged as `carnine-voice`.
- Both voices, `thorsten-medium` (default) and `thorsten-low`, in the image;
  `[voice] voice` switches.
- One synthesis thread pinned to core 3, the voice loaded once, a cache keyed
  by the text.
- The map library (local_map) decides what is spoken and when and names the
  sentences ahead (`PrepareAnnouncements`); the backend speaks
  (`Announce`), mixes and keeps switch and loudness.
- No second synthesis thread.

**Rationale:**
- Pinned to one core the synthesis left the map's raster thread waiting no
  longer than without it; two unpinned threads made the UI thread wait
  18.9 ms/s instead of 1.3, with stops up to 277 ms.
- Preparing ahead makes the announcement itself only play a file: on the way
  2–51 ms late, at the start under 1 s with backend 2e65a6f.
- Two threads would be only 1.7 times as fast and cost the map a second core.

**Consequences:**
- About 132 MB more in the image.
- The first sentences after a route is set need seconds; the demo waits 15 s
  before driving.
- Only German: with another UI language the navigation stays silent, since
  Valhalla's texts would come in that language and the voice is German.
- Without the package the backend runs silently; WSL and CI need nothing.

**References:** [26 – Spoken Turn Announcements](26-turn-announcements.md),
issue #110 (switch and loudness in the settings)

---

## ADR-026: Boot Logo Until the First Frame, Frontend Beside the Backend

**Status:** Accepted, implemented (feature/backend 3295d6d and a8c238b,
2026-10-25; first in the release after 0.20.0). Supersedes the Plymouth part
of ADR-019.

**Context:**
Since ADR-019 Plymouth quit as soon as systemd was done, and the frontend
started only after the backend reported ready. On carnine-pc (v0.20.0 image,
2026-10-25, seconds after the kernel) the logo showed from 2.2 s, Plymouth
quit at 6.8 s, the backend was ready at 10.0 s, and the frontend's first
picture came at 15.5 s: **8.7 s of black panel** between logo and UI.

**Decision:**
- **Logo until the first frame:** `carnine-frontend.service` runs
  `plymouth deactivate` before it starts ivi-homescreen (`ExecStartPre=-+`,
  fails quietly without Plymouth). A drop-in for `plymouth-quit.service`
  orders it after the frontend and replaces its command with
  `plymouth quit --retain-splash`. Both ship in the frontend package
  (`src/frontend/debian/plymouth-quit-carnine-frontend.conf`, installed as
  `/lib/systemd/system/plymouth-quit.service.d/carnine-frontend.conf`), not
  in the image build, because they only work together: the drop-in alone
  would let Plymouth hold the display while the frontend wants it.
- **Frontend beside the backend:** the frontend unit no longer has
  `After=carnine-backend.service`; `Wants=` still pulls the backend in. The
  frontend connects with retries anyway (#52, #54).

**Rationale:**
- No repeat of the ADR-017 deadlock: there Plymouth kept DRM master until
  the frontend was ready. `plymouth deactivate` gives DRM master up before
  the frontend starts and only leaves the picture on the panel; the wait for
  `plymouth-quit` no longer blocks the frontend from drawing.
- Measured on carnine-pc (spare SD, three reboots, screenshots of the
  scanout every 1.5 s): with the logo handover no black picture was seen,
  start page at 15.7 s (15.5 s before); with the frontend beside the backend
  as well, start page at 12.9 s (13.2 s with the built package, first
  picture 12.6 s) and the trade fair map at 17.5 s instead of about 20.9 s.
  `NRestarts` 0, no failed units.
- Preloading the graphics libraries (Mesa) was measured and dropped: with an
  empty cache the frontend set up its graphics in 0.31 s. The about 3 s it
  takes on the first start after Plymouth come from something else (first
  full mode change on the monitor, assumed); not followed further.

**Consequences:**
- The frontend log shows "UNAVAILABLE … retrying" lines once at every start
  until the backend listens, 0.5–2.5 s later. That is normal.
- A flicker shorter than the 1.5 s between screenshots at the change from
  logo to UI is not ruled out by the measurement; watched on the panel of
  carnine-pc (2026-10-25), nothing flickered.
- If the frontend does not become ready, `plymouth-quit` waits at most for
  its 30-second start timeout (a frontend that fails earlier releases it at
  once); the `getty@tty1` fallback of ADR-019 is unchanged.
- The package test `src/frontend/debian/tests/package-deb-test.sh` checks
  start order and handover in the built `.deb` (7 of 9 checks fail on the old
  files) and runs in CI.

**References:** [06 – Runtime View](06-runtime.md), scenario 1; ADR-017,
ADR-019; issue #37 (start under ivi-homescreen)

---

## ADR-027: Updates on Request - Signed GitHub Releases, minisign, Root Helper

**Status:** Accepted (signing decided 2026-10-15), implemented (#148;
tested on carnine-pc 2026-12-01; image seeds its cache 5cb4cff, 2026-12-03),
in `feature/backend` with PR #399, first in 0.25.0. The UI is #20.

**Context:**
Until now a new version reached a device as Debian packages over SSH
(`deploy_pi.sh`) or as a new SD card. A car has no laptop next to it. The
device should learn by itself that there is a newer version and install it
when the driver asks. Constraints: the backend runs as `carnine` without
root (ADR-022); the car may lose power at any time; the network is a phone
hotspot or nothing; nobody may be able to push software into the car
without Michael's key.

**Decision:**
- **Source:** the GitHub releases of the repository, read through the
  public REST API without a token. Releases are made as drafts (devices do
  not see them) and published only after they are signed.
- **Signature:** minisign (Ed25519) over `SHA256SUMS`; the trusted comment
  names the release (`carnine2 X.Y.Z`). The backend checks it itself with
  the Rust crate `minisign-verify`; no GPG on the device.
- **Two keys:** a main key signs every release; an emergency key is used
  only when the main key is lost or leaked, to sign a release whose backend
  package brings a new main key. A valid signature of either is enough. The
  public parts ship in the backend package
  (`/usr/share/carnine/update-keys/`); the secret parts, each protected by
  its own password, are only with Michael and backed up in several places.
- **Only on request, never while driving:** check at start (after 60 s) and
  on request; download and install only on request; install refused while
  the GPS receiver reports more than 1.5 m/s.
- **Root helper:** the backend starts the template unit
  `carnine-update@<version>.service`, allowed by a polkit rule that permits
  nothing else. The helper trusts nothing in the backend's cache: it copies
  the files to its own folder, checks the copies against the keys in the
  fixed folder and runs apt on them.
- **Never older from GitHub:** only a newer `X.Y.Z` counts as an update;
  going back works only from the device's own cache.
- **Whole packages:** backend and frontend in every release, Valhalla and the
  voice only when they changed.

**Rationale:**
- minisign keys and signatures are two short lines; a key can be printed on
  paper and typed back. The check is a small pure-Rust crate, while GPG
  would have needed a keyring and an extra program on the device.
- Signing the list instead of each package means one signature per release
  and one step for Michael (`release_sign.sh X.Y.Z`).
- The version in the signed comment keeps an old, validly signed list from
  being presented as a newer release.
- A second, offline key avoids the dead end of a lost main key, where every
  device would need a new image.
- The helper checks again on copies: `carnine` owns the cache and could
  otherwise swap a file between the backend's check and apt.
- During the install the power supply goes into service mode: apt restarts
  the backend, and the supply's watchdog would otherwise switch the Pi off
  in the middle of dpkg.

**Alternatives considered:**
- **GPG**: rejected, see above.
- **A/B partitions and delta updates** (the earlier plan in §8.8): rejected
  for now. They would need a new partition layout and boot switching for
  every image, while the parts that change between versions are a few
  Debian packages. Kernel and firmware stay with apt or a new image.
- **Automatic install at ignition off**: rejected. The car may be switched
  off for good at that moment, and the driver should know that the device
  changes.
- **An own update server**: not needed while GitHub serves the releases;
  `[update] source` can point elsewhere (a test server, for example).

**Consequences:**
- Every release needs Michael's signature before it is published; an
  unsigned release is reported on the device as "not signed yet".
- GitHub allows 60 unauthenticated requests an hour per address; the
  backend asks only at start and on request.
- A device with a wrong clock cannot check (TLS); it reports "clock wrong".
- If both secret keys are lost, devices keep running, but the update on
  request no longer works until a new image or packages installed by hand
  bring new keys. An unsigned or older release is never installed, so a lost
  key cannot break a device.
- On ignition off the backend waits up to 11 s for a running install to
  finish and only then shuts down; the power supply cuts the power 15 s
  after ignition off. Known limit: an install that takes longer is cut off
  and can leave dpkg half done, and only `dpkg --configure -a` by hand
  repairs it.
- The image of a signed release brings that release in its update cache,
  so the first update already has a way back.

**References:** [07 – Deployment View](07-deployment.md), "Updates on
request from GitHub releases"; [08 – Cross-cutting Concepts](08-crosscutting.md)
§8.8; [CONTRIBUTING.md](../CONTRIBUTING.md), "Signed release for the update
on the device"; ADR-022; issues #148, #20

---

## ADR-028: MapLibre Native as a Second Map Renderer, Platform Views Past emb

**Status:** Accepted, implemented (#269, #270, 2026-12-02; part of 0.24.0).
flutter_map stays the default; the switch in the settings is #261.

**Context:**
The map (local_map) draws its vector tiles with flutter_map and
vector_map_tiles: tiles are rendered to images in Dart and turned with the
map, in 45° steps for the labels (§8.11). local_map 0.13 can draw the same
map with MapLibre Native instead, through the ivi-homescreen platform view
of `ihs_maplibre_view`. Embedder plugins are disabled on the Pi
(`DISABLE_PLUGINS=ON`, ADR-020), and that plugin is not in the
ivi-homescreen tree, so emb leaves it out of the bundle. The reversing camera
(`video_grabber`) had the same problem before.

**Decision:**
- The frontend can draw the map with MapLibre Native. `CARNINE_MAP_RENDERER`
  chooses: `flutterMap` (default), `maplibre` or `auto`. With `maplibre` or
  `auto`, local_map falls back to flutter_map by itself where the MapLibre
  view cannot run, and logs why.
- Platform views that are not ivi-homescreen plugins are built by
  `build_pi.sh` against the same shell build emb used for the bundle, and go
  into the bundle's `lib/`, which the start script puts on
  `LD_LIBRARY_PATH`. This holds for `ihs_maplibre_view` (with the pinned
  MapLibre Native libraries and the glyphs) and for `video_grabber`.

**Rationale:**
- A second renderer can be tried on the device without giving up the one
  that runs; without the setting nothing changes.
- Building the views beside emb keeps `DISABLE_PLUGINS=ON` and needs no fork
  of ivi-homescreen. Building against the same shell build keeps the views
  matching `libihs_shared.so.1`.

**Consequences:**
- Two renderers share one style and one set of tiles; a style change has to
  work in both.
- The frontend package grows by the MapLibre libraries and glyphs and
  depends on `libglib2.0-0t64`; their licences ship in
  `/usr/share/doc/carnine-frontend/maplibre-licenses.txt`.
- An ivi-homescreen update has to be checked against both platform views.
- Not decided yet: whether MapLibre becomes the default.

**References:** [07 – Deployment](07-deployment.md) (map renderer),
[08 – §8.11](08-crosscutting.md); ADR-020; #261, #269, #270

---

## ADR-029: Music from the Phone through the Backend's Own Mixer

**Status:** Accepted, implemented (#225, PR #311, 2026-12-06; part of 0.24.0).
Pairing with Secure Connections `on`, not `only`, since #333 (#327).

**Context:**
The driver wants to play music from the phone (Bluetooth A2DP) and control it
from the car (AVRCP). The car PC already has one audio path: the backend's
mixer, which lowers the music under announcements and feeds four speakers or
the AC-3 chain (ADR-032). A phone stream played by a separate program
(`bluealsa-aplay`) would bypass all of that.

**Decision:**
- BlueZ and bluez-alsa run on the image; the backend talks to BlueZ over
  D-Bus (zbus) for pairing, trust and AVRCP, and serves `BluetoothService`.
- The phone's audio is captured from bluez-alsa's ALSA PCM with the `alsa`
  crate (cpal cannot open a device by name), paced to the mixer's clock
  (buffer `[bluetooth] buffer_ms`, 500 ms) and
  played through the backend's own mixer as a second source.
  `bluealsa-aplay` is masked.
- Pairing only in a window the driver opens, by comparing a six-digit code;
  Just Works, PIN and passkey entry are refused. Services only for paired
  phones and only A2DP and AVRCP. Bluetooth is off by default.
- Between the sources the last one started wins; playing the own music sends
  the phone `Stop` over AVRCP.

**Rationale:**
- One mixer means announcements, volume, four speakers and AC-3 work for the
  phone exactly as for the own music.
- Code comparison keeps strangers from pairing in a car park.

**Consequences:**
- The backend has to keep a live stream on its own clock in step with the
  output: a pacer with a 500 ms buffer adjusts by at most 0.5 %.
- Bluetooth is another attack surface and shares 2.4 GHz with the WLAN (11).
- Without an adapter, or without bluetoothd, the backend runs on and reports
  Bluetooth as unavailable.

**References:** [28 – Music from the Phone](28-music-from-phone.md);
#225, #311, #327, #333

---

## ADR-030: Controls - the Backend Switches the IO Board, the Power Supply Switches Itself

**Status:** Accepted, implemented (ControlService; boost on overheating
#70; reset on exit 902053e).

**Context:**
The car has consumers to switch (lights, pumps, the case fan) and an
amplifier that must come on only when the car PC is ready. Some relays sit on
the power supply board, which has its own firmware and its own reasons to
switch (ignition, battery). It was not written down who switches what.

**Decision:**
- Switches and sliders for the driver are **controls** of the backend
  (`ControlService`): switches are pins of an MCP23017 on I²C, sliders are
  sysfs PWM channels; a `demo` chip only keeps the state. What an id means
  in hardware comes from `[[controls]]`; the UI sees only id, name, type and
  state. The display backlight is a hidden PWM control.
- The backend keeps their state in SQLite (`control_state`), sets it again at
  start where `restore` says so, retries a missing chip every 5 s, and puts
  the chips into reset (all off) when it stops.
- The **amplifier relay Rel3** on the power supply is switched by the
  backend with the supply's commands `3` and `6`, tied to the supply's RUN
  state and the UI being ready. The supply's other relays (the Pi's own
  power) are switched by its firmware alone.

**Rationale:**
- One generic service lets the page grow from configuration, without code
  for every consumer.
- The Pi's own power must not depend on the Pi; the amplifier must, so it
  never clicks or hums while the car PC starts or stops.

**Consequences:**
- A new chip type is a new binding in `controls.rs`. The first ones after
  the IO board and PWM are devices at an MQTT broker (ADR-040).

**References:** [05](05-building-block.md), [06 – Scenario 5](06-runtime.md),
[23 – Power Supply](23-power-supply.md)

---

## ADR-031: Power Supply Link - Serial Protocol, Sign of Life, Announced Power-Off

**Status:** Accepted, implemented (sign of life and state since v0.6.0,
POWEROFF → shutdown e1aa949, Rel3 9730edf, service mode and `$` #232,
`$` after the D-Bus #325; #36).

**Context:**
In the car the power supply AuPrV1_1 (later the CarNine motherboard) switches
the Pi with the ignition and must cut a Pi that hangs, but must not cut one
that is still writing to the SD card. It speaks a simple serial protocol of
its own (firmware in `firmware/powersupply/`).

**Decision:**
- The backend owns the serial line (`/dev/powersupply`, USB serial or UART)
  and sends the sign of life `+` once a second from the moment the line is
  open. The supply's watchdog fires about 3 s after the last `+` and goes to
  POWEROFF; the power goes 5 s later, which cannot be cancelled.
- When the supply reports POWEROFF (ignition off, battery low), the backend
  shuts the Pi down through logind.
- When the Pi powers off by itself, the backend sends `$` as its last act, so
  the supply keeps the power for 15 s instead of cutting it after the
  watchdog. It asks systemd whether this is a power-off (not a reboot, not a
  restart of the backend alone) and sends nothing when it cannot tell.
- For maintenance the UI holds the supply in its service mode (`!`, watchdog
  off) until `?`; the backend sends it again on every new connection.
- systemd restarts a crashed backend after 1 s (`RestartSec=1`), well within
  the watchdog.

**Rationale:**
- The backend already runs all the time and knows when the UI is up; a
  separate daemon would be one more process to keep alive.
- A wrong `$` on a restart would cut the power, so doubt means silence.

**Consequences:**
- The backend unit is ordered after `dbus.service`, or the question to
  systemd on the way down fails and `$` never goes out (#36, 2026-12-11).
- A backend that crashes five times within 10 s is given up by systemd; then
  the watchdog cuts the Pi, and with the ignition on it starts again.

**References:** [23 – Power Supply](23-power-supply.md); #36, #232, #325

---

## ADR-032: Audio Output - Card by Name, Four Channels, AC-3 Outside the Backend

**Status:** Accepted, implemented (`output_card` #48 4c9a7ae, by name also
with the AC-3 image #250/#254; four channels fdc3b66, AC-3 chain 037837a).

**Context:**
The Pi 4 has three sound cards (two HDMI, the jack), and which one becomes
card 0 depends on module load order. Cars differ: the panel's speakers over
HDMI, an amplifier on the jack, or front and rear speakers behind a 5.1
decoder that takes multichannel sound only as AC-3.

**Decision:**
- The image fixes card 0 by its variant (`options snd slots=…`): HDMI0 for
  `hdmi` and `hdmi-ac3`, the jack for `jack`. The installation can name
  another card in `[audio] output_card`; the backend opens it by its
  ALSA name, before any thread runs.
- `[audio] channels = 4` (or 6) opens the output with front and rear
  channels. The mixer plays announcements only in front and lowers the music
  only there; `rear_percent` scales the rear.
- AC-3 is made outside the backend: ALSA's default device leads through a
  softvol control into the ALSA loopback, and `carnine-ac3.service` (ffmpeg)
  encodes from there to HDMI. The image variant `hdmi-ac3` sets this up.
- These are installation values: read at start, changed in the expert page
  (ADR-035).

**Rationale:**
- A fixed card 0 makes the default work on every Pi of a variant without a
  setting.
- Encoding in a service keeps the backend's output plain PCM and the encoder
  replaceable; the volume sits before the encoder, because a bitstream
  cannot be scaled.

**Consequences:**
- `deploy_pi.sh` must not touch `/etc/asound.conf`, which belongs to the
  AC-3 chain (#336).

**References:** [07 – Audio output](07-deployment.md#audio-output),
[20 – Media Backend Plan](20-media-backend-plan.md); #48, #250, #254, #336

---

## ADR-033: Traffic from the Internet, Opt-In

**Status:** Accepted, implemented (403a845, 2026-11-15; switch in the
settings #179).

**Context:**
Everything the car PC needs runs on the device (ADR-023). Traffic jams on
the route are useful when a phone hotspot or WLAN is there. The Autobahn GmbH
offers traffic messages for German motorways without a key.

**Decision:**
- The frontend fetches the messages itself, through local_map's
  `AutobahnTrafficService`, every 5 minutes while a route is set, colours the
  route and adds the delay to arrival and duration.
- It is **off until the driver switches it on**; the backend only keeps the
  switch (`traffic_enabled` in the UI state, schema 15).

**Rationale:**
- It is the first request that leaves the car, so it must not happen
  without the driver's choice.
- The map library already has the service; routing and the map stay
  offline.

**Consequences:**
- Without a network the route has no traffic; nothing else changes.
- Only German motorways; other countries, and the car without internet, need
  another source: traffic over DAB+ (TPEG) is planned in #344.
- 08 lists it, with NTP, as the outgoing connections.

**References:** [06 – Scenario 3d](06-runtime.md), ADR-023; #179

---

## ADR-034: Routing Packages per Country, Routes Kept Inside Them

**Status:** Accepted, implemented (#184, #187 in 0.22.0; #194 2026-11-20).

**Context:**
One Valhalla extract for the whole area is large (all of DACH about 31 GB
with the map) and the same for every device. Testers should install only the
countries they drive in, from a USB stick or a share, without a development
machine.

**Decision:**
- Valhalla's tiles are cut per country along the Geofabrik border
  (`routing-<land>` packages); tiles at a border go into both neighbours.
  `carnine-install-maps` merges the installed countries into one
  `valhalla_tiles.tar`, which Valhalla reads like a whole-area extract. All
  countries must come from the same build.
- A route that leaves the installed countries is computed again with thin
  rings along the border passed to Valhalla as `exclude_polygons`
  (`navigation/border.rs`).

**Rationale:**
- Large Valhalla tiles carry the neighbours' main roads; without the
  exclusion, Berlin–Vienna with Germany and Austria installed ran through the
  Czech Republic, where the device has no map.
- Excluding only where the route left costs next to nothing; sending all
  rings with every route cost 1.3 s on a Pi 4.

**Consequences:**
- Adding or removing a country rewrites the tar and needs room for a second
  copy meanwhile.
- Map tiles and the names database stay one package per area.

**References:** [07 – Deployment](07-deployment.md) (routing by country),
ADR-021; #184, #187, #194

---

## ADR-035: Installation Values on an Expert Page, Behind the Exit Password

**Status:** Accepted, implemented (#138, #192 2026-11-20; texts in the UI
language #217; exit password #51).

**Context:**
Some values are set once per car (audio output, reverse gear source, power
supply). Changing them meant SSH and a TOML drop-in. `UpdateConfiguration`
could write the whole configuration but no client used it, and it wrote back
empty the sections its message did not carry.

**Decision:**
- The backend describes the values the page may change in a schema
  (`install_settings.rs`); the page builds its fields from it and knows no
  key itself. Texts come in the UI's language.
- `SaveInstallSettings` needs the exit password, checks the whole
  configuration with the new values and writes nothing if it would not
  start; otherwise it writes `config.d/99-ui.toml` and keeps the previous
  file as `.bak`. The values take effect at the next start.
- A `99-ui.toml` that would not start the backend is left out at start.
  Since #410 every other drop-in is treated the same way, and an unusable
  `config.toml` gives way to the built-in defaults (see ADR-007).
- `UpdateConfiguration` is removed.
- The exit password ("Exit" and the expert page) is kept as an Argon2id hash;
  a changed one goes into `config.d/30-exit-password.toml`.

**Rationale:**
- A schema in the backend keeps validation in one place and lets a new
  value appear without a frontend change.
- A drop-in of its own survives a deployment and can simply be deleted.
- A wrong value must never keep the car PC from starting.

**Consequences:**
- Driver settings stay out of TOML (SQLite, ADR-004); lists such as
  `[[controls]]` stay in the files.
- Secrets are never part of the schema.

**References:** [08 – §8.6](08-crosscutting.md), ADR-007; #51, #138, #192, #217

---

## ADR-036: Reverse Gear as One Status, Camera Picture in the Frontend

**Status:** Accepted; GPIO and demo source implemented (907f85b,
2026-11-20), CAN source implemented (#137, PR #393, 535b827, 2026-12-18;
tested against `vcan`, not yet on a car). Camera settings #79.

**Context:**
In reverse the screen should show the reversing camera at once and go back
afterwards. Where the signal comes from depends on the car: a reversing
light through an optocoupler on a GPIO, or a message on the car's CAN bus.

**Decision:**
- The backend turns every source into one status `IN`/`OUT`/`UNKNOWN`
  (`SystemService.Get/StreamReverseGear`). `[reverse_gear] source` chooses
  `gpio`, `can`, `demo` or `none`. A line or CAN interface that cannot be
  read, or a CAN message that stops coming, is `UNKNOWN`, never `OUT`.
- The CAN source reads one bit field of one message over SocketCAN
  (`data[can_byte] & can_mask == can_value`), all of it from the
  configuration, and never sends on the bus. Setting up the interface (bit
  rate) is left to the system.
- The frontend switches to the camera page while the gear is in. The picture
  comes from the `video_grabber` platform view, which reads the V4L2 device
  itself; the backend only keeps the camera settings (`CameraService`) and
  lists the devices.
- The grabber prefers UYVY, then MJPEG/JPEG, then YUYV.

**Rationale:**
- One status keeps the frontend the same for every car.
- Video never passes through gRPC; the frame path stays short.

**Consequences:**
- `SetReverseGear` works only with the demo source, so no client can
  overrule the car.
- Which CAN message carries the gear has to be found out per car
  ([24](24-can-adapter-mcp2515.md#reverse-gear-from-can)).
- Some old webcams (`gspca`) freeze the Pi and are not supported.

**References:** [07 – Deployment](07-deployment.md) (camera, reverse gear),
[24 – CAN Adapter](24-can-adapter-mcp2515.md); ADR-028; #79, #137, #191

---

## ADR-037: System Time from GPS, or from a DS3231 Module

**Status:** Accepted, implemented (`navigation/clock.rs`; DS3231 in the
image, tried 2026-10-10/11).

**Context:**
The Pi has no battery-backed clock, and in the car there is usually no
network for NTP. Logs, tracks and the clock on the screen need the right
time.

**Decision:**
- The image loads the driver for an optional DS3231 module on I²C; with it
  the kernel sets the clock at boot.
- Without it, with `set_system_clock = true`, the backend sets the clock from
  the first valid GPS fix: only while the kernel reports it as not
  synchronized, only when more than 2 s off, once per start. The unit grants
  `CAP_SYS_TIME` for this.
- NTP always wins when a network is there.

**Rationale:**
- GPS is there anyway for navigation; the module covers the time before the
  first fix.

**Consequences:**
- Without module and fix, the time is the one saved at the last shutdown.
- The replay source never sets the clock.

**References:** [07 – Clock without network](07-deployment.md#clock-without-network),
ADR-021

---

## ADR-038: Licence Texts Served by the Backend

**Status:** Accepted, implemented (#123, 0.24.0).

**Context:**
Whatever is passed on (images, devices at the trade fair) must carry the
licence texts of the software in it, and a source offer for GPL/LGPL parts.
The packages install their texts under `/usr/share/doc`; the frontend should
not need to know these paths.

**Decision:**
- The packages carry complete `copyright` files (the backend's Rust crates
  generated at build time, ivi-homescreen, MapLibre, Valhalla, the voice) and
  the image a source offer.
- `SystemService.GetLicenses` reads a fixed list of these files and hands
  them out; a missing file is left out. The frontend adds its own Flutter and
  Dart licences and shows all under Settings → System → Licences.

**Rationale:**
- The backend reads files on the device anyway; the UI stays independent of
  packaging.

**Consequences:**
- A new package with its own licence needs an entry in `licenses.rs`.

**References:** [07 – Deployment](07-deployment.md) (licences); #123

---

## ADR-039: A Linux Desktop as a Second Place to Run

**Status:** Accepted, implemented (`run_linux.sh`, #287, 6479c3d,
2026-12-04; CI `run-linux.yml`).

**Context:**
Building for the Pi needs the emb workspace, ivi-homescreen and a device.
Others who want to try or develop CarNine have a normal Linux PC.

**Decision:**
`./run_linux.sh` builds and runs CarNine on an x86_64 Debian 13 desktop: the
backend natively, the frontend as a GTK window of 1024×600. Nothing is
installed, no service is set up, no root is needed. A CI job checks that the
script keeps working.

**Rationale:**
- A low entry: one script, the distribution's packages plus Rust and
  Flutter.

**Consequences:**
- The desktop runs the Flutter Linux runner, not ivi-homescreen. Left out
  compared with the car: routing (no Valhalla), the MapLibre map, the
  reversing camera, spoken announcements and the hardware (GPS mouse, power
  supply, Bluetooth).
- Release testing stays on the Raspberry Pi 4.

**References:** [07 – §3.5](07-deployment.md); #287

---

## ADR-040: Switches at an MQTT Broker, Home Assistant Discovery Both Ways

**Status:** Accepted, implemented (#134: `feature/mqtt`,
`feature/mqtt-discovery`, merged into `feature/backend` with PR #392,
3eaa51e, 2026-12-18). Tested with unit tests, end to end against a test
broker, and with the backend in WSL against mosquitto 2, on 2026-12-13
also with an ESP32 at that broker that announces a switch, a light and a
number; not yet on a Pi. Still open in #134: TLS to the
broker, more kinds of control (push buttons, readings).

**Context:**
Not every car has the IO board (ADR-030). Campers and vans often switch
their lights, pumps and awnings over MQTT already (Tasmota, Shelly,
ESPHome, Zigbee2MQTT, Home Assistant, Node-RED). The page "Controls" should
work with those devices, and the car PC's own controls should be visible to
such a system. The question came up whether Rust can load drivers as
plug-ins, like a DLL in C++.

**Decision:**
- A control can have `chip = "mqtt"`. The backend connects to one broker
  (`[mqtt] broker`) with `rumqttc`, MQTT 3.1.1 over plain TCP, in the
  backend process. It connects only when a control uses MQTT or
  `publish_controls` is on.
- **Topics by hand:** a switch sends `payload_on`/`payload_off` to `topic`,
  a slider its level 0–100. With `state_topic`, what the device reports
  there is the state on the page.
- **Someone else's device (#134 A):** with `discovery_id` the backend reads
  the device's Home Assistant discovery config instead (`switch`, `light`
  with or without brightness, `number`). It does not rebuild Jinja
  templates: a `value_template` is read only as a plain path, anything else
  needs `state_path`.
- **Our own controls at the broker (#134 B):** with `publish_controls = true`
  (off by default) the backend announces its own switches and sliders by
  discovery and takes commands on `<base>/<id>/set`. A command goes through
  the same path as a touch on the page. Retained commands are ignored.
- **Nothing is sent by itself:** not at start, not on a reconnect, not when
  the backend exits. A restart of the car PC never switches off what
  someone else switched on. `restore = true` is the one exception and sends
  the last value on the first connect.
- Controls with MQTT are unavailable (greyed out) while the broker is gone
  and, for a discovered device, while it reports itself offline.
- **No loadable `.so` drivers.** MQTT itself is the extension point: behind a
  broker anyone connects what they want, configured only. Should third
  parties ever need their own drivers, they would run as a separate process
  behind a small gRPC interface.

**Rationale:**
- One protocol reaches most home automation devices without code per
  device; discovery saves typing topics by hand.
- A plug-in in the backend process could bring down music, navigation and
  announcements with one bug. Rust has no stable ABI either. A broker or a
  separate process keeps faults outside the backend.
- Sending nothing by itself keeps two systems that switch the same device
  from fighting after a restart.

**Consequences:**
- The broker is a second way to switch the car's relays. With
  `publish_controls` anyone who may publish on `<base>/<id>/set` at that
  broker switches them. Its access control (user, password, ACLs) is the
  only protection, and without TLS the password travels in clear text in
  the LAN ([08 – §8.3](08-crosscutting.md), risk 11 in
  [11](11-risks-debt.md)).
- `controls.rs` has two more bindings (`Mqtt`, `Discovered`). The planned
  `ControlDriver` trait, which would make a new chip type a driver of its
  own, is not built yet.
- The connection reconnects on its own and waits longer after every
  failure, up to 30 s.

**References:** [05](05-building-block.md), [06 – Scenario 5](06-runtime.md),
[07 – Switches over MQTT](07-deployment.md#switches-over-mqtt), ADR-030;
#134; example in `resources/config/carnine.toml`

---

## Decision Rationale Summary

These decisions collectively create a system that is:
- **Safe**: Type-safe languages (Rust, Dart) prevent entire classes of bugs
- **Performant**: Async concurrency and optimized serialization minimize latency
- **Reliable**: Offline-first caching and error handling ensure robustness
- **Maintainable**: Clear module boundaries and strong typing aid long-term development
- **Testable**: Separated frontend/backend and gRPC allow component testing without UI
- **Privacy-focused**: Voice recognition runs entirely on-device with no cloud dependency
