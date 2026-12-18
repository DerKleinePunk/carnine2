# 11 Risks and Technical Debt

Identify risks and areas of technical debt, along with mitigation strategies.

**Owner** names the GitHub account that looks after a risk: `DerKleinePunk`
(maintainer: backend, image, packaging, documentation) or `Daoniyella` (user
interface). There are no teams.

---

## Risks

### 1. Backend Dependency & Single Point of Failure

| Attribute | Value |
|-----------|-------|
| **Risk** | UI completely depends on backend; if backend crashes, entire system is non-functional |
| **Impact** | High — Complete system failure; user cannot interact with CarPC |
| **Likelihood** | Medium — Process crashes, memory leaks, or infinite loops possible |
| **Mitigation** | • Auto-restart mechanism for backend process<br>• Supervisor/systemd service to manage backend lifecycle<br>• Health check / heartbeat every 5-10s<br>• Clear error UI when backend unavailable |
| **Status** | Partly mitigated — both services run under systemd with `Restart=on-failure`; the frontend detects a lost or frozen backend through a heartbeat (`backend_heartbeat.dart`: every 5 s a `GetServiceVersion` call with a 3 s deadline) and shows a connection banner (#58). With the car power supply the risk reaches further: the backend sends the sign of life, so a backend that stays down makes the supply cut the Pi about 3 s later. Hence `RestartSec=1`; after five crashes within 10 s systemd gives up, the Pi is cut and starts again with the ignition on (ADR-031) |
| **Owner** | DerKleinePunk |

### 2. ARM Architecture Compatibility

| Attribute | Value |
|-----------|-------|
| **Risk** | Rust crates may not have ARM builds; build failures on Raspberry Pi 4 |
| **Impact** | Medium — Project cannot deploy to target hardware |
| **Likelihood** | Medium — Some crates may need custom compilation or alternatives |
| **Mitigation** | • Test all dependencies on ARM64 early<br>• Use `cargo audit` + `cargo tree` to check for ARM-only crates<br>• Maintain compatibility matrix of known-good versions<br>• Have fallback crates if primary ones fail |
| **Status** | Mitigated — CI builds the backend natively for arm64; it analyzes and tests the frontend and builds it as a Linux x86_64 release (`run-linux.yml`); the arm64 bundle for the Pi is built with emb in `build_pi.sh` only. Both run on Pi 4 and Pi 3 |
| **Owner** | DerKleinePunk |

### 3. Resource Constraints on Raspberry Pi 4

| Attribute | Value |
|-----------|-------|
| **Risk** | Memory (4 GB), CPU, and disk space may be insufficient; performance degradation |
| **Impact** | Medium-High — App slowness, unexpected crashes, poor UX |
| **Likelihood** | Medium — Depends on feature scope and optimization effort |
| **Mitigation** | • Profile app early on RPi4 hardware<br>• Set strict performance budgets (CPU, memory, startup time)<br>• Use lazy-loading, pagination, caching where possible<br>• Monitor metrics: RSS, CPU %, frame rate |
| **Status** | Partly mitigated — profiled on the Pi 4: map frame times and long runs, announcements with the map (speech on its own core), camera latency ([10](10-quality-requirements.md), [26](26-turn-announcements.md)). Still open: storage, since maps and routing for all of DACH take about 31 GB, and the BIGTREETECH Pi2 with 2 GB is not tested regularly |
| **Owner** | DerKleinePunk |

### 4. gRPC over Unix Sockets — Custom Transport Implementation

| Attribute | Value |
|-----------|-------|
| **Risk** | Unix socket integration details in chosen gRPC stack may require adapter code and careful testing |
| **Impact** | Medium — Significant complexity; potential bugs in IPC layer; performance implications |
| **Likelihood** | Medium-High — Depends on final library/runtime choices |
| **Mitigation** | • Validate UDS approach with a minimal end-to-end spike early<br>• Test reconnection logic, error handling, and lifecycle behavior<br>• Ensure protobuf code generation is automated in build.rs<br>• Document socket path, permissions, and connection model thoroughly |
| **Status** | Mitigated — `server_transport.rs` serves tonic on a Unix socket, `build.rs` generates the protobuf code, reconnect fixed in #44 |
| **Owner** | DerKleinePunk |

### 5. Dependency Updates & Breaking Changes

| Attribute | Value |
|-----------|-------|
| **Risk** | Minor/patch updates in Rust crates or Flutter packages may introduce breaking changes |
| **Impact** | Medium — Unplanned refactoring; build failures |
| **Likelihood** | Medium — Open-source ecosystem evolves rapidly |
| **Mitigation** | • Lock dependencies to tested minor versions (`Cargo.lock`, `pubspec.lock`)<br>• Regular (monthly) audit: `cargo audit`, `flutter pub outdated`<br>• CI/CD runs dependency checks on each PR<br>• Maintain upgrade changelog / decision log |
| **Status** | Mitigated — lock files are versioned; CI builds an SBOM and checks it with grype on each push and PR, `build_pi.sh` writes an SBOM and CVE report per package and the image recipe one for the image (#41). Upgrades remain a manual decision |
| **Owner** | DerKleinePunk |

### 6. Security: Unix Socket Access Control

| Attribute | Value |
|-----------|-------|
| **Risk** | Unix Socket (local IPC) has incorrect filesystem permissions; other local processes could eavesdrop/hijack communication |
| **Impact** | Medium — If another process on RPi4 is compromised, could intercept vehicle commands |
| **Likelihood** | Low — Sockets are local-only; requires privilege escalation or running untrusted code on RPi4 |
| **Mitigation** | • Set strict permissions on Unix socket: `0600` (owner read/write only)<br>• Enforce that only intended UI process can connect to socket<br>• Use systemd socket activation with user constraints<br>• Validate all IPC messages (don't trust local peers)<br>• Document socket path and access model |
| **Status** | Mitigated — socket mode defaults to `0600` (`CARNINE_SOCKET_MODE` or config to change), runtime directory `0700` |
| **Owner** | DerKleinePunk |

### 7. Embedder and Pinned Forks

| Attribute | Value |
|-----------|-------|
| **Risk** | The frontend runs only under ivi-homescreen built with emb (ADR-020); there is no way back to flutter-pi. Several dependencies are our own forks pinned to commits: local_map, the flutter_map plugins, video_grabber, ihs_maplibre_view |
| **Impact** | Medium — An ivi-homescreen or Flutter update can break the platform views or the build; a fork falls behind its upstream |
| **Likelihood** | Medium — Flutter and ivi-homescreen move fast |
| **Mitigation** | • Pins in `pubspec.yaml` and the emb workspace, raised on purpose<br>• Long runs on the Pi after an update (`freeze-watch`)<br>• The Linux desktop (`run_linux.sh`) as a second place where the frontend runs |
| **Status** | Open — accepted with ADR-020 |
| **Owner** | DerKleinePunk |

### 8. Hard Power Loss and the SD Card

| Attribute | Value |
|-----------|-------|
| **Risk** | Power goes while the Pi writes: a loose cable, a crash of the supply, the watchdog cutting a hung Pi |
| **Impact** | High — A damaged file system or SD card; the car PC does not start |
| **Likelihood** | Medium — Cars have bad contacts and voltage drops at engine start |
| **Mitigation** | • Shutdown through the power supply (POWEROFF, `$`, ADR-031)<br>• State in SQLite with transactions; the journal kept in RAM<br>• Power-cycle test (#36) |
| **Status** | Partly mitigated — the planned path is tested; a cut in the middle of writing is not protected against (no read-only root, no A/B) |
| **Owner** | DerKleinePunk |

### 9. Bluetooth

| Attribute | Value |
|-----------|-------|
| **Risk** | Pairing that fails on some phones (#327), Bluetooth and WLAN sharing 2.4 GHz, the phone's clock drifting against the output, and a radio interface open to the car park |
| **Impact** | Medium — No music from the phone, dropouts, or an unwanted device paired |
| **Likelihood** | Medium — Phones differ widely |
| **Mitigation** | • Off by default; pairing only in a window with code comparison; only A2DP and AVRCP (ADR-029)<br>• Pacer that follows the phone's clock<br>• WLAN on 5 GHz where possible |
| **Status** | Partly mitigated — tried with a few phones only |
| **Owner** | DerKleinePunk, Daoniyella |

### 10. Heat and Supply in the Car

| Attribute | Value |
|-----------|-------|
| **Risk** | A car in summer gets much hotter than the room where the Pi was measured; the supply voltage drops at engine start |
| **Impact** | Medium-High — Throttling, stutter, or a reset during the drive |
| **Likelihood** | Medium — Not measured in the car yet |
| **Mitigation** | • Overheating warning with hysteresis and fan boost (#70)<br>• Case with fan<br>• Power supply with its own converter and battery protection |
| **Status** | Open — temperatures measured indoors only |
| **Owner** | DerKleinePunk |

### 11. Device Security in a Network

| Attribute | Value |
|-----------|-------|
| **Risk** | On a hotspot or WLAN the device can be reached: SSH is on with password login and the image's default password; there is no firewall; avahi announces the device. With an MQTT broker and `publish_controls` (ADR-040), anyone allowed to publish at the broker switches the car's relays, and the broker password travels without TLS |
| **Impact** | High — Anyone on the same network can log in while the default password is set |
| **Likelihood** | Medium — Depends on the owner changing the password |
| **Mitigation** | • A warning on every login while the default password is set<br>• The Waveshare image needs an SSH key at build time (password login still works)<br>• The backend opens no network port of its own<br>• MQTT is off unless configured, announcing our own controls is off by default; the broker's users and ACLs decide who switches |
| **Status** | Open — no firewall, no forced password change |
| **Owner** | DerKleinePunk |

### 12. Time Source

| Attribute | Value |
|-----------|-------|
| **Risk** | Without a DS3231 module, network or GPS fix, the clock starts from the time saved at the last shutdown |
| **Impact** | Low — Wrong times in logs, tracks and on the screen until the first fix |
| **Likelihood** | Medium — Underground car parks, a cold start without GPS |
| **Mitigation** | • Clock from GPS (ADR-037)<br>• Optional DS3231 module |
| **Status** | Mitigated with the module; otherwise accepted |
| **Owner** | DerKleinePunk |

---

## Technical Debt

### Backend (Rust)

| Item | Description | Impact | Effort | Priority |
|------|-------------|--------|--------|----------|
| **Error Handling Standardization** | Mix of `.map_err()`, `?`, and `.unwrap()`; no consistent pattern | Medium | Low | Medium |
| **Logging / Observability** | Done: `tracing` to stdout and `backend.log` (capped at 50 MB) | Medium | Medium | Done |
| **Test Coverage** | Measured in CI on every run (89.8 % of lines on 2026-11-15). The gaps are code that needs hardware or the OS (socket start, udev, ALSA, sound card, system clock); that is checked on the device | Medium | Medium | Medium |
| **API Documentation** | Missing doc comments on public functions; unclear contracts | Medium | Low | Medium |
| **Module Organization** | May need refactoring as complexity grows (mod.rs structure review) | Low | Medium | Low |
| **gRPC + Unix Socket Integration** | Done: `tonic` server & client over Unix sockets (`server_transport.rs`) | Medium | Medium | Done |
| **Protobuf Code Generation** | Done: `build.rs` generates the code from `src/proto` | Medium | Low | Done |
| **Async Runtime Tuning** | `tokio` config (thread pools, timers) not optimized for RPi4 | Medium | Medium | Medium |
| **Configuration Management** | Done: TOML with `config.d` drop-ins and `CARNINE_*` overrides | Medium | Low | Done |
| **CAN (ADR-006)** | ADR-006 decided CAN over RS232 with a custom driver; the reverse gear from CAN (#137) uses SocketCAN, like the MCP2515 planned on SPI0 ([24](24-can-adapter-mcp2515.md)). ADR-006 is marked superseded; a new ADR for CAN telemetry is still missing | Low | Low | Low |
| **Voice Input (ADR-024)** | Decided, not built; waits for the microphone | Low | High | Low |
| **Guidance Stream** | `StreamGuidance` is only reserved in the contract; route progress lives in the frontend's map library | Low | Medium | Low |

### Frontend (Flutter)

| Item | Description | Impact | Effort | Priority |
|------|-------------|--------|--------|----------|
| **State Management** | Manual ChangeNotifier; may become unwieldy as app grows | Medium | Medium | Medium |
| **Error UI Patterns** | Error handling in multiple places; inconsistent user messaging | Medium | Low | Medium |
| **Test Coverage** | Measured in CI on every run (88.1 % of lines on 2026-11-15, without generated gRPC code). Gaps: the gRPC adapters, which tests replace with fakes; no integration tests on the device | Medium | Medium | Medium |
| **Responsive Design** | May need tuning for various screen sizes / orientations | Low | Medium | Low |
| **Performance Profiling** | Done for the map, the announcements and the camera (10); no regular measurement after each release | Medium | Medium | Medium |
| **Navigation Structure** | Router/navigation pattern unclear; may need refactoring | Medium | High | Medium |
| **Localization i18n** | Done: 15 languages in `lib/l10n/translations/` | Low | Medium | Done |

### DevOps / Infrastructure

| Item | Description | Impact | Effort | Priority |
|------|-------------|--------|--------|----------|
| **CI/CD Pipeline** | Done: GitHub Actions runs fmt, clippy, tests, analyze, an arm64 build and an SBOM/CVE check on each PR; deployment is still manual | High | High | Done |
| **Backend Autostart** | Done: `carnine-backend.service` and `carnine-frontend.service` in the Debian packages | High | Low | Done |
| **Deployment Process** | Scripted: `build_pi.sh`, `deploy_pi.sh` and the debos image recipe (`docs/07-deployment.md`) | High | Medium | Medium |
| **Monitoring & Logging** | No centralized logging; hard to diagnose failures in field | Medium | Medium | Medium |
| **Image Management** | Building documented (`resources/debos/`, docs/07); distribution is manual | Medium | Medium | Low |

### Documentation Debt

| Item | Description | Impact | Effort | Priority |
|------|-------------|--------|--------|----------|
| **Architecture Decision Log** | ADRs are available, but consistency checks against quality/risk docs must be maintained continuously | Medium | Low | Medium |
| **API Specification** | Done: `src/proto/carnine.proto`, events in docs/21 | High | Medium | Done |
| **Setup/Deploy Guide** | docs/07 with scripts and the image recipe | High | Low | Low |
| **Code Comments** | Business logic not explained; future maintainers confused | Medium | Low | Medium |

---

## Debt Retirement Plan

### Phase 1 (Immediate — Next Sprint)
- [x] Implement CI/CD pipeline (GitHub Actions or similar)
- [x] Add systemd service for auto-restart backend
- [x] Convert deployment guide into reproducible scripts/checklists
- [ ] Standardize error handling patterns (Rust `anyhow`, Flutter `try-catch`)
- [ ] Network hardening of the image: firewall, no password login over SSH (risk 11)

### Phase 2 (Short-term — Next 2-4 Weeks)
- [x] Achieve ≥ 70% test coverage (Rust + Flutter): 89.8 % / 88.1 % of lines, measured in CI since 2026-11-15
- [x] Set up structured logging (Rust: `tracing`; Flutter: `package:logging`)
- [x] Implement gRPC over Unix sockets with tonic (custom tower transport)
- [x] Finalize `.proto` definitions and automate code generation in `build.rs`
- [x] Profile performance on RPi4 hardware (map frame times, long runs, announcements and camera on the Pi, see 10 and docs/26)

### Phase 3 (Medium-term — Next Month)
- [x] Document all API contracts: `src/proto/carnine.proto` is the contract, with comments per RPC (no OpenAPI needed)
- [ ] Refactor state management if complexity exceeds thresholds
- [ ] Security audit & penetration testing
- [ ] Set up production monitoring / alerts

---

## Assumptions & Dependencies

- Assumes Rust dependency ecosystem has ARM64 support for chosen crates
- Assumes ivi-homescreen with Flutter on ARM64 stays stable enough for daily use (risk 7)
- CI runs on GitHub Actions, including a free native arm64 runner
- Test devices: Raspberry Pi 4 (carnine-pc, jeep-pi)
