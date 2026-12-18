# 19 – ivi-homescreen Evaluation: Spike Decision Framework

**Date:** 2026-05-24  
**Decision:** Go/No-Go for the ivi-homescreen runtime as a replacement for the Flutter Linux runner  
**Owner:** Architecture / Spike Team  
**Status:** NOT CARRIED OUT – superseded by ADR-020 (September 2026): carnine2 switched to ivi-homescreen via emb_cli without this protocol, and flutter-pi is no longer used. Kept as background only.

**Read with that in mind (December 2026):** "current stack" and "status quo"
below mean the stack of May 2026. On the Pi that was flutter-pi, as section 0
says; the Flutter Linux runner was only used on a PC (today `run_linux.sh`).
The Dart workaround named in section 0 (`_scheduleUiReadyDetection`) is gone
since 0.23.0, replaced by `UiReadyDetector` (ADR-019).

---

## Executive Summary

This guide defines a measurable spike protocol to judge whether the ivi-homescreen runtime + plugins give Carnine2 a better UX on the Raspberry Pi 4 than the current stack (Flutter Linux runner + Rust gRPC).

**Decision rule:**
- **Go:** Weighted score ≥ 4.0 AND no stop criterion violated.
- **Conditional Go:** Score 3.4–3.99 with a list of mitigations.
- **No-Go:** Score < 3.4 OR a stop criterion violated.

---

## 0. Known risk in the current stack: a question for the spike to check

In the current stack (flutter-pi) a structural bug in the presentation path
was found (September 2026): a failed DRM/KMS commit (e.g. because
Plymouth still holds the display during boot) is only logged by flutter-pi
("Commit requested, but drmdev is paused right now."), but **not reported back
to the Flutter engine** — neither `addPostFrameCallback` nor
`SchedulerBinding.addTimingsCallback`/`onReportTimings` can tell this apart from
Dart. In addition, **flutter-pi does not retry a failed commit
by itself** (`frame_scheduler_present_frame` in `src/frame_scheduler.c` is
an unimplemented stub) — if the UI then stays idle (no new
animation/no new input), the screen stays black for good, although
the process/service counts as "active".

For now this was only mitigated on the Dart side in `src/frontend/lib/main.dart`
(`_scheduleUiReadyDetection`): several frames are forced actively, and UI-ready
is only reported after several timing reports (or a timeout) — this
narrows the time window, but does not fix the cause, because flutter-pi
itself does not retry and does not pass commit errors up.
*Addendum (#37):* Under ivi-homescreen the forcing is gone from
0.23.0 on. "UI ready" comes with the first frame (`UiReadyDetector`,
ADR-019).

**Check explicitly in the ivi-homescreen spike as well:**
- Does ivi-homescreen report a failed DRM/KMS commit presentation error
  upward at all (to the engine or to an app-side callback/plugin API)?
- Does ivi-homescreen retry a failed commit automatically at the
  next vsync, or does it have the same "silent stillness" as flutter-pi?
- If so: same category of risk; it should count in criterion 8 (maintainability) or
  as a stop criterion of its own, not only in criterion 3 (startup time).

---

## 1. Baseline: Current Stack (Flutter Linux Runner)

### 1.1 Estimated Baseline Values

Based on the standard Flutter Linux runner + Rust gRPC over a Unix socket. *(Enter measured values during spike setup)*

| Metric | Unit | Expected value | Measured* |
|--------|---------|---|---|
| p95 touch-to-action latency | ms | ~65–75 | `___ ms` |
| p99 touch-to-action latency | ms | ~90–110 | `___ ms` |
| Frame rate (navigation + 10Hz telemetry) | FPS | 58–60 | `___ FPS` |
| FPS 1% low (worst case) | FPS | 50–55 | `___ FPS` |
| Cold start (until interactive) | s | 2.5–3.2 | `___ s` |
| Backend disconnect detection | ms | 600–800 | `___ ms` |
| Total CPU under load | % | 65–75 | `___ %` |
| RSS memory (frontend + backend) | GB | 2.0–2.3 | `___ GB` |
| Uptime & crashes (per 24h) | h | > 20 | `___ h` |

**\* Baseline column:** Measure on the current stack during spike setup.

---

## 2. Measurement Protocol: Workload Scenes

### 2.1 Scene A: Navigation + Telemetry (Standard Load)

**Setup:**
- Navigation UI active (map visible, no zoom/pan gestures)
- Backend sends telemetry @ 10 Hz (speed, RPM, temps)
- Duration: 3 min stable, then measurements

**Activities during the test:**
1. One touch input every 10 s (e.g. settings button)
2. 2x zoom/pan gesture
3. Ongoing telemetry updates

**To measure:**
- p95/p99 input latency (touch to response)
- Frame rate median + 1% low
- CPU load per process
- RAM RSS frontend/backend

**Tools:**
- `perf record` / `perf stat` for CPU
- `pidstat` for per-process metrics
- `ps` / `top` for RAM
- Flutter DevTools for frame timing

---

### 2.2 Scene B: Navigation + Media Playback

**Setup:**
- Navigation UI active
- Audio/video plays in parallel (local or dummy stream)
- Same telemetry as scene A

**To measure:**
- Same as scene A
- In addition: audio dropout rate, video jitter

---

### 2.3 Scene C: Backend Restart While the UI Runs

**Setup:**
- Navigation UI runs stable
- Backend `pkill carnine-backend` → restart at once
- UI keeps running meanwhile

**To measure:**
- Time until the UI visibly shows the error banner (500 ms target)
- CPU/RAM during reconnect
- Whether the UI stays responsive or hangs

---

### 2.4 Scene D: Cold Start After Boot

**Setup:**
- Pi rebooted
- Stopwatch: SSH login until backend ready and UI interactive

**To measure:**
- Time-to-interactive (< 3 s target)
- Backend boot time
- UI render time

---

## 3. Scoring Table: Baseline + ivi-homescreen

### 3.1 Criterion Scoring

Scale: 5 = Excellent, 3 = Ok/Target, 1 = Critical Miss.

#### Criterion 1: Input Latency (15% weight)

| Score | p95 latency | Description |
|:---:|---|---|
| **5** | ≤ 50 ms | Excellent, hardly noticeable |
| **4** | 51–65 ms | Good, barely noticeable |
| **3** | 66–80 ms | Acceptable, sometimes noticeable |
| **2** | 81–100 ms | Weak, clearly noticeable |
| **1** | > 100 ms | ❌ **STOP** – unusable |

**Baseline (status quo):** `___ points` | **ivi-homescreen:** `___ points`

---

#### Criterion 2: Frame Stability (15% weight)

Measured value: FPS 1% low under representative load (scene A).

| Score | FPS 1% low | Description |
|:---:|---|---|
| **5** | ≥ 60 FPS | Smooth, no stutter |
| **4** | 55–59 FPS | Mostly smooth |
| **3** | 50–54 FPS | Acceptable, rarely noticeable |
| **2** | 45–49 FPS | Weak, stutter possible |
| **1** | < 45 FPS | ❌ **STOP** – too stuttery |

**Baseline:** `___ points` | **ivi-homescreen:** `___ points`

---

#### Criterion 3: Startup Time (10% weight)

Measured value: cold start (scene D), boot until interactive.

| Score | Cold start | Description |
|:---:|---|---|
| **5** | < 2.0 s | Very fast |
| **4** | 2.0–3.0 s | Good |
| **3** | 3.0–4.0 s | Acceptable |
| **2** | 4.0–5.0 s | Slow |
| **1** | ≥ 5.0 s | Too slow |

**Baseline:** `___ points` | **ivi-homescreen:** `___ points`

---

#### Criterion 4: Backend Resilience (10% weight)

Measured value: disconnect detection (scene C), from the failure to the UI error banner.

| Score | Detection | Description |
|:---:|---|---|
| **5** | ≤ 300 ms | Instant |
| **4** | 301–500 ms | Good (target) |
| **3** | 501–900 ms | Acceptable |
| **2** | 901–1200 ms | Weak |
| **1** | > 1200 ms | ❌ **STOP** – too slow |

**Baseline:** `___ points` | **ivi-homescreen:** `___ points`

---

#### Criterion 5: CPU Headroom (10% weight)

Measured value: total CPU % under load (scene A), avg over 3 min.

| Score | CPU avg | Description |
|:---:|---|---|
| **5** | ≤ 60 % | Very comfortable |
| **4** | 61–70 % | Good |
| **3** | 71–75 % | Acceptable |
| **2** | 76–85 % | Tight |
| **1** | > 85 % | ❌ **STOP** – thermal/throttling risk |

**Baseline:** `___ points` | **ivi-homescreen:** `___ points`

---

#### Criterion 6: RAM Headroom (10% weight)

Measured value: RSS memory frontend + backend, under load.

| Score | RSS | Description |
|:---:|---|---|
| **5** | ≤ 1.8 GB | Very comfortable (4GB Pi) |
| **4** | 1.9–2.2 GB | Good |
| **3** | 2.3–2.5 GB | Acceptable (tight) |
| **2** | 2.6–3.0 GB | Scarce |
| **1** | > 3.0 GB | ❌ **STOP** – swap thrashing |

**Baseline:** `___ points` | **ivi-homescreen:** `___ points`

---

#### Criterion 7: Integration Effort (15% weight)

Measured value: estimated person-days (PT, from German "Personentage") for the MVP integration.

| Score | PT estimate | Description |
|:---:|---|---|
| **5** | ≤ 5 PT | Plug & play |
| **4** | 6–12 PT | Manageable |
| **3** | 13–15 PT | Justifiable |
| **2** | 16–25 PT | Costly |
| **1** | > 25 PT | ❌ **STOP** – too expensive |

**Baseline:** `___ PT` (not applicable) | **ivi-homescreen:** `___ PT` estimate

---

#### Criterion 8: Maintainability (10% weight)

Assessment: additional build/runtime complexity from new stacks.

| Score | Complexity | Description |
|:---:|---|---|
| **5** | Minimal | Hardly any new code, existing tools |
| **4** | Low | Small new dependency |
| **3** | Medium | New technologies, but documented |
| **2** | High | 2+ new stacks, significantly more docs |
| **1** | Very high | ❌ **STOP** – team cannot sustain it |

**Baseline:** `___ points` | **ivi-homescreen:** `___ points`

---

#### Criterion 9: Security Fitness (5% weight)

Binary: does it meet LAN-only + TLS/auth for remote control (as per [10-quality-requirements.md](10-quality-requirements.md))?

| Score | Status | Description |
|:---:|---|---|
| **5** | ✅ Fully met | LAN-only, TLS, auth enforced |
| **3** | ⚠️ With gaps | Partly implementable, needs a workaround |
| **1** | ❌ Critical | Cannot be met |

**Baseline:** `___ (score if applicable)` | **ivi-homescreen:** `___ score`

---

### 3.2 Total Score Calculation

**Weighted formula:**

```
Total_Score = 
    (Input_Latenz_Score × 0.15) +
    (Frame_Stabil_Score × 0.15) +
    (Startup_Score × 0.10) +
    (Resilience_Score × 0.10) +
    (CPU_Score × 0.10) +
    (RAM_Score × 0.10) +
    (Integration_Score × 0.15) +
    (Maintainability_Score × 0.10) +
    (Security_Score × 0.05)
```

**Example calculation:**

```
ivi-homescreen_Score = 
    (4 × 0.15) +      // Input latency: 4/5
    (4 × 0.15) +      // Frame stability: 4/5
    (3 × 0.10) +      // Startup: 3/5
    (4 × 0.10) +      // Resilience: 4/5
    (3 × 0.10) +      // CPU: 3/5
    (3 × 0.10) +      // RAM: 3/5
    (2 × 0.15) +      // Integration: 2/5 (costly)
    (2 × 0.10) +      // Maintainability: 2/5 (more complexity)
    (5 × 0.05)        // Security: 5/5
  = 0.60 + 0.60 + 0.30 + 0.40 + 0.30 + 0.30 + 0.30 + 0.20 + 0.25
  = 3.25 → **No-Go** (below 3.4, see 5.1)
```

**Your calculation template:**

```
BASELINE:
Total = (___×0.15) + (___×0.15) + (___×0.10) + (___×0.10) + 
        (___×0.10) + (___×0.10) + (___×0.15) + (___×0.10) + (___×0.05)
      = ___ / 5

IVI-HOMESCREEN:
Total = (___×0.15) + (___×0.15) + (___×0.10) + (___×0.10) + 
        (___×0.10) + (___×0.10) + (___×0.15) + (___×0.10) + (___×0.05)
      = ___ / 5
```

---

## 4. Hard Stop Criteria (VETO)

If **any** of these points is violated → **No-Go** (regardless of the score):

| Stop criterion | Condition | Consequence |
|---|---|---|
| **Input Latency** | p95 > 80 ms | UX unusable for a touch-driven app |
| **Frame Stability** | 1% low < 50 FPS | Stutter visible, UX impaired |
| **Disconnect Detect** | > 900 ms | User sees errors too late, confusing |
| **Security** | LAN-only/TLS cannot be met | Compliance violation (10-quality-requirements) |
| **Integration Effort** | > 25 PT for MVP | Too expensive, team does not have the time |

**Checklist before Go/No-Go:**

- [ ] p95 input latency ≤ 80 ms
- [ ] FPS 1% low ≥ 50 fps
- [ ] Disconnect detection ≤ 900 ms
- [ ] LAN-only + TLS for remote can be met
- [ ] Integration ≤ 25 PT estimate

---

## 5. Decision Logic

### 5.1 Go Thresholds

| Total score | Decision | Next steps |
|---|---|---|
| ≥ 4.0 | ✅ **Go** | Plan the full migration; PoC into production |
| 3.4–3.99 | ⚠️ **Conditional Go** | Work out a list of mitigations; another 1–2 weeks of detailed design |
| < 3.4 | ❌ **No-Go** | Keep the status quo; maybe borrow single ideas |

### 5.2 Veto Logic

```
if ANY(stop_criteria_violated):
    Decision = NO-GO
    Reason = "Critical stop criterion violated"
else if score >= 4.0:
    Decision = GO
else if 3.4 <= score < 4.0:
    Decision = CONDITIONAL_GO
else:
    Decision = NO-GO
```

---

## 6. Measurement Results Form (to Fill In)

### Spike Run

**Start date:** `____`  
**End date:** `____`  
**Carried out by:** `____`  
**Hardware:** Raspberry Pi 4, `___ GB RAM`  
**OS:** Raspberry Pi OS `___ (version)`  

### Baseline Measurements (Status Quo)

```
Scene A – Navigation + telemetry (measure 3×, median):

  Run 1:  p95=___ ms,  FPS 1%-Low=___ FPS,  CPU=___% , RAM=___ GB
  Run 2:  p95=___ ms,  FPS 1%-Low=___ FPS,  CPU=___% , RAM=___ GB
  Run 3:  p95=___ ms,  FPS 1%-Low=___ FPS,  CPU=___% , RAM=___ GB
  ─────────────────────────────────────────────────────
  MEDIAN: p95=___ ms,  FPS 1%-Low=___ FPS,  CPU=___% , RAM=___ GB

Scene D – Cold start:
  Run 1:  ___ s
  Run 2:  ___ s
  Run 3:  ___ s
  MEDIAN: ___ s

Scene C – Disconnect detection:
  Run 1:  ___ ms
  Run 2:  ___ ms
  Run 3:  ___ ms
  MEDIAN: ___ ms

Baseline total score: ___ / 5
```

### ivi-homescreen Measurements (Prototype)

```
Scene A – Navigation + telemetry (measure 3×, median):

  Run 1:  p95=___ ms,  FPS 1%-Low=___ FPS,  CPU=___% , RAM=___ GB
  Run 2:  p95=___ ms,  FPS 1%-Low=___ FPS,  CPU=___% , RAM=___ GB
  Run 3:  p95=___ ms,  FPS 1%-Low=___ FPS,  CPU=___% , RAM=___ GB
  ─────────────────────────────────────────────────────
  MEDIAN: p95=___ ms,  FPS 1%-Low=___ FPS,  CPU=___% , RAM=___ GB

[Repeat scenes B, C, D the same way]

Integration Effort Estimate: ___ PT (gRPC connection, plugin build, testing)
Team Assessment: maintainability new? ___/5

ivi-homescreen total score: ___ / 5
```

### Stop Criteria Check

- [ ] **p95 Input Latency:** ___ ms ≤ 80 ms? ✅ / ❌
- [ ] **FPS 1% Low:** ___ FPS ≥ 50 FPS? ✅ / ❌
- [ ] **Disconnect Detection:** ___ ms ≤ 900 ms? ✅ / ❌
- [ ] **LAN-only + TLS:** Can be met? ✅ / ❌
- [ ] **Integration PT:** ___ PT ≤ 25 PT? ✅ / ❌

### DECISION

```
Baseline Score:          ___ / 5
ivi-homescreen Score:    ___ / 5
Improvement:             ___ points

Stop criteria OK?        ✅ / ❌
─────────────────────────────────────────────────

DECISION: 
  ☐ GO (Score ≥ 4.0 + all stop criteria ok)
  ☐ CONDITIONAL GO (3.4–3.99 + Mitigations)
  ☐ NO-GO (< 3.4 or stop criterion violated)

Reasoning:
_________________________________________________________________________
_________________________________________________________________________
```

---

## 7. Interpretation Guide

### 7.1 "Go" Interpretation

**Score ≥ 4.0 + all stop criteria ok:**
- ivi-homescreen is shown to be better or equal.
- The integration effort is justified by measurable benefits.
- **Action:** Plan the full migration; PoC to production.
- **Risk:** Moderate (validated by measurement).

### 7.2 "Conditional Go" Interpretation

**3.4–3.99 + stop criteria ok:**
- Marginal to moderate improvement.
- The integration effort is justifiable, but significant.
- Could pay off in the medium to long term.
- **Action:** 
  - 1–2 weeks of detailed design (gRPC connection, plugin build, CI/CD)
  - Work out mitigations for the weaker criteria (e.g. startup optimisation)
  - Measure again with the mitigations
- **Risk:** Medium (possible, but with reservations).

### 7.3 "No-Go" Interpretation

**< 3.4 or stop criterion violated:**
- ivi-homescreen does not add enough value for its complexity.
- Or: a critical requirement cannot be met.
- **Action:**
  - Keep the status quo (Flutter Linux runner).
  - Borrow single best practices from ivi-homescreen (logging, packaging, CI/CD patterns).
  - Focus on optimising the current stack (gRPC tuning, Flutter profiling).
- **Risk:** Low (a deliberately proven path).

---

## 8. References & Context

- **Quality Requirements:** [10-quality-requirements.md](10-quality-requirements.md) – full NFR list
- **Deployment View:** [07-deployment.md](07-deployment.md) – Pi4 hardware, network, security
- **Requirements & Constraints:** [01-requirements.md](01-requirements.md), [02-constraints.md](02-constraints.md)
- **ivi-homescreen Docs:** https://github.com/toyota-connected/ivi-homescreen (C++ Embedder)
- **ivi-homescreen-plugins:** https://github.com/toyota-connected/ivi-homescreen-plugins (nav_render_view, etc.)

---

## 9. Result Documentation (After the Spike)

Fill in after the spike is finished:

**Spike Decision Record (this document or a separate ADR):**

```
Decided: [date] → [Go / No-Go / Conditional Go]
Reasoning: [1–2 paragraphs, why this decision]
Measurements: [link to the filled-in measurement results form]
Mitigations (if Conditional Go): [concrete measures]
Risks / Open Items: [what is left to clarify]
Next Reviews: [in 2 weeks, after integration start, ...]
```

---

**End of Evaluation Guide**
