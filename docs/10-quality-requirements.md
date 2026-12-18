# 10 Quality Requirements

List the quality attributes (performance, security, maintainability, etc.) and how they are addressed.

## Quality Goals (Priority Order)

| # | Quality Attribute | Target | Rationale |
|---|-------------------|--------|-----------|
| 1 | **Safe power handling** | The Pi never loses power while it writes; it never drains the battery | A car cuts power without warning; an SD card can break on a hard power loss |
| 2 | **Reliability** | A crashed backend is back within the power supply's watchdog (about 3 s); a lost backend shows on screen | The UI fully depends on the backend, and the supply cuts a silent Pi |
| 3 | **Responsiveness** | The map and the UI do not stutter while driving with music; announcements come on time | The driver looks only briefly; a late "turn right" is useless |
| 4 | **Start time** | Start page as soon as possible after power on (measured: about 13 s after the kernel) | The car starts and drives off |
| 5 | **Maintainability** | Style checks and tests in CI; line coverage reported on every run | Two code bases, few people |
| 6 | **Robustness** | A missing part (sound card, GPS, Bluetooth, IO board, power supply) never stops the rest | Every car is built differently |
| 7 | **Security** | Nothing reachable from outside the car without the driver's choice | The car PC sits in a car park and on a phone hotspot |

---

## Quality Scenarios

### Scenario 1: Backend Connection Loss
- **Trigger:** The backend crashes or freezes
- **Expected Response:** systemd restarts a crashed backend after 1 s. The frontend's heartbeat notices a lost or frozen backend and shows a connection banner; the gRPC clients reconnect by themselves
- **Success Criterion:** A frozen backend is shown after at most about 8 s (5 s interval plus 3 s deadline); a crashed one is back before the power supply's watchdog fires (about 3 s)

### Scenario 2: Startup Order
- **Trigger:** The frontend starts before the backend listens (it does at every start, ADR-026)
- **Expected Response:** The gRPC clients retry on their own; the boot logo stays until the first frame
- **Success Criterion:** No black panel between logo and UI; no error shown for the normal start; start page at about 13 s after the kernel (carnine-pc, 2026-10-25)

### Scenario 3: Driving with Map, Music and Announcements
- **Trigger:** Navigation with the map following the car, music playing, announcements due
- **Expected Response:** The map keeps moving smoothly; announcements play on time; the music does not drop out
- **Success Criterion:** Announcements come 2–51 ms after the map library asks for them ([26](26-turn-announcements.md)); the frontend's `ui` and `raster` threads hardly wait for a core (schedstat), and no page flip is lost (freeze-watch, §8.11). Frames per second are not the measure: ivi-homescreen draws only when something changes

### Scenario 4: Power Loss and Battery
- **Trigger:** Ignition off; or the battery voltage stays below the limit
- **Expected Response:** The supply goes to POWEROFF and the backend shuts the Pi down; on its own power-off the backend announces it with `$`. Below the battery limit for 60 s the supply switches off and locks
- **Success Criterion:** No power cut while the Pi still runs; no battery drained ([23](23-power-supply.md))

### Scenario 5: Reversing Camera
- **Trigger:** Reverse gear in
- **Expected Response:** The camera page shows the picture
- **Success Criterion:** Measured, no target set yet: 57–60 ms from the scene to the display through CarNine with an MJPEG camera; the STK1160 grabber alone 68–71 ms (to the Pi, without CarNine; see below)

### Scenario 6: Unauthorized Access
- **Trigger:** Someone in a car park or on the same hotspot tries to pair a phone or reach the device
- **Expected Response:** Pairing only in a window the driver opens, with code comparison; the gRPC socket is not reachable from the network
- **Success Criterion:** No pairing without the driver; no open port of CarNine itself. Known gaps: SSH with the default password, no firewall (11)

---

## Quality Measures

### Reliability
- **How:** Heartbeat from the frontend (`backend_heartbeat.dart`: every 5 s `GetServiceVersion` with a 3 s deadline; the first failure closes the channel hard and the reconnect loop takes over, #58); systemd restarts a failed backend. The long-lived channels run without HTTP/2 keepalive, which never noticed a frozen backend
- **Tool:** Connection banner in Flutter; no separate timeout handler in the Rust backend. A frozen backend is noticed after at most about 8 s
- **Success Metric:** Nothing measures uptime yet. What is checked: restart after a crash within the watchdog (`RestartSec=1`), the power-cycle test of #36, long runs on the test Pis

### Responsiveness
- **How:** Announcements prepared ahead and played from a cache; speech synthesis on its own core; map style kept light (§8.11)
- **Metric:** Announcement delay (`late_ms` in the backend log); schedstat waits of the frontend's threads and lost page flips (`freeze-watch`)
- **Testing:** The demo drive (`demo.sh`, [25](25-demo-and-touch-tools.md)) on the Pi

#### Rear camera latency (measured 2026-10-21 and 2026-10-23, jeep-pi)

Measured on a Pi 4 (kernel 6.18.50) with CarNine 0.19.1, without a person in the loop: the Pi switches a trigger
itself and measures when the change shows up in the picture. Each run takes 60 s with 75–90 changes; every change
was detected. Where a row has two runs, they are given as "run 1 / run 2". The tools are in
[resources/tools/camera-latency/](../resources/tools/camera-latency/LIESMICH.md) (`latency_panel.py` for the
grabbers, `latency_led.py` for the USB camera).

Analog grabbers. The trigger is the panel turning black or white, the analog camera (NTSC) looks at the panel.
Measured: panel → camera → grabber → Pi, without CarNine.

| Grabber | Median | 10 % | 90 % | Frames/s |
|---|---|---|---|---|
| STK1160 | 68 / 71 ms | 39–40 ms | 98–103 ms | 31.2 |
| Somagic SMI-2021 (EasyCAP002) | 69 / 70 ms | 50–52 ms | 83–84 ms | 31.0 |

USB camera (Jieli 1224:2a25), 640 × 480. The trigger is the green ACT LED of the Pi, the camera looks at it.
On 2026-10-21 in low light, on 2026-10-23 with more light.

| Date | Path | Format | Median | 10 % | 90 % | Frames/s |
|---|---|---|---|---|---|---|
| 10-21 | Camera alone (V4L2, CarNine stopped) | YUYV | 103 / 103 ms | 46–54 ms | 154–164 ms | 12.5 |
| 10-21 | Camera → CarNine → display output | YUYV | 115 / 112 ms | 57–61 ms | 167–173 ms | 12.6 |
| 10-23 | Camera alone (V4L2, CarNine stopped) | YUYV | 148 ms | 126 ms | 174 ms | 24.8 |
| 10-23 | Camera → CarNine → display output | YUYV | 154 ms | 132 ms | 177 ms | 24.1 |
| 10-23 | Camera alone, decoded with ffmpeg | MJPG | 85 ms | 74 ms | 97 ms | 31.2 |
| 10-23 | Camera → CarNine → display output | MJPG | 57 / 60 / 58 ms | 43–45 ms | 73–78 ms | 30.4–30.5 |
| 10-23, less light | Camera → CarNine → display output | MJPG | 93 ms | 60 ms | 121 ms | 16.6 |

- **CarNine itself** (video_grabber up to the hardware plane) adds about **10 ms** (6–12 ms in the three YUYV pairs).
- Both analog grabbers are equally fast on average, about two frames at NTSC. The Somagic varies less.
  Of the two, CarNine supports only the STK1160 so far; the Somagic is #160.
- The frame rate does not explain the USB camera's delay: with more light it ran at 25 instead of 12.5 frames/s
  but was slower in YUYV (148 instead of 103 ms). It seems to buffer frames itself in YUYV; the cause is open.
- Through CarNine, MJPG took 57–60 ms instead of 154 ms in YUYV, decoding included (the first two runs with a
  drop-in before and after 30 min on the camera page, the third with the build that has MJPEG as default). So
  CarNine prefers MJPEG for a USB camera since video_grabber 14e3a66 (carnine2 5ce03e5,
  [docs/07](07-deployment.md#reversing-camera)). The "camera alone" MJPG run used a one-off wrapper around
  ffmpeg, which costs time of its own; the tools in the repo read YUYV only.
- In MJPG less light does cost time: the last row is the build with MJPEG as default, without a drop-in,
  later the same day in a darker scene. The camera exposed longer and delivered fewer frames.
- Not included: the way from the display output to the light of the panel, up to 16 ms at 60 Hz.

### Performance
- **How:** Measure on the Pi: start time with screenshots of the scanout, CPU and memory from the backend's metrics (`SystemService`), temperature with the case fan
- **Metric:** Start page after the kernel (about 13 s); CPU temperature below the warning at 75 °C in normal use; memory stays flat over long runs
- **Tools:** `freeze-watch` (`resources/tools/freeze-watch/`), `touchload` and the demo drive ([25](25-demo-and-touch-tools.md)); the backend's `system health` log line. Temperatures so far are measured indoors, not in a car in summer

### Security
- **How:**
	- Local frontend-backend IPC uses a Unix domain socket (`0600`, directory `0700`)
	- The backend opens no network port of its own (the TCP listener is a development opt-in)
	- The only outgoing requests are NTP and the opt-in traffic feed (ADR-033)
	- Bluetooth pairing only in a window the driver opens, with code comparison (ADR-029)
	- Input validation on all RPC messages
- **Metric:** No Critical finding with an available fix in the dependency scan (CI fails on it); other findings are reviewed from the report
- **Tools:** SBOM with syft and CVE check with grype in CI and in `build_pi.sh` (#41, accepted findings in `.grype.yaml`); Flutter security best practices

### Maintainability
- **How:** Code style enforcement; comprehensive tests
- **Metric:** ≥ 80 % line coverage (target; reported in the summary of every CI run since 2026-11-15, not enforced; then backend 89.8 %, frontend 88.1 %); CI checks `cargo fmt`, clippy and `flutter analyze` on each PR
- **Tools:** `cargo llvm-cov`; `flutter test --coverage`; `cargo fmt`; `dart format` (run locally, not in CI)

### Robustness
- **How:** Error handling with user-friendly messages; fallback UI states
- **Metric:** A missing part is reported as unavailable, never a crash (§8.2); all errors logged
- **Tools:** Structured logging; the frontend's log viewer

### Communication Protocol Strategy (linked to ADR-015)
- **Decision:** Use gRPC/protobuf as unified protocol for local IPC and future remote APIs
- **Reason:** Minimize complexity and maintenance risk while keeping sufficient performance on Raspberry Pi 4
- **Transport guideline:** Prefer Unix domain sockets for local IPC, streaming for high-frequency updates, channel reuse for low overhead

#### Protocol Decision Matrix

| Criterion | Weight | gRPC (single protocol) | Hybrid (gRPC remote + Cap'n Proto local) | Notes |
|---|---:|---:|---:|---|
| Maintainability | 30% | 5/5 | 2/5 | One IDL and one codegen pipeline vs. two protocol stacks |
| Flutter/Dart ecosystem maturity | 25% | 5/5 | 2/5 | gRPC Dart is mature; Cap'n Proto Dart path is limited |
| Raspberry Pi 4 local IPC performance headroom | 20% | 4/5 | 5/5 | Hybrid may win in extreme throughput cases |
| Mobile remote-control readiness | 15% | 5/5 | 3/5 | gRPC contracts are directly reusable for remote app |
| Integration/testing complexity | 10% | 5/5 | 2/5 | Single protocol reduces contract drift and test matrix size |
| **Weighted total** | **100%** | **4.8 / 5** | **2.7 / 5** | Choose gRPC-first unless measurements force re-evaluation |

#### Re-evaluation Triggers (when to consider Cap'n Proto)

Revisit the protocol strategy only if all of the following are true on Raspberry Pi 4:

1. **Measured bottleneck:** IPC path is a top contributor to end-to-end latency or CPU
2. **Threshold breach (sustained):**
	 - Backend CPU attributable to IPC serialization/transport > 20% average during representative load, or
	 - p95 IPC round-trip latency for control commands > 50ms on local link, or
	 - Telemetry path cannot sustain target update rate (>= 10Hz) without visible UI degradation
3. **gRPC tuning exhausted:** UDS transport, channel reuse, streaming strategy, payload sizing, and backpressure handling already optimized
4. **Operational readiness:** A production-viable Dart strategy for Cap'n Proto is available and team accepts long-term dual-protocol ownership

#### Verification Plan for Protocol Fitness

*Not carried out (December 2026):* there is no CAN workload yet, and no gRPC
bottleneck showed up in the measurements of the map, the camera or the
announcements.

- **Test setup:** Run representative navigation/media/CAN workloads on target Raspberry Pi 4
- **Metrics to record:** CPU%, RSS memory, p95/p99 local RPC latency, dropped/late telemetry updates, UI frame pacing
- **Pass criteria (stay on gRPC):**
	- UI remains responsive (target >= 60 FPS where applicable)
	- Command RPC p95 < 50ms locally
	- No sustained IPC-induced CPU pressure violating system targets
- **Cadence:** Re-run profiling after major feature additions affecting telemetry or command throughput

---

## Non-Functional Constraints

- **Deployment Platform:** Raspberry Pi 4 (tested with 4 GB RAM); released and tested only for the Pi 4. A BIGTREETECH Pi2 with 2 GB runs from the packages, not tested regularly ([27](27-bigtreetech-pi2.md))
- **Backend Language:** Rust (must handle async I/O efficiently)
- **Frontend Language:** Flutter (cross-platform; must work on ARM Linux)
- **Network:** Usually none in the car; sometimes a phone hotspot or WLAN. Nothing needed while driving depends on it
- **Remote Access Boundary:** No remote control exists yet; when it comes, only from the local network
- **Battery:** The car's battery. The power supply protects it: 60 s below the limit and it switches everything off and locks ([23](23-power-supply.md))

---

## Trade-offs & Decisions

1. **UI depends 100% on backend** → Prioritize connection reliability over graceful offline mode
2. **Error notification** → A heartbeat every 5 s with a 3 s deadline; fast enough to show a lost backend, cheap enough to run all the time
3. **Resource constraints (RPi4)** → Optimize hot paths; prefer efficient algorithms over feature-richness
