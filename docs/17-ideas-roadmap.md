# Ideas & Roadmap

## Current Priorities

These are the next concrete work items after the current backend and image integration:

1. ~~Validate UDisks2 add/remove and mount events with a real USB device on the Raspberry Pi.~~ Done on 2026-09-23 with a MUSIK-labelled stick on the test Pi. It uncovered two defects that had made the feature unusable: the NUL terminator in the UDisks2 mount path, so no volume was ever seen as existing, and a library event stream without a snapshot, so the offer was broadcast before the UI had subscribed. Follow-ups: debouncing the UDisks2 event storm (#25, done on 2026-09-27: one scan per burst) and a global notification area, because the banner only exists on the media page (#24).
2. ~~Investigate audio pause latency and intermittent dropouts.~~ Closed on 2026-09-23 after listening on the target hardware: with the decoder no longer burning a core on a full ring buffer, playback and pause behave. Closed on listening, not on a measurement - reopen if it returns. The stop click/pop was resolved separately: it comes from the HDMI sink losing its IEC958 carrier when the PCM stream closes, not from the backend (see [20 – Media Backend Plan](20-media-backend-plan.md#audio-regression-measurements)).
3. Standardize frontend error states and recovery actions, then verify the 1024x600 layout on the Raspberry Pi.
4. Verify the complete image boot path after power cycles, including service recovery and graceful `SIGTERM` shutdown.
5. Establish a first CI pipeline for formatting, tests, and cross-build checks. Done: [`ci.yml`](../.github/workflows/ci.yml) runs fmt, clippy (blocking), tests and a native arm64 release build.

## Feature Ideas

### Short-term Ideas
- [x] Define first stable `.proto` contract for core control messages (`src/proto/carnine.proto`); telemetry messages are still open (CAN)
- [x] Implement minimal end-to-end vertical slice (frontend button -> backend RPC -> response)
- [x] Frontend connection banner handling (heartbeat call every 5 s, #58); a separate backend health endpoint was not needed so far
- [x] Create reproducible local build scripts for backend and frontend (`build_pi.sh`, `run_wsl.sh`)

### Media: Before Implementation
- Detailed working plan: [20 – Media Backend Plan](20-media-backend-plan.md)
- [ ] Run a WSL FFmpeg spike before Raspberry Pi work
	- [x] Confirm WSLg PulseAudio endpoint and FFmpeg availability
	- [x] Confirm MP3, FLAC, and OGG decoding in WSL
	- [x] Play the repository MP3 through FFmpeg and WSLg PulseAudio
	- [x] Validate external FFmpeg process from an isolated Rust example
	- [x] Exercise process-level play, pause, and stop commands
	- [x] Validate direct ffmpeg-next library decoding and PCM output
	- [x] Investigate pause latency and intermittent audio dropouts — gone once the decoder stopped spinning on a full ring buffer; judged by ear on the Pi, not measured
	- [x] Investigate residual click/pop at the end of `stop` — reproduced with plain `aplay` on digital silence at both 44.1 and 48 kHz, so it is the HDMI sink, not our signal path
	- [ ] Compare with a fully buffered audio implementation
	- [x] Verify Debian package availability and planned backend packaging
	- [ ] Compare external FFmpeg process with direct library integration
	- [x] Verify audible output and target audio device on Raspberry Pi
	- [x] Document the selected audio stack for the Debian image
- [x] Document and approve the first `MediaService` and `AudioService` protobuf contract
- [x] Define typed `ConfigService` RPCs for reading and updating runtime configuration
- [x] Define media, playlist-entry, queue-entry, source, scan, and service-version identifiers
- [x] Define SQLite schema and migration strategy for media, playlists, and resume state
- [x] Implement explicit complete media-library rescan with progress and error stream
- [x] Implement backend media search for title and artist
- [x] Implement persistent playlists and temporary queue semantics
- [x] Implement backend-owned playback state and play/pause/stop/next/previous
- [x] Add RestartCurrentTrack without losing the queue (#7)
- [x] Expose active playlist context in player snapshots and restore it in the frontend (#10)
- [x] Add direct queue-entry selection without changing queue order (#11)
- [x] Implement initial player snapshot and library rescan event stream
- [x] Implement live player and audio event streams
- [x] Package the selected audio dependencies in the Debos image and backend Debian package

### Media: Deferred
- [x] USB medium plugin/service and automatic mount or insertion detection (`storage_events.rs`, ADR-014)
- [x] Define and document systemd/D-Bus storage-event integration (selected `udisks2` API) before implementation
- [x] Implement the systemd-managed storage event listener for block-device add/remove and mount-state changes, then notify the media service
- [x] Validate UDisks2 add/remove and mount events with a real USB device on the Raspberry Pi
- [ ] Settings UI for media folders and playlist resume mode
- [ ] Queue editing and advanced queue operations (seek ±30 s #8 and shuffle #9 are done)
- [ ] M3U import/export
- [ ] Party mode
- [ ] Gapless playback and cross-fading
- [ ] Equalizer/SoundCurve
- [ ] Video playback
- [ ] Separate volume groups and full audio-system policy
- [ ] Multichannel (5.1) output: pass channel count and layout from FFmpeg through to cpal instead of the fixed `-ac 2` stereo downmix, so navigation prompts can go to the front speakers only; hardware still open (HDMI audio extractor, USB multichannel card, or car DSP), see `20-media-backend-plan.md` "FLAC auf dem Pi"
- [ ] Conflict handling for concurrent control clients
- [ ] Robust recognition of moved files using hashes or other content identity

### Medium-term Ideas
- [ ] Integrate CAN telemetry ingestion with bounded update rates and UI throttling
- [ ] Add offline cache synchronization strategy for navigation/media metadata
- [ ] Introduce authenticated LAN remote control endpoint (no WAN exposure)
- [ ] Add service recovery validation on power cycles (graceful `SIGTERM` shutdown with saved resume state is implemented; the power-cycle test with the power supply is open, #36)
- [x] Install the backend Debian package and its systemd unit as part of the Debos image build

### Long-term Vision
- [ ] Companion app operating only inside trusted LAN/VPN boundary
- [ ] OTA update hardening with staged rollout and rollback validation
- [ ] Field diagnostics package (logs, metrics snapshot, health report export)

## Enhancement Suggestions

### Frontend (Flutter)
- [ ] Standardize error-state widgets and recovery CTAs
- [ ] Add performance instrumentation for frame pacing on Raspberry Pi 4
- [ ] Define responsive layout constraints for 1024x600 and fallback sizes
- [x] Create a Debian package for the Flutter frontend, matching the backend package

### Backend (Rust)
- [x] Finalize UDS-based gRPC transport behavior and reconnect policy (`server_transport.rs`, reconnect fixed in #44)
- [ ] Add structured error taxonomy and context propagation
- [x] Add configuration layering (defaults, file, env overrides)
- [x] Implement validated, atomic TOML configuration updates through `ConfigService`

### Infrastructure / DevOps
- [x] Establish GitHub Actions pipeline (lint, test, native arm64 build)
- [ ] Define a reproducible ARM64 audio-build environment for CI/CD: the local
	Pi-derived `/tmp` sysroot used by the cpal spike is not suitable for CI.
	Compare an ARM64 container/native runner with pinned Debian FFmpeg/ALSA
	development packages and a version-matched target sysroot.
- [ ] Evaluate aptly-based local Debian repository/cache for CI/CD and Debos image builds, so package updates and image rebuilds do not require downloading the same packages from the internet repeatedly
- [ ] Add deployment checklist and script templates for Pi provisioning
- [ ] Add firewall baseline enforcement test (LAN-only inbound policy)

## Notes
Roadmap items must reference one of: quality goals, ADRs, or risk entries.
Any feature that changes protocol boundaries requires ADR update before implementation.
