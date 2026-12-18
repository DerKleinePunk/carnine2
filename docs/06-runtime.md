# 06 Runtime View

The Runtime View describes the dynamic behavior of the system at runtime. It illustrates how components interact over time, including sequences of operations, state changes, and data flows. This view complements the static Building Block View by showing "how" and "when" things happen, often using sequence diagrams, activity diagrams, or state machines.

## Key Scenarios

### Scenario 1: System Startup

When the Pi is powered (in the car: the power supply AuPrV1_1 switches it on
with the ignition, docs/23), systemd starts both services:

1. `carnine-backend.service` (`Type=notify`) starts the backend. It opens the
   SQLite database, opens the power supply line if `[power_supply]` is
   configured, starts the system metrics sampler, creates the media player,
   restores the volume and the saved resume state, starts the UDisks2 listener
   and the navigation service, and finally binds the Unix socket
   (`/run/carnine/carnine.sock`, optionally also a TCP address). Right after
   the socket listens, the backend sends `READY=1` to systemd (journal line
   `told systemd the backend is ready`); only then does systemd count the
   backend as started. On shutdown it sends `STOPPING=1`. Without
   `NOTIFY_SOCKET` (WSL, started by hand) it sends nothing
   (`src/backend/src/systemd_notify.rs`).
2. `carnine-frontend.service` (`Type=notify`, after `seatd` and
   `plymouth-start.service`, **not** after the backend) starts beside the
   backend; `Wants=` still pulls the backend in. Before it takes the display
   it calls `plymouth deactivate`: Plymouth lets go of the display but leaves
   the boot logo on the panel. Then it launches ivi-homescreen with the
   Flutter bundle and connects to the socket. The socket usually listens
   0.5–2.5 s after the frontend's first attempt; until then the gRPC clients
   retry on their own (#52, #54), so the frontend log shows "UNAVAILABLE …
   retrying" lines once at every start. That is normal, not an error. Not
   waiting for the backend brings the first picture about 3 s sooner
   (carnine-pc, 2026-10-25, after the kernel: start page at about 13 s
   instead of 15.5 s – 12.9 s with the probe files, 13.2 s with the built
   package –, the map of the trade fair mode at 17.5 s instead of about
   20.9 s).
3. The UI reports `ReportUiReady` through `SystemService` as soon as its
   first frame is rasterized (`UiReadyDetector`, since
   0.23.0, #37), or after 5 s at the latest if no frame timing comes. Up to
   0.22.0 it forced a frame every 100 ms and waited for five (ADR-019); that
   took 1.1–1.5 s from the embedder's first page flip to READY, now
   91–114 ms (carnine-pc, Pi 4, 2026-11-23). If the backend answers `UNAVAILABLE` (for example while
   it restarts on its own), `UiReadinessReporter` retries (250 ms, 500 ms,
   1 s, then every 2 s) for up to 20 s. In a normal start the socket listens
   by then (measured 0.1–0.6 s before the first frame); if not, the retries
   cover it. `ReportUiReady` also releases the amplifier: with a power supply
   in RUN, the backend closes the amplifier relay Rel3 2 s later (`3`), so the
   speakers come on only when the car PC is ready (Scenario 5, docs/23).
4. The frontend sends `READY=1` to systemd, which completes its start.

The boot logo stays up until the frontend's first frame (ADR-026): the
frontend package brings a drop-in for `plymouth-quit.service`
(`/lib/systemd/system/plymouth-quit.service.d/carnine-frontend.conf`) that
orders it after the frontend and runs `plymouth quit --retain-splash`, so the
logo stays on the panel until the frontend draws over it. Before, Plymouth
quit as soon as systemd was done (about 6.8 s after the kernel) and the panel
stayed black for some 8.7 s.

The login console stays hidden because the frontend unit conflicts with
`getty@tty1`. If the frontend does not report readiness within 30 seconds
(`TimeoutStartSec`), systemd marks its start as failed; when the frontend
stops, a 5-second fallback timer starts `getty@tty1`, so the virtual console
becomes usable. The frontend service may be restarted by systemd according to
its restart policy (`RestartSec=3`).

### Scenario 2: Navigation Request

User selects destination in Flutter UI:

1. UI Widget sends request via gRPC Client to Backend.
2. gRPC Server receives request, forwards to Navigation Service.
3. Navigation Service asks the local Valhalla (`[navigation] valhalla_url`, default `http://127.0.0.1:8002`) for the route. No online service is involved.
4. Calculated route is sent back via gRPC to Frontend.
5. UI updates map display with route.

### Scenario 2a: Spoken Turn Announcement

While a route is being followed (details in
[26 – Spoken Turn Announcements](26-turn-announcements.md)):

1. When a maneuver becomes the next one, after a new route and when the speed
   class changes, the map library sends the sentences that may come next.
   The frontend passes them on with `NavigationService.PrepareAnnouncements`.
2. The backend's voice thread (pinned to core 3) synthesizes them one by one
   into WAV files in `/run/carnine/voice`.
3. At a warning stage or at the turn the library sends the sentence; the
   frontend calls `Announce(text, priority)`.
4. A prepared sentence plays at once; any other is synthesized first. The
   player lowers the music to `music_under_percent` while it plays and raises
   it afterwards. A turn instruction cuts an information short.

### Scenario 3: Media Playback

User starts playing audio:

1. UI Widget sends `MediaService.Play` or `PlayPlaylist` via gRPC.
2. The media player takes the file from the library and starts an FFmpeg
   decoder process that fills a ring buffer.
3. The cpal output stream plays the buffer through ALSA (card 0, or the card `[audio] output_card` names). A track
   counts as finished only when the buffer has played out; then the next one
   starts.
4. `StreamPlayerEvents` updates the UI's controls and progress.

The phone is a second source next to the own music: when it starts sending
sound, the own music pauses and the phone plays through the same mixer, so
announcements lower it too. The last source started wins
([28 – Music from the Phone](28-music-from-phone.md)).

### Scenario 3a: Media Library Rescan

The frontend explicitly starts a complete rescan after a confirmed USB import:

1. The frontend requests a rescan for the internal media source.
2. The rescan also runs while music is playing.
3. The Media Library scans supported local audio files. Files whose size and
   modification time are unchanged are skipped; the others are read with
   `ffprobe`.
4. Files are inserted or updated in SQLite. A file whose metadata cannot be
   read is still added, with its file name as title; an earlier title and cover
   are kept.
5. Files missing from an available source become `MISSING`.
6. `OFFLINE` for a detached source exists in the schema but is not used; USB
   music is copied into the internal folder instead (Scenario 3b).
7. The library stream reports the start, `LIBRARY_METADATA_TOOL_MISSING` if
   `ffprobe`/`ffmpeg` cannot be started, one progress event per folder and
   the completion. Errors are reported per folder, not per file.

### Scenario 3b: USB Music Import

The backend detects a removable volume with the label `MUSIK`:

1. UDisks2 reports the volume or the backend requests its mount.
2. The backend verifies the mount and counts recursive `.mp3` files.
3. The backend reports the source path and file count to the frontend.
4. The frontend asks the user whether the files should be taken over.
5. Only after confirmation does the backend copy the files into the internal
    media directory and report the import result.
6. The frontend starts Scenario 3a by requesting `RescanMedia`.

The detection step never writes the media database. The database changes only
through the explicit frontend-triggered rescan after import.

### Scenario 3c: Playlist Restore

The backend restores the persistent playback context during startup:

1. The backend loads the saved resume state from SQLite: what played last,
   a playlist or a loose track (a single file started as a queue of one, #68).
2. The playlist is restored even when its source is currently offline. A loose
   track whose file is gone is left out, and the start goes on.
3. The saved queue context selects the stored playlist entry and position, or
   the loose track's position.
4. The configured resume mode decides whether playback remains paused, starts,
   or starts at the beginning of the stored track.
5. The player stream sends an initial complete state to the frontend.

The resume state is saved when a track starts or changes, when the queue
runs out, on stop, on a seek (`MediaService.Seek`, relative to the current
position), on a change of playlist, repeat or shuffle, and on shutdown
(SIGTERM). There is no periodic save. A stop resets the current position to
the beginning but does not modify the queue.

Every playlist also keeps its own place (`playlist_resume`, schema 7, #68).
`PlayPlaylist` starts from there, whatever played in between, so a loose track
from the search no longer wipes the place of the audiobook that played before.

### Scenario 3d: Dashboard Page and Language Restore

The frontend starts on the page that was open before the restart, in the
language chosen last (#30):

1. After the dashboard is built, the frontend asks `SystemService.GetUiState`
   for the page saved last. The first page shows until the answer arrives.
2. A known page name opens that page, unless the user already switched to
   another one. An empty or unknown name, and the settings page, keep the
   first page.
3. Two seconds after a switch the frontend saves the page with
   `SystemService.SaveUiState`, so tapping through the menu writes only the
   page the user settles on. Settings are never saved; after a restart from
   there the previous page comes back.
4. The backend stores the name in the `ui_state` table of the media database,
   next to the playback resume state.
5. The language works the same way: at startup `LanguagePersistence` asks
   `GetUiState` for it (retrying while the backend is not up yet) and saves
   every language the user picks. A language picked while the saved one still
   loads wins. `SaveUiState` writes only the fields a request sets, so saving
   the page keeps the language and the other way round (`ui_state.language`,
   schema 8).
6. The map's zoom while it follows the car is kept the same way
   (`map_follow_zoom`, schema 14) for the settings page (#131, Settings →
   Map settings → Map). While it is unset the frontend uses its default 16
   (local_map's `MapConfig.followZoom`, since 0.8.8); saving 0 clears it
   again, above 22 is refused. `media_grpc_client <endpoint> ui-state` shows
   it, `save-follow-zoom <0-22>` sets it.
7. Traffic from the internet on the map (`traffic_enabled`, schema 15) is
   **off until the user turns it on**: it is the only part of CarNine that
   sends requests out of the car. `GetUiState` always answers it, `false`
   while it was never saved; a database from before schema 15 stays off.
   `ui-state` shows it, `save-traffic <on|off>` sets it. The switch is on
   the same settings tab (#179). The backend only keeps it: with it on and a
   route set, the frontend fetches the messages itself, through local_map's
   `AutobahnTrafficService` from the Autobahn GmbH every 5 minutes, colours
   the route by severity and adds the delay to arrival and duration.
8. How the lanes before a maneuver are shown (#159, #304, schema 17):
   `lane_guidance_style` (`LANE_GUIDANCE_STYLE_BANNER`, small at the bottom
   of the turn card, or `LANE_GUIDANCE_STYLE_LARGE`, large over the map) and
   `lane_guidance_meters`, from how far before the maneuver. Both stay unset
   while never saved, and the frontend uses its defaults: banner, 2000 m.
   Each clears only itself: saving `UNSPECIFIED` resets the style, 0 the
   distance. An unknown style and a distance outside 200 to 5000 m are
   refused (`INVALID_ARGUMENT`). Saving the page or the language leaves both
   as they are. `ui-state` shows them
   (`lane_guidance=… lane_guidance_meters=…`, `-` while unset),
   `save-lane-guidance <banner|large|default> [meters]` sets them; without
   meters the distance stays. The driver sets both in Settings →
   Map settings → Map, block "Lane guidance" (#305, since 393caff,
   2026-12-07): small or large, from 500 m,
   1 km or 2 km. Each choice applies to the map at once, also during a route;
   a failed save goes back.

### Scenario 4: Vehicle Data Display (planned)

Not implemented; `CarnineService.GetCanData` returns a placeholder. Intended
flow once CAN data exists:

1. CAN-Bus Handler continuously reads vehicle telemetry (speed, RPM).
2. Data is processed and sent via gRPC to Frontend.
3. UI Widgets update displays in real-time.

### Scenario 5: Switching a Relay or a Slider (page "Controls")

The driver operates the relays and outputs of the IO board on the page
"Controls" (in the German UI "Technik"); the backend switches them
(`ControlService`, `src/backend/src/controls.rs`). What an id means in
hardware comes from `[[controls]]` in the configuration; the UI only knows
id, name, type and state.

1. At start the backend builds the `ControlHub` from `[[controls]]` (and the
   hidden backlight from `[display.backlight]`), takes each MCP23017 out of
   reset where a GPIO holds it, sets up its pins as outputs and puts the
   start values on them: the saved state from the table `control_state` for
   controls with `restore` (sliders by default), off otherwise.
2. The page "Controls" calls `GetControls` and follows `StreamControlStates`,
   which starts with every state and then pushes each change, also those
   made by another client or by the backend itself.
3. The driver taps a switch or moves a slider; the frontend calls
   `SetControlState`.
4. The backend writes the pin of the MCP23017 over I²C (`/dev/i2c-1`) or the
   duty cycle of the sysfs PWM channel, stores the new state in
   `control_state` and pushes it to every stream. An unknown id answers
   `NOT_FOUND`, a value that does not fit `INVALID_ARGUMENT`, a chip that does
   not answer `UNAVAILABLE`.
5. Every 5 s the backend checks that the chips still hold their setup, sets
   up again those that lost it and tries the ones that did not answer; a chip
   that comes back gets the current values.
6. When the backend stops it puts every MCP23017 with a reset GPIO back into
   reset, which turns all its outputs off, and stops the PWM outputs marked
   to go off on exit (not the backlight).

Controls with `chip = "mqtt"` (#134, ADR-040) take the same steps with
these differences:

- At start the backend connects to the broker of `[mqtt]` and subscribes
  to their state topics, again after every reconnect. It sends nothing
  then, except the last value of controls with `restore = true` on the
  first connect.
- In step 4 the backend publishes the payload or the level to the
  control's topic. With a state topic, what the device reports there
  becomes the state on the page, also when the device was switched
  somewhere else.
- A control with `discovery_id` takes its topics from the device's Home
  Assistant discovery config and follows the device's report.
- While the broker is gone, or a discovered device reports itself
  offline, the controls are unavailable. The connection tries again by
  itself, after 1 s at first and up to every 30 s.
- With `publish_controls = true` the backend also announces its own
  controls at the broker. A command on `<base>/<id>/set` goes through step
  4 like a touch on the page, and every change goes out on
  `<base>/<id>/state`.

The amplifier relay Rel3 is not one of these controls: it sits on the power
supply and the backend switches it with the commands `3` (on) and `6` (off).
It goes on 2 s after the supply is in RUN and the UI has reported ready
(Scenario 1, step 3), and off when RUN ends or the backend stops, before the
audio output closes (docs/23). The other relays of the power supply are
switched by its firmware alone.

### Scenario 6: System Health Sampling

Runs for the whole lifetime of the backend, independent of any client:

1. At startup the backend spawns the metrics sampler with the cadences from
   the `[system]` configuration section.
2. Every `metrics_interval_seconds` (default 30) it reads CPU temperature from
   the thermal zone, the `/proc/stat` counters and `/proc/loadavg`. CPU
   utilisation is the difference between the last two `/proc/stat` readings, so
   the first sample after startup reports no utilisation.
3. Every `disk_metrics_interval_seconds` (default 300) it additionally runs one
   `statvfs` per monitored filesystem — by default the root filesystem plus the
   media folders, deduplicated per filesystem, skipping paths that are not
   mounted. This slower tick also writes the `system health` line to the log.
4. Each sample replaces the cached snapshot and is pushed to every
   `StreamSystemMetrics` subscriber. `GetSystemMetrics` answers from that cache
   and never touches `/proc` or `/sys` itself.
5. A filesystem above 90 % is logged as a warning.
6. The backend decides whether the CPU is overheated, with hysteresis: on at
   `cpu_temperature_warn_celsius` (default 75 °C), off only below
   `cpu_temperature_clear_celsius` (default 70 °C). At or above the clear
   threshold it samples every `warm_metrics_interval_seconds` (default 5)
   instead of every 30 s. A missing reading changes nothing. It serves the
   status as `SystemService.GetThermalStatus`/`StreamThermalStatus`; the stream
   starts with the current status and logs only changes (#70).
7. The frontend follows that stream and lays the warning "Device overheating"
   over whatever page is open until the user confirms it; it stays away while
   the CPU is still hot and comes back only after a cool-down and a new
   overheating.
8. Controls with `boost_on_overheat = true` in `[[controls]]` (meant for the
   case fan) follow the same status: while the CPU is overheated they run at
   full (on, 100 %), and the Controls page shows that. When the warning clears,
   each gets its own value back. A value set during the warning is kept for
   afterwards; the boost itself is never stored, so after a restart during
   the warning the control starts with its own value and the next status
   boosts it again.

### Scenario 7: Shutdown

When systemd stops the backend (the Pi powers off or reboots, or only the
service is restarted), the backend ends in this order
(`src/backend/src/main.rs`, end of `main`):

1. It tells systemd `STOPPING=1`.
2. It switches the amplifier relay Rel3 off (`6`) and waits for it to drop,
   so closing the audio output does not click in the speakers.
3. It cancels running library scans, saves the resume state, stops playback
   and closes the audio output; the volume is kept.
4. It puts the MCP23017 chips into reset (all controls off) and stops the
   PWM outputs marked to go off on exit (Scenario 5). Devices at an MQTT
   broker get no command; with `publish_controls` the backend reports
   itself `offline` there.
5. Open gRPC streams end with `UNAVAILABLE`, so the server need not wait for
   the frontend to hang up; the server gets 5 s to finish.
6. As its last act, if a power supply is configured, it asks systemd whether
   the Pi powers off. Only then does it send `$`: the supply keeps the power
   for 15 s instead of cutting it about 8 s after the last sign of life. On a
   reboot, or when it cannot tell, it sends nothing, because `$` on a restart
   would cut the power (#36, docs/23).

When the ignition goes off, the power supply goes to POWEROFF and the backend
starts this itself by shutting the Pi down through logind. The frontend's
stop starts the 5-second fallback timer for `getty@tty1` (Scenario 1).

### Scenario 8: Reverse Gear Shows the Camera

1. At start the backend opens the reverse gear source from `[reverse_gear]`:
   a GPIO input (e.g. an optocoupler on the reversing light), one CAN
   message (`reverse_gear_can.rs`, #137), the demo source, or none
   (`src/backend/src/reverse_gear.rs`).
2. The frontend follows `SystemService.StreamReverseGear`, which starts with
   the status and then sends every change: `IN`, `OUT` or `UNKNOWN`.
3. `IN`: the frontend remembers the open page and shows the camera page
   (`ReverseGearController`, #191). The `video_grabber` platform view opens
   the V4L2 device from the camera settings (`CameraService`) and draws the
   picture itself; no video passes through gRPC.
4. `OUT`: the frontend goes back to the remembered page, unless the driver
   chose another page meanwhile.
5. `UNKNOWN` (a source is set up but the line or CAN interface cannot be
   read, or the CAN message has not come for `timeout_ms`): the frontend
   switches nothing, and the camera page says that the signal is missing.
   The backend tries the line or interface again every 5 s.

With the demo source, `SetReverseGear` sets the gear (for WSL and the trade
fair); with any other source it answers `FAILED_PRECONDITION`, so no client
can overrule the car.

## Diagrams

### Sequence Diagram: System Startup

```mermaid
sequenceDiagram
    participant SD as systemd
    participant PL as Plymouth
    participant RB as Rust Backend
    participant FF as Flutter Frontend

    par backend and frontend start side by side
        SD->>RB: start carnine-backend.service (Type=notify)
        RB->>RB: open database, power supply, metrics, media, navigation
        RB->>RB: bind /run/carnine/carnine.sock
        RB->>SD: sd_notify READY=1 (socket listens)
    and
        SD->>FF: start carnine-frontend.service (Type=notify)
        FF->>PL: plymouth deactivate (display free, logo stays)
        FF->>RB: connect via gRPC (retries until the socket listens)
    end
    FF->>FF: wait for the first rasterized frame (5 s at the latest)
    FF->>RB: SystemService.ReportUiReady()
    RB-->>FF: ok (retried only while the backend restarts)
    RB->>RB: power supply in RUN: amplifier relay on after 2 s (command 3)
    FF->>SD: sd_notify READY=1
    SD->>PL: plymouth-quit.service: quit --retain-splash
```

### Sequence Diagram: Switching a Relay (page "Controls")

```mermaid
sequenceDiagram
    participant UI as Page "Controls"
    participant GS as gRPC Server (ControlService)
    participant CH as ControlHub
    participant DB as SQLite (control_state)
    participant IO as MCP23017 (I²C) / PWM

    UI->>GS: SetControlState(id, on/off or level)
    GS->>CH: set(id, value)
    CH->>IO: write pin over /dev/i2c-1 or PWM duty cycle
    CH->>DB: save state
    CH-->>GS: ControlState now in effect
    GS-->>UI: ControlState
    CH-->>UI: StreamControlStates pushes the change to every client
```

(Additional diagrams for other scenarios can be added here.)

This view can be expanded with detailed UML diagrams as the system evolves.
