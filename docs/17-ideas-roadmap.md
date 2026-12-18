# Ideas & Roadmap

As of December 2026 (0.24.0). Work that is decided is
an issue on GitHub with a milestone; this page gives the overview and keeps
the ideas that have no issue yet. What is built is described in the ADRs
([09](09-architecture-decisions.md)) and the topic documents, not here.

## Built since September 2026

| Topic | Where it is described |
|---|---|
| Reversing camera, reverse gear from GPIO | ADR-036, [07](07-deployment.md) |
| Reverse gear from CAN (#137; in `feature/backend`, not released yet, no car test yet) | ADR-036, [24](24-can-adapter-mcp2515.md#reverse-gear-from-can) |
| Spoken turn announcements, lane hints | ADR-025, [26](26-turn-announcements.md) |
| Music from the phone (A2DP, AVRCP) | ADR-029, [28](28-music-from-phone.md) |
| Switches and sliders, IO board, case fan, backlight | ADR-030, [06](06-runtime.md) scenario 5 |
| Switches over MQTT, Home Assistant discovery (#134; in `feature/backend`, not released yet) | ADR-040, [07](07-deployment.md#switches-over-mqtt) |
| Power supply: shutdown, service mode, `$` (#36) | ADR-031, [23](23-power-supply.md) |
| Audio output by name, four speakers, AC-3 | ADR-032, [07](07-deployment.md#audio-output) |
| Traffic on German motorways (opt-in) | ADR-033 |
| Routing packages per country | ADR-034 |
| Expert page, exit password | ADR-035 |
| Clock from GPS or a DS3231 | ADR-037 |
| Licence texts in the UI | ADR-038 |
| MapLibre as a second map renderer | ADR-028 |
| Running on a Linux desktop | ADR-039 |
| Overheating warning, fan boost (#70) | [06](06-runtime.md) scenario 6 |
| Boot logo until the first frame | ADR-026 |
| CI with SBOM and CVE check (#41), coverage report | [08](08-crosscutting.md) §8.7 |
| Image builds through an apt cache | `resources/debos/README.md` |

Settled questions from the old list: the audio stack decodes with an FFmpeg
process into the backend's own mixer (ADR-016); the general
`UpdateConfiguration` was removed in favour of the expert page (ADR-035);
the power-cycle test of #36 is done.

## Planned (milestone v0.25.0)

- Updates from GitHub releases on request (#148, #20; on `feature/ota`,
  ADR-027 comes with it)
- Switch for the MapLibre map in the settings (#261)
- Speaker test: every channel on its own from the UI (#335)
- Findings from `run_linux.sh` on a second machine (#339)

## Later (issues without a release)

- **Vehicle:** CAN telemetry once the car's adapter is known
  ([24](24-can-adapter-mcp2515.md)), the start page with vehicle status (#94)
- **Home automation:** the rest of #134: TLS to the broker, the
  `ControlDriver` trait, more kinds of control (push buttons, readings)
- **Phone:** calls over HFP (#226); pairing over BLE with a code (#71)
- **Camera:** the Somagic grabber (#160)
- **Traffic offline:** messages over DAB+ (TPEG) with the RTL-SDR stick,
  on the map first, later in routing (#344)
- **Voice control:** microphone, command parser and UI (#15, #17, #18;
  ADR-024)
- **User interface:** a notification area visible on every page (#24), the
  emergency button and header icons that are still placeholders (#34), the
  media page at 1920×1080 (#139), an input method for Chinese and Japanese
  (#13)

## Ideas without an issue

- **Media:** settings for media folders and resume mode in the UI; queue
  editing; M3U import and export; party mode; gapless playback; equalizer;
  video; separate volume groups; recognising moved files by content.
- **Network hardening** of the image: firewall, no password login over SSH
  ([11](11-risks-debt.md) risk 11).
- **Remote control from the LAN**, only with authentication (ADR-015); a
  companion app inside the local network.
- **Diagnostics:** a health report to export (logs, metrics snapshot) for
  problems in the field.
- **Deployment:** devices are still updated by hand (`deploy_pi.sh`, a new
  image); a checklist for setting up a Pi.

## Notes
Roadmap items must reference one of: quality goals, ADRs, or risk entries.
Any feature that changes protocol boundaries requires ADR update before implementation.
