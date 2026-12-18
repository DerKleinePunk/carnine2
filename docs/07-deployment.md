# 07 Deployment View

## Overview

The CarPC system is deployed on an embedded Linux device (Raspberry Pi 4) with two main service components:
- **Rust backend service** (headless) – handles business logic, media playback, navigation, the power supply link and data operations (CAN is planned)
- **Flutter frontend application** – runs in a windowed GUI environment with touchscreen input

The deployment architecture emphasizes reliability and minimal resource consumption. Updates are Debian packages (`deploy_pi.sh`) or a new SD-card image; from 0.25.0 the device can also install signed GitHub releases on request ("Updates on request from GitHub releases" below, #148).

---

## 7.1 Hardware Environment

### Target Platform
- **Hardware**: Raspberry Pi 4 Model B (4GB or 8GB RAM recommended)
- **Processor**: ARM Cortex-A72 (4x 1.5 GHz cores)
- **Storage**:
  - Root filesystem: microSD card (64 GB minimum; consider industrial‑grade cards for embedded reliability)
  - Optional: SSD via USB 3.0 for extended logging and media cache
- **RAM**: 4GB minimum (8GB recommended to avoid swap pressure)
- **Other boards**: the Raspberry Pi 4 is the only target we release and test.
  CarNine also runs on a BIGTREETECH Pi2 from the arm64 packages on Armbian,
  set up by hand and not tested regularly: see
  [27 – BIGTREETECH Pi2](27-bigtreetech-pi2.md).

### Peripherals and Interfaces
- **Display**: Waveshare 7" HDMI LCD (H) touchscreen ([product page](https://www.waveshare.com/7inch-hdmi-lcd-h.htm))
  - Connection: HDMI video + USB for touch input
  - Resolution: 1024×600 (native)
   - Audio: HDMI audio with separate headphone and speaker outputs; each speaker channel has a 2.6 W PA amplifier
  - The panel ships a cloned EDID whose timings the vc4 driver rejects; an
    EDID override keeps it on full KMS at its native mode, see
    [22 – Waveshare 1024x600 Display under Full KMS](22-waveshare-display-1024x600.md)
- **CAN Interface** (optional; the backend reads only the reverse gear from
  one CAN message so far, #137, see [Reversing camera](#reversing-camera);
  no telemetry yet):
  • Adapter: MCP2515 (SPI) or isolated CAN HAT (e.g. PiCAN 2, Kvaser)
  • Protocol: CAN 2.0B, 500 kbps or 1 Mbps (vehicle‑specific)
  • Connection: SPI bus or USB
  • Prepared, not planned yet: MCP2515 on SPI0 with its interrupt on
    GPIO 25, see [24 – CAN Adapter (MCP2515 on SPI0)](24-can-adapter-mcp2515.md)
- **GPS receiver** (optional, `position_source = "serial"`): any NMEA 0183
  receiver on USB or a UART, see [GPS receiver](#gps-receiver) below
- **Reversing camera** (optional, Kamera page since 0.10.0): an analogue camera
  on a USB grabber with the STK1160 chip, or a USB camera with `uvcvideo`
  (MJPEG or YUYV); not a `gspca` camera, not on a hub that also carries the
  SSD, see
  [Reversing camera](#reversing-camera) below
- **Vehicle power supply** (optional): the AuPrV1_1 board switches the Pi
  with the ignition and gives it time to shut down; serial line on uart5
  (`/dev/powersupply`). Its relay Rel3 turns the amplifier's remote input
  (REM) on once the user interface is ready and off before the audio output
  closes (`[power_supply] amplifier_relay`, default `true`), see
  [23 – Vehicle Power Supply](23-power-supply.md)
- **Case fan and display backlight** (optional): two hardware PWM channels,
  GPIO 18 (pin 12) and GPIO 19 (pin 35). The image always enables both
  (`dtoverlay=pwm-2chan,pin=18,func=2,pin2=19,func2=2`), and the backend
  package's udev rule `61-carnine-pwm.rules` gives the `gpio` group the sysfs
  files. The backend drives them with `chip = "pwm"` in `[[controls]]` and
  with `[display.backlight]`; examples in `resources/config/carnine.toml`.
  - Channel 0 drives the case fans: two 5 V fans with two wires each, in
    parallel on JP10 of Michael's IO board, whose fan stage switches the 5 V
    with the signal "Sig" from GPIO 18. In the enclosure draft (air in at the
    front, out at the back, 2026-10-15) one sits behind the front and blows
    over the Pi, the other sits inside the rear wall and blows out; both run
    at the same speed. Together they draw about 0.36 A (2 × 0.9 W at 5 V
    from the datasheet, not measured). The board's developer says its
    transistor T2 and diode D1 carry that (2026-10-15); the schematic does
    not name their parts. The duty cycle sets the speed (100 Hz by default, because the
    stage switches slowly); `min_level` is where the fan still turns,
    `kick_ms` gives full duty when it starts from off. The channel shows up
    as one slider on the Technik page and stops when the backend exits. With
    `boost_on_overheat = true` they run at 100 % while the CPU overheat
    warning is on and go back to the set value once it clears (see
    [06 – Runtime View](06-runtime.md)). Mind the
    polarity at JP10: pin 1 is +5 V (red wires), pin 2 ground. The 405 FH has
    reverse polarity protection, so plugged in the wrong way round it simply
    does not turn (seen on carnine-pc on 2026-10-06).
    Tried on carnine-pc with the ebm-papst 405 FH at 100 Hz (2026-10-06),
    in duty cycle: below 30 % its noise is not bearable, at 30 % it starts
    from standstill by itself, and 50 % is fine. Hence `min_level = 30`, no
    `kick_ms` needed, and 50 % duty as the everyday value. That was one fan;
    whether both of a pair start at 30 % is not tried yet, otherwise
    `min_level` goes up. The slider's
    levels 1–100 spread over `min_level`..100 % duty (0 is off), so with
    `min_level = 30` the slider shows about 29 for 50 % duty and cannot go
    below the bearable 30 %.
  - Channel 1 is for the backlight of a display modified for it (Waveshare
    7H: a resistor out, its pad to GPIO 19); no test unit has that yet. The
    settings set it (SystemService `GetDisplayBrightness` /
    `SetDisplayBrightness`), it never goes below `min_percent` (10 %), and it
    stays on when the backend exits. Until the backend runs, such a display
    stays dark.
- **Devices at an MQTT broker** (optional, #134): switches and sliders of
  Tasmota, Shelly, ESPHome, Home Assistant and the like, over a broker in
  the car's LAN, see [Switches over MQTT](#switches-over-mqtt) below
- **Clock module** (optional): a DS3231 module (ZS-042) on the I2C bus,
  pins 1 (3.3 V; at 5 V its pull-ups would put 5 V on the Pi's SDA/SCL and
  its charging circuit would charge the CR2032), 3, 5 and 9, at 0x68 (and
  its EEPROM at 0x57), beside the IO board at 0x20; the IO board's I2C can
  loop through the module's second header. It keeps the time without network, see
  [Clock without network](#clock-without-network). Pins 17 and 20 stay
  free for the CAN adapter.
- **Power Supply**:
  • USB‑C: 5 V/3 A minimum (ensure quality supply to avoid voltage sag)
  • Optional: battery backup (UPS HAT) for graceful shutdown on power loss
- **Networking**:
  • Ethernet: recommended for reliable initial deployment and updates
  • Wi‑Fi: built‑in 802.11ac for remote diagnostics/OTA updates

### System Integration
- **Cooling**: Active cooling (fan) required for automotive environment; passive heatsink insufficient for sustained operation in vehicle.
  Both test units, carnine-pc and jeep-pi, have a CPU fan fed from header pins 4 (5 V) and 6 (GND). It runs
  whenever the Pi has power; carnine2 does not switch it. The enclosure adds two case fans
  (ebm-papst 405 FH, air in at the front, out at the back) on the IO board, speed set over PWM (see the hardware list above). Keep those two pins free for other wiring
  (pin list in [24 – CAN Adapter](24-can-adapter-mcp2515.md#pins-on-the-pi-4)).
- **Mounting**: DIN‑rail or vehicle‑specific enclosure with vibration damping
- **Environmental**: automotive temp range (0 °C–50 °C); mitigate electrical noise with shielded CAN harnesses

---

## 7.2 Software Prerequisites

### Raspberry Pi (Runtime Only)

#### Carnine Runtime User

The backend and the frontend run as the dedicated system user `carnine`. The
user has no interactive login. The image adds it to the groups `audio`,
`render`, `video` and `input`; the backend unit adds `dialout` (serial lines
for GPS and power supply) and the capability `CAP_SYS_TIME` (clock from GPS).
Debos creates the following runtime directories:

- `/etc/carnine`: owned by `root:carnine`, mode `0770`
- `/var/lib/carnine`: owned by `carnine:carnine`, mode `0750`
- `/var/log/carnine`: owned by `carnine:carnine`, mode `0750`. The backend
  writes `backend.log` there, capped at 50 MB: past that it moves to
  `backend.log.1`, replacing an older one, so at most about 100 MB lie on the
  card (#59)

The runtime configuration `/etc/carnine/config.toml` is owned by
`root:carnine` with mode `0660`. The directory permission is required because
the backend persists configuration updates atomically by replacing a temporary
file with `rename`.

`deploy_pi.sh` overwrites `/etc/carnine/config.toml` with
`resources/config/carnine.toml` on every deployment. It stops both services,
installs the configuration **before** the packages (installing them already
starts the backend, which would otherwise read the old file until its next
restart), installs the packages with `--force-confnew` and starts the
services again. Settings that belong to
one device therefore go into drop-ins in `/etc/carnine/config.d/*.toml`, which
no package owns and no deployment touches:

- The backend reads `config.toml` first. It then lays every `*.toml` from
  `config.d` over it in name order, so a later file wins.
- Tables merge key by key. A drop-in can set one value, such as
  `[logging] level = "debug"`, or add a whole section.
- Files with any other extension are ignored, for example `*.dpkg-old` or
  editor backups.
- At startup the log lists each applied file as
  `configuration drop-in applied: ...`.
- With `CARNINE_CONFIG`, drop-ins come from the `.d` directory beside that
  file; `run_wsl.sh`, for example, uses `build/wsl-dev/config.d`.

`deploy_pi.sh` leaves `/etc/asound.conf` alone: with the image variant
`hdmi-ac3` that file belongs to the image's AC-3 chain (see
[Audio output](#audio-output)), and removing it took the sound away until the
next image (#336).

**`99-ui.toml`: the values of the expert page (#138, backend since
32fcef5).** One drop-in belongs to the backend itself: `config.d/99-ui.toml`
holds the installation values saved from the expert page. It is always laid
over every other file, last, whatever the others are called; to change one of
its values, use the page or the CLI below, and by hand only delete the file.

- **Which values:** only those of the page's schema, so far `reverse_gear.*`,
  `audio.output_card` (choices from `/proc/asound/cards`),
  `audio.mixer_control`, `audio.channels`, `audio.rear_percent` and
  `power_supply.enabled` / `amplifier_relay` / `shutdown_on_poweroff`. Other
  keys and secrets are refused. With the `hdmi-ac3` image variant leave
  `audio.output_card` empty: since #214 the sound still goes through the
  AC-3 encoder, but the volume would be set on the named card and the slider
  would do nothing (see
  [Choosing the output in the configuration](#choosing-the-output-in-the-configuration)).
- **Saving** (`ConfigService.SaveInstallSettings`) needs the exit password
  (otherwise `PERMISSION_DENIED`). Before writing, the backend checks the whole
  configuration with the change exactly as at start; if it would be invalid,
  nothing is written and the answer (`INVALID_ARGUMENT`) gives the reason.
  The previous file is kept as `99-ui.toml.bak`; a file that is not valid
  TOML is replaced, and kept as `.bak` too. Values take effect at the
  next start of the backend.
- **Never locked out:** if `99-ui.toml` makes the configuration invalid at
  start but it is valid without it, the backend starts without the file, logs
  a warning and reports the reason to the page. If the configuration is
  invalid without it too, the start fails as before.
- **Reading** (`ConfigService.GetInstallSettings`): every value with type,
  heading, label, help and choice labels, default, the value the files give
  (the default when none sets it), the file it comes from (empty for the
  default) and whether it waits for a restart, i.e. differs from what the
  running backend uses. `ui_drop_in_error` says why the file was left out at
  start, if it was.
- **Language** (#217, since 0.23.0): texts come in the
  requested `language`; `SaveInstallSettingsRequest` has `language` too.
  An empty or unknown language and an old client sending `Empty` get German.
  The texts are in `src/backend/src/install_settings_texts.toml`. The
  frontend's expert page asks in the language of the interface (#217
  frontend, 0.24.0) and loads the texts again when the language changes
  while the page is open; unsaved edits stay. Validation messages stay as
  the backend writes them.

```bash
media_grpc_client <endpoint> install-settings [<language>]     # values, origin, restart pending
media_grpc_client <endpoint> save-install-settings <password> [--language=<code>] audio.rear_percent=30 reverse_gear.source
                                                               # key=value sets, a bare key resets
```

Tested in WSL against the real backend, and on carnine-pc (Pi 4) on
2026-11-23 through the CLI: `install-settings` in German, English and
Japanese, and saving `audio.output_card=Headphones`, then resetting it, each
with a backend restart (the jack's card opened, then HDMI again; checked
through the ALSA state, not by ear). The frontend's
expert page is **Settings → System → Experts**, behind the exit password
(#207, user guide [Experten](bedienung/optionen.md#experten)).

The map setup of a device is the typical case. The image installs it from
`resources/config/config.d/10-navigation.toml`; the map data itself comes
separately with `./deploy_maps.sh [user@host]`, see
`resources/debos/README.md`:

```toml
# /etc/carnine/config.d/10-navigation.toml
[navigation]
position_source = "replay"
replay_file = "/var/lib/carnine/maps/GPS-Adnan-Tour.txt"
replay_loop = true
# serial_device = "/dev/gps"
# serial_baud = 4800
set_system_clock = true
track_directory = "/var/lib/carnine/tracks"
valhalla_url = "http://127.0.0.1:8002"
map_region = "Hessen"
names_database = "/var/lib/carnine/maps/germany_names.db"
```

(Shortened; the file in the repository also explains each key.)

#### Exit password ("Exit")

**Settings → System → Exit** closes the frontend for maintenance and asks
for a password first (#51). The backend keeps only an Argon2id hash of it
(`src/backend/src/exit_password.rs`); the frontend stores nothing and has no
copy of its own since Jonas' 530609a:

- The factory default comes with the configuration as
  `[exit_password] hash` in `resources/config/carnine.toml`. Without that
  key, or with a value that is not an Argon2 hash, the backend uses the same
  built-in default and logs a warning, so a broken entry never locks the user
  out.
- `SystemService.VerifyExitPassword` answers `valid = true/false`; a wrong
  password is not an error. Argon2 is slow on purpose, so the check runs off
  the async workers; the dialog shows "Checking …" meanwhile.
- `SystemService.SetExitPassword` needs the current password
  (`PERMISSION_DENIED` when it is wrong) and accepts 4 to 64 characters
  without control characters (`INVALID_ARGUMENT` otherwise). It writes the new
  hash to the drop-in `config.d/30-exit-password.toml` beside the
  configuration, in one step (temporary file, then rename) with mode `0640`,
  and uses it at once. If there is no `config.d` or the file cannot be
  written, it answers `INTERNAL` and the old password stays. The name sorts
  after the image's own drop-ins (`10-…`, `20-…`); no other drop-in sets
  `[exit_password]`, so the order does not matter for it. `deploy_pi.sh`
  leaves the file alone, so the password survives restarts and deployments.
- For that the `carnine` group must be able to write to
  `/etc/carnine/config.d`: the image creates it `0770`, and the backend
  package's `postinst` changes an older `0750` directory on every install.
- Back to the factory default: delete the drop-in and restart the backend,
  `sudo rm /etc/carnine/config.d/30-exit-password.toml && sudo systemctl
  restart carnine-backend`.

From the development machine:

```bash
media_grpc_client <endpoint> verify-exit-password            # prints valid=true/false
media_grpc_client <endpoint> set-exit-password               # current and new, one per line
```

Both read missing passwords from stdin, so they stay out of the shell
history. The user guide deliberately does not name the factory password
(`optionen.md`, `nach-der-installation.md`); whoever sets up a device should
change it.

If the backend cannot be reached, the frontend does **not** close: the dialog
stays open with a hint and a second **Confirm** tries again.

#### Volume state on test setups

The backend keeps the volume across restarts in the file named by
`[audio] volume_state_path`, by default `/var/lib/carnine/audio-volume`
(`resources/config/carnine.toml`). The directory must exist and be writable
by the backend's user; the image (debos) creates `/var/lib/carnine`, the backend package does not. On a test
setup where it is missing, such as jeep-pi, either create that directory or
point the key at a writable one in a drop-in, for example
`config.d/20-audio.toml`.

Without a saved value the volume starts at 50 % and the log notes the
missing file (#47). Up to 0.8.0 the path was fixed in the code, and a missing
directory brought the volume back at 0 % after every restart.

#### Media database schema 6 (0.9.0)

0.9.0 raises the schema of the media database (`[media] database_path`, by
default `/var/lib/carnine/media.sqlite3`) from 5 to 6. The two new columns
hold each file's size and modification time, so that a rescan skips
unchanged files (#43). The backend migrates the file on its first start;
there is nothing to do by hand.

There is no way back with the migrated file: 0.8.0 refuses it with "database
schema version 6 is newer than supported version 5". Before updating a
device whose library, playlists or resume state matter, stop the services
and keep a copy (the database has no WAL files, the one file is enough):

```bash
sudo systemctl stop carnine-frontend carnine-backend
sudo cp -a /var/lib/carnine/media.sqlite3 /var/lib/carnine/media.sqlite3.0.8.0
```

To go back, stop the services, put the copy back and install 0.8.0.

The first rescan after the update reads every file once, since no row has a
size and time yet; with about 3600 tracks that took around an hour on a Pi 4
before #43. Later rescans only read new and changed files.

#### Media database schema 7 and 8 (0.9.4)

0.9.4 raises the schema twice, and the backend migrates on its first start:

- **7** adds the table `playlist_resume`: every playlist keeps its own place,
  so a single track from the search no longer wipes it (#68). The migration
  takes over the place saved so far.
- **8** adds `ui_state.language`, the display language chosen last (#30).

A device on 0.9.0 to 0.9.3 goes from 6 straight to 8. As with schema 6 there
is no way back: 0.9.3 refuses the file with "database schema version 8 is
newer than supported version 6". Keep a copy before the update, as above:

```bash
sudo systemctl stop carnine-frontend carnine-backend
sudo cp -a /var/lib/carnine/media.sqlite3 /var/lib/carnine/media.sqlite3.0.9.3
```

#### Media database schema 9 and 10 (0.10.0)

- **9** adds the table `camera_settings` for the reversing camera.
- **10** adds its column `width`.

Both only add; nothing existing changes. As before, an older backend refuses
the newer file, so keep a copy before the update as shown above.

#### Where the map data comes from

carnine2 does not build any map data. Tiles, names database, routing tiles
and the demo tour are made with the scripts in the map project
[DerKleinePunk/flutter_local_map](https://github.com/DerKleinePunk/flutter_local_map),
directory `scripts/`. Use the tag that `src/frontend/pubspec.yaml` pins for
`local_map` (currently `local_map-v0.12.0`), so the data matches the library
that draws it. The map project's `README.md` and
`docs/valhalla-offline-setup.md` describe the tools and prerequisites
(Docker, Python packages).

**The built files are in no repository.** Neither carnine2 nor the map
project checks them in (only the small demo tour is in the map project), and
at about 7.5 GB they do not belong there. The working copy is
`~/develop/carnine-maps` on the development machine, besides the devices
themselves; keep a backup of that folder elsewhere, since building it again
takes hours.

| File in `~/develop/carnine-maps` | Made by (map project) | Notes |
|---|---|---|
| `hessen.mbtiles` | `scripts/tilemaker.sh hessen` | tilemaker in a container (docker or podman, `CONTAINER_CMD`), OpenMapTiles schema, `scripts/tilemaker/config-openmaptiles-z17.json` together with the map project's own `scripts/tilemaker/process-openmaptiles.lua` (residential areas by size instead of from z8; the original Lua builds something else); source `germany-latest.osm.pbf` from Geofabrik, cut to the Hessen bounding box. Installed as `map.mbtiles`; the file in use is from 2026-09-23. Names only as `name:latin`, see §8.11 in [08 – Cross-cutting Concepts](08-crosscutting.md). |
| `germany/hessen_names.db` | `scripts/extract_names_to_sqlite.py`, run by `tilemaker.sh` as `<region>_names.db` | Installed as `germany_names.db`, built from `hessen.mbtiles`. FTS5 index for `SearchPlaces` and the `reverse_*` tables for `GetLocationName`. **A names database belongs to its tiles**: positions and each name's area come from them, so build it from the very `.mbtiles` that is installed. Since local_map 0.5.0 (September 2026) it carries the area and grid cells; an older one is still searched, but country-wide, without area and without a location name. It no longer uses WAL: before replacing it on a device, stop the services and delete a leftover `-wal`/`-shm`, which `deploy_maps.sh` does. |
| `valhalla_tiles.tar` | `scripts/valhalla/build_valhalla_from_pbf.sh`, called at the end of `tilemaker.sh` | Routing tiles for the local Valhalla. The current file (5 GB) is from a build on 2026-04-11 (container, an older Valhalla), which Valhalla 3.9.0 reads; on 2026-09-24 only the program was rebuilt. It covers all of Germany: read from its level-2 tile names on 2026-09-25, 895 of 1068 tiles lie in the German bounding box, the rest along ferry lines to Scandinavia and the Baltic, as in a Geofabrik Germany extract. So routes work beyond the Hessen tiles, into areas the map does not draw. |
| `contours.mbtiles` (optional) | `scripts/build_contours.sh dach` | Contour lines (#195, #200). Heights from the Terrain Tiles (`elevation-tiles-prod`, GeoTIFF z12, about 40 m), `gdal_contour` and tippecanoe into vector tiles z11–z14: every 50 m from z11, every 10 m from z13. The DACH file of 2026-11-20 has 1.40 GB and took about 2 h 14 min to build on a PC with 12 cores. On the device it lies beside the map as `/var/lib/carnine/maps/contours.mbtiles` (carnine, 0640); `pack_maps.sh` packs it when it lies next to the map tiles (or `CARNINE_CONTOURS` names it) and lists it in `LIESMICH.txt`, `carnine-install-maps` installs it, `deploy_maps.sh` copies it. The frontend's dark style draws it under buildings and roads, with heights from z14; without the file those layers stay empty at no cost. Measured on jeep-pi (Pi 4) with a Vogelsberg test file over the DACH map, driving at z14: no measurable difference in stutter, about 30 MB more memory; the whole DACH file was not measured on a Pi. The corner of the map always names the elevation sources („Höhen: EU-DEM (Copernicus), DGM Österreich, USGS“); the full wording is `MapConfig.elevationAttributionFull` in local_map. |
| `GPS-Adnan-Tour.txt` | `scripts/GpsTest/` | Recorded NMEA tour replayed on the stand. New tours: record a drive, see [Recording drives](#recording-drives). |

**Word index for typos (#172).** The backend builds a second file from the
names database itself, so it is not part of the map package: next to
`germany_names.db` it writes `germany_names.words.fst`, every word of the
names with how often it occurs. When a search finds nothing ("Frankfrut",
"Lauterbch", "Bahnhofstrase"), the close words of this index are searched
instead (edit distance 1 from 4 letters, 2 from 8; two swapped letters count
2). Written-out umlauts ("Muecke", "Giessen", "Strasse") are searched with
their umlauts in any case. A fresh index is loaded at start; a missing one, or
one older than the database by modification or change time (installing a
package counts as a change), is built 60 s after the start on a thread of low
priority and saved in the maps folder, which belongs to `carnine`. Until then
the search works as without it. Measured on the PC on 2026-11-10: Hessen
190 000 words, 1.3 MB, built in 0.3 s; Germany 840 000 words, 5.8 MB, 2.2 s;
a search with typos takes 2-24 ms, one spelled right as long as without the
index. A Pi 4 took about four times as long for the build (probe of
2026-10-25).

The Valhalla program itself is not part of the data: it is built natively on
a Pi with `scripts/valhalla/build_valhalla_on_pi.sh` from the map project
(described in `docs/valhalla-offline-setup.md`, "Stand auf den Test-Pis") and
packaged as `carnine-valhalla.deb` with `resources/valhalla/package-deb.sh`
(Valhalla 3.9.0; the Debian revision counts changes to the package around
them; 3.9.0-5 carries a new build of the program, Valhalla 3.9.0 with a
patch for country packages built on a Pi on 2026-11-20, see
"Routing by country" under
[Where the map data comes from](#where-the-map-data-comes-from)).
The package brings carnine2's own unit and configuration,
`resources/valhalla/debian/valhalla.service` and `resources/valhalla/valhalla.json`
(listening on `127.0.0.1:8002`). The unit stops Valhalla with SIGINT and a
3 s timeout: after SIGTERM `valhalla_service` lingers about 29 s (measured
on the test Pi, 2026-09-25), longer than the 15 s the vehicle power supply
allows for the shutdown; on SIGINT it ends at once. The package 3.9.0 in the
images 0.13.0 to 0.15.0 lacks this; a device with such an image gets it by
installing the current package with `sudo apt install ./carnine-valhalla_<version>.deb`.

After building new data:

1. Copy the files into `~/develop/carnine-maps` under the names above;
   `deploy_maps.sh` expects exactly these (tiles and names can be other
   files with `CARNINE_MAP_TILES` and `CARNINE_NAMES_DATABASE`).
2. Renew the entry of each changed file in the `SHA256SUMS` of its folder
   (`sha256sum <file>`; `germany/` and `dach/` have their own). The script checks every file against
   the `SHA256SUMS` in its own folder, if that lists it, before it copies
   anything; a file without an entry is copied unchecked and named in the
   output.
3. `./deploy_maps.sh [user@host] [--dach] [--no-restart]`. `CARNINE_MAPS_DIR`
   names another source folder. Before stopping any service it checks the
   free space on the device: the new files plus a copy of the largest, since
   rsync writes the new file beside the old one. It sets `map_region` in
   `/etc/carnine/config.d/10-navigation.toml` to the region deployed
   (`Hessen` or `DACH`) and afterwards restarts `valhalla`, the backend and
   the frontend, unless `--no-restart` is given.
4. For another region, check the map style (`src/frontend/assets/maps/`)
   against the new tiles, see §8.11.

Without the development machine, e.g. for testers, the device installs a map
package by itself: `sudo carnine-install-maps` asks for a Nextcloud share
link (not built into the image), `--dir <folder>` takes a package folder on a
USB stick. `./pack_maps.sh` builds such a package from the same sources as
`deploy_maps.sh`; the format is described in `resources/debos/README.md`, the
steps for the tester in `docs/bedienung/nach-der-installation.md`.

**Routing by country** (since 0.22.0, #184, #187). Instead
of one routing extract for the whole area, the routing tiles can be loaded one
country at a time. Map tiles and the names database stay one package per
area; only Valhalla's tiles are split.

- **Making a package:** `resources/tools/valhalla-pakete/routing_paket.py`
  cuts one country out of a whole Valhalla graph along the Geofabrik border
  (`<country>.poly`). The result `routing-<land>/` has the format of the map
  packages (`.info.zst`, `.tar.zst`, `INHALT`, `SHA256SUMS`); the info names
  the country, the build of the graph (`--bau`) and the Valhalla version.
  Tiles at a border go into both neighbouring packages. Usage and the rule
  for which tiles a country gets: the README in that folder.
- **On the device:**

  ```sh
  sudo carnine-install-maps --dir /media/stick/routing-de --package routing-de
  sudo carnine-install-maps --link <share-link> --package routing-ch
  carnine-install-maps --list-routing      # country, build, Valhalla, tiles
  sudo carnine-install-maps --remove-routing de
  ```

- **Same build only.** All installed countries must be cut from the same
  build; a package from another build is refused with exit code 4, because
  the border tiles of two builds do not fit together.
- **What the installer does:** all installed countries together make up one
  `valhalla_tiles.tar` with `index.bin` in front, written the way
  `valhalla_build_extract` writes it, so Valhalla reads it like a whole-area
  extract (memory-mapped, kept in the page cache). The first country moves a
  whole-area tar aside as `valhalla_tiles.tar.vor-laenderpaketen`. Every
  country added or removed **rewrites the tar**, copying the tiles straight
  from the old tar and the package, each tile once; while it writes, the new
  tar needs room next to the old one. Each
  country's info and tile list go to `/var/lib/valhalla/pakete/`. Removing a
  country takes out only the tiles no other installed country needs; the last
  one brings the whole-area tar back. Only Valhalla restarts; backend and
  frontend keep running. A whole-area map package installed later replaces
  the countries: their records go, and the tar put aside for them is then out
  of date.
- **Measured on jeep-pi, 2026-11-16** (Germany and Switzerland from the DACH
  graph of 2026-11-02, Valhalla 3.9.0, 9 routes): from start to the first
  route 1.5 s, warm 4.24 s, cold 12.0 s, against 1.5 s, 4.26 s and 12.3 s
  with the DACH tar; routes across the border are the same to the metre as
  with the whole graph. **Waiting time** while the installer works (routing
  only; map and music keep running): Germany in 156 s, then Switzerland in
  73 s (the tar is rewritten), removing Switzerland 47 s (rewritten again),
  removing Germany as the last country 1 s (the tar is just deleted and the
  DACH tar comes back). Why one tar with index and not loose tiles (the first
  version was slower once warm, one tar without index slow to start): the
  README in `resources/tools/valhalla-pakete/`.
- **Routes stay inside the installed countries** (since
  0.22.0, #194, #197). Valhalla's large tiles (motorways and main roads)
  carry the main roads of the neighbouring countries too, so with Germany
  and Austria alone Berlin–Vienna went 680 km through the Czech Republic,
  where CarNine has no map. Each package therefore brings its Geofabrik
  border (`routing-<land>.poly`), which the installer puts next to the
  country's info and removes with it; `--list-routing` marks packages from
  before 2026-11-20 with „ohne Grenze“ (load the country again to fix it).
  The backend computes a route as before and checks it against the borders
  (a few milliseconds). Only if it leaves the installed countries does it
  compute it again, with thin rings along the border sent to Valhalla as
  `exclude_polygons`:
  1. all rings within 150 km of where the route left,
  2. if the new route leaves somewhere else, the whole outer border.

  Rings lie only on border parts that belong to no other installed country,
  so Germany–Austria stays open while Germany–Czech Republic is closed. A new
  route to the same destination (within 200 m, e.g. after a wrong turn)
  starts with the rings the last one needed; they are forgotten when a route
  needs none or the installed countries change. A route that starts or ends
  abroad is left as it is; if there is no way inside, the answer is "no
  route". Without country packages (a whole-area tar), or when an installed
  country has no border file, nothing changes. The borders are read from
  `[navigation] routing_packages_dir` (default `/var/lib/valhalla/pakete`)
  and again whenever the package files change.
  - **Needs `carnine-valhalla` 3.9.0-5.** Valhalla 3.9.0 crashes on
    `exclude_polygons` when tiles are missing, which is always the case
    with country packages (reported upstream as valhalla/valhalla#6530);
    3.9.0-5 carries the fix and raises the `exclude_polygons` limits in
    `valhalla.json` (`max_exclude_polygons_length` 50 000 km,
    `max_exclude_polygons_vertices` 20 000).
  - **Measured on jeep-pi, 2026-11-20** (Germany and Austria): Berlin–Vienna
    868.8 km over Bavaria, 8.5 s fully cold, 1.4 s for a new route to the
    same destination (also from Dresden). Munich–Salzburg and Passau–Linz
    needed no second request.
- Loading and removing countries from the user interface is not built.

**Our own test devices run with DACH** (Germany, Austria, Switzerland):
`./deploy_maps.sh pi@<device> --dach` takes `dach.mbtiles` (22.1 GB),
`dach_names.db` (2.3 GB) and their own `valhalla_tiles.tar` (6.6 GB) from
`~/develop/carnine-maps/dach` (`CARNINE_DACH_DIR`), a copy of the map
project's build with its `SHA256SUMS`; the demo tour is the same as for
Hessen. Replacing Germany with DACH needs about 29 GB free on the device (7 GB more
data plus the rsync copy of the tiles). jeep-pi and carnine-pc run with
DACH; on carnine-pc (Pi 3, 100 Mbit/s Ethernet) the 31 GB took 74 minutes
on 2026-10-01, at 8 to 10 MB/s.

Before that, **carnine-pc showed all of Germany** from 2026-09-26 to 2026-10-01:
`germany.mbtiles` (17.2 GB) and its `germany_names.db` (1.8 GB, 3.95 million
names) from `~/develop/carnine-maps/germany/`, deployed with
`CARNINE_MAP_TILES` and `CARNINE_NAMES_DATABASE` and `map_region =
"Deutschland"`. The Hessen tiles (2.3 GB) remain the default for testers and
smaller cards, with `germany/hessen_names.db`, as in the package for
`carnine-install-maps`.

#### GPS receiver

The backend takes its position from any receiver that speaks NMEA 0183 (it
uses `RMC` and `GGA`). Nothing in the code is tied to a model; what differs
between receivers is configuration:

1. **Device name.** The backend package installs
   `/lib/udev/rules.d/60-carnine-gps.rules`, which links known receivers to
   `/dev/gps`: u-blox (USB vendor `1546`, `ttyACM`) and the Prolific PL2303
   adapter (`067b:2303`, `ttyUSB`) found in many older mice. For another
   receiver, look up its IDs and add a rule in
   `/etc/udev/rules.d/61-carnine-gps-local.rules`:

   ```sh
   udevadm info --attribute-walk /dev/ttyUSB0 | grep -m2 -E 'idVendor|idProduct'
   echo 'SUBSYSTEM=="tty", ATTRS{idVendor}=="xxxx", ATTRS{idProduct}=="yyyy", SYMLINK+="gps"' \
     | sudo tee /etc/udev/rules.d/61-carnine-gps-local.rules
   ```

   Replug the receiver and check `ls -l /dev/gps`. Setting `serial_device` to
   the `/dev/serial/by-id/...` path works as well, without any rule.
2. **Line speed.** `serial_baud` (default 4800, the NMEA standard). USB CDC
   receivers (`ttyACM`) ignore it. On `ttyUSB` and UARTs it must match the
   receiver; to find it, try the common rates until readable sentences appear:

   ```sh
   for b in 4800 9600 38400; do
     sudo stty -F /dev/gps $b raw -echo; echo "== $b"
     sudo timeout 3 cat /dev/gps | head -c 300
   done
   ```

   The backend itself puts the line into raw mode at `serial_baud` when it
   opens it.
3. **Configuration** in a drop-in, e.g. `/etc/carnine/config.d/10-navigation.toml`:

   ```toml
   [navigation]
   position_source = "serial"
   serial_device = "/dev/gps"
   serial_baud = 4800
   ```

   then `sudo systemctl restart carnine-backend`. The log shows
   `GPS serial device opened`; `media_grpc_client ... positions` shows the
   fixes.

The service runs with the supplementary group `dialout`, which owns
`ttyACM*`/`ttyUSB*`. A receiver that is unplugged or not there yet is not an
error: the backend logs it and retries every 3 seconds.

Receivers with old firmware report a date 1024 weeks (19.6 years) too early,
the GPS week-number rollover; the one tested on 2026-09-25 said 2007-02-09.
The backend moves such dates forward and logs
`GPS receiver reports a date before a week-number rollover` once per connection.

Without a receiver, for example in WSL, `serial_device` can point at a plain
file or a named pipe of NMEA lines: the backend reads it as is, without line
setup.

#### Recording drives

With `track_directory` set in `[navigation]` (the device drop-in uses
`/var/lib/carnine/tracks`), the backend can write everything the receiver
sends to one file per drive, named after its GPS start time, e.g.
`2026-09-25T14-57-00Z.nmea`. Such a file is a valid `replay_file`: a real
drive becomes a trade-fair tour, and a problem seen on the road can be
replayed at the desk. The trade fair mode drives such a tour in rounds on its
own: [25 – Demo and Touch Tools, "Trade fair mode"](25-demo-and-touch-tools.md#trade-fair-mode).

Recording is switched live over gRPC, no restart needed, and the switch is
kept in the media database across restarts and deployments:

```sh
media_grpc_client <endpoint> track-recording on    # or off
media_grpc_client <endpoint> nav-status            # track_recording=on track_file=...
```

`NavigationService.SetTrackRecording` answers `FAILED_PRECONDITION` when no
`track_directory` is configured. Only the serial source writes; with the
replay the switch is kept but nothing is written. A new file starts whenever
recording is switched on and whenever the receiver is reopened (unplugged,
backend restarted). If the directory cannot be written, the backend logs it
once and pauses recording until it is switched again. At 1 Hz a receiver
produces roughly 1 MB per hour; nothing deletes old files.

In the frontend the switch is under Settings → Map settings → Map (#35,
0.24.0). It follows `NavigationStatus`: greyed out without `track_directory`
(`track_recording_available`), with the file being written or why nothing
is written (replay, no position) below it. While a file is written, the map
shows a small red **REC** in its top right corner. User manual:
[Optionen, Karteneinstellungen](bedienung/optionen.md#karteneinstellungen).

#### Reversing camera

The Kamera page (the former climate page, `DashboardDestination.camera`; a saved
page `climate` opens it) shows the picture through the `video_grabber`
plugin, pinned in `src/frontend/pubspec.yaml`. `build_pi.sh` builds its
`libvideo_grabber_view.so` against the same shell build as the bundle and
puts it into `/opt/carnine/frontend/lib/`. The page opens the device only
while it is shown and closes it when the page is left.

The capture path follows the device's format:

| Device | Driver | Format | Settings that apply |
|---|---|---|---|
| USB grabber with STK1160 (composite/S-Video) | `stk1160` | UYVY | `norm`, `input` (0–3 composite, 4 S-Video), `width` 360 or 720 |
| USB camera that offers MJPEG | `uvcvideo` | MJPEG, decoded on the Pi, 640×480 | none of them |
| USB camera with YUYV only | `uvcvideo` | YUYV, always 640×480 | none of them |
| older webcam such as the Microsoft LifeCam VX-3000 | `gspca` (`sonixj`) | JPEG, decoded on the Pi | none of them; **freezes the Pi**, see below |

A device that offers several formats is read in the order UYVY, MJPEG/JPEG,
then YUYV (since video_grabber 14e3a66, carnine2 5ce03e5; before, YUYV came
before MJPEG). To
go back to YUYV for a USB camera, set `VG_FORMAT=yuyv` in the environment of
the frontend with a drop-in such as
`/etc/systemd/system/carnine-frontend.service.d/50-vg-format.conf`
(`[Service]` and `Environment=VG_FORMAT=yuyv`), then
`sudo systemctl daemon-reload` and restart `carnine-frontend`. JPEG frames are decoded with libjpeg-turbo (`libjpeg.so.62`,
which is why `carnine-frontend` depends on `libjpeg62-turbo`); a cut-off or
broken frame is dropped, the log names the first error and counts the rest
when the device is closed. The decoder came with video_grabber a6bc71f
(carnine2 27d4373). Proven so far with one camera for a short run: the
LifeCam on carnine-pc gave 12 frames/s, 118 decoded, 0 broken, 7.8 ms per
frame. On 2026-10-23 the USB camera on jeep-pi (Jieli 1224:2a25) ran
30 min in MJPEG on the camera page: 30 frames/s, one broken frame right
after opening and none after, the frontend at about 17 % of one core, its
memory not growing; the picture arrived after 57–60 ms instead of 154 ms in
YUYV, also with 5ce03e5 and no drop-in (docs/10, "Rear camera latency").

**Do not use `gspca` cameras.** On 2026-10-13 the LifeCam VX-3000 froze
carnine-pc (Pi 4, kernel 6.18.50) three times after one and a half to two and
a half minutes of streaming, with and without the app, on the external hub
and directly on the Pi; no oops, no throttling, only `Not enough bandwidth`
from `sonixj` when the device was opened. Short runs of ten seconds worked,
so a quick look does not show it. For a reversing camera take a USB camera
that `uvcvideo` drives.

At width 720 the STK1160 fills USB 2: on jeep-pi about two thirds of the
frames came incomplete and the page showed about 10 per second; at 360, the
default, all 30 arrive. At 720 on a hub shared with the boot SSD the grabber
stalled the USB controller, so put grabber and camera straight on the Pi.

Plug the camera in only while the Pi is off. On jeep-pi (2026-11-27) a USB
camera plugged into a Pi port while running (with the USB power meter in
between) made the supply on that port
dip (a USB power meter on the same port restarted), and the Pi's whole USB
side hung: touch dead, SSH dropped at once while ping still answered (the root
file system is on the USB SSD). Only switching the power off and on
brought it back. The likely cause is the camera's inrush current; there is
no log, the journal on jeep-pi is not persistent.
Measured current of the grabber, not the camera that hung (FNB58,
2026-11-27, on the powered hub): the STK1160 grabber draws about
0.21 A at rest and 0.22 A while it delivers NTSC at 30 frames/s (it
announces 500 mA), the camera behind it has its own supply.

**Settings.** The backend keeps them (`CameraService`); the frontend reads
the settings in effect when it opens the page. Defaults come from `[camera]`
in the configuration (template in `resources/config/carnine.toml`, best set
in a drop-in such as `/etc/carnine/config.d/30-camera.toml`, then restart the
backend). What `SaveCameraSettings` stores goes into the database and wins
over the configuration, field by field. There is no settings page yet (#79);
until then the example client does it:

```bash
media_grpc_client <endpoint> camera-devices    # /dev/video0 <name> driver=stk1160
media_grpc_client <endpoint> camera-settings   # the settings in effect
media_grpc_client <endpoint> save-camera-settings - pal 2   # '-' keeps a value
```

`camera-devices` lists the first node of each video device and leaves out
the SoC's own nodes (`bcm2835-*`, `rpi-*`), so a Pi without a camera shows
none. `SaveCameraSettings` refuses a device outside `/dev/video*` and
`/dev/v4l/`, an unspecified norm, an input above 15 and any width other than
360 or 720 with `INVALID_ARGUMENT` and stores nothing. A changed
configuration has no effect on a field the database already holds; save that
field again instead.

**Reverse gear (#137, backend since 907f85b, CAN since 535b827).** The
backend reads the reverse gear from a GPIO input, from a bit field of a CAN
message or, for trying without a car, from a demo source. The
frontend shows the camera page while the gear is in and goes back to the
page from before when it is out (#191, user guide
[Kamera](bedienung/kamera.md#rückwärtsgang)). Set it in
`[reverse_gear]` (template in `resources/config/carnine.toml`, best in a
drop-in such as `/etc/carnine/config.d/40-reverse-gear.toml`, then restart
the backend):

```toml
[reverse_gear]
source = "gpio"          # "none" (default), "gpio", "can" or "demo"
gpio_line = 26           # GPIO 26 = header pin 37; no default
# gpio_chip = "/dev/gpiochip0"
# active_low = true      # low while the gear is in (optocoupler to ground)
# bias = "pull_up"       # "pull_up", "pull_down" or "none"
# debounce_ms = 50       # 0 to 1000, done by the kernel; 0 turns it off
```

From the car's CAN bus instead (the values are made up; which message,
byte and bits carry the gear depends on the car):

```toml
[reverse_gear]
source = "can"
# can_interface = "can0" # a SocketCAN interface, brought up beforehand (docs/24)
can_id = 0x123           # identifier of the message; no default
# can_extended = false   # true for a 29-bit identifier
can_byte = 2             # 0 to 7; no default
can_mask = 0x01          # the bits of can_byte that hold the gear, not 0
can_value = 0x01         # data[can_byte] & can_mask == can_value: gear in
# timeout_ms = 500       # 50 to 10000: no message this long, gear unknown
# debounce_ms = 50       # here done by the backend: a change counts once it stood this long
```

- The CAN source reads classic CAN frames over SocketCAN. The kernel
  filters on the identifier, so the backend sees only that one message.
  `data[can_byte] & can_mask == can_value` means in, any other value out.
  The values are checked at start: an identifier too large for 11 bits
  (without `can_extended`), a `can_value` with bits outside `can_mask` or
  a missing value is refused at start with a message saying which.
- A message that stops coming makes the gear `UNKNOWN` after `timeout_ms`,
  never `OUT`: a pulled plug must not look like a car going forward. The
  first message after `UNKNOWN` counts at once; after that a change counts
  once it has stood for `debounce_ms`. A message too short for `can_byte`
  is ignored and logged once per opening of the interface.
- The backend does not set up the interface. Bit rate and `ip link set
  can0 up` belong to the system ([docs/24](24-can-adapter-mcp2515.md#bringing-up-can0)).
  An interface that is missing or down makes the gear `UNKNOWN`; the
  backend tries again every 5 s.
- `GetReverseGear` names the source `REVERSE_GEAR_SOURCE_CAN` (#396).
- Test without a car: `resources/tools/can/vcan-test.sh` runs the
  backend's CAN tests against a `vcan0` in a user namespace of its own, no
  root needed (the kernel module `vcan` must be there; once `sudo modprobe
  vcan` if not). CI runs them on every push.
- All values can also be set on the expert page (heading "Rückwärtsgang").
- `gpio_line` has no default because it depends on the wiring; GPIO 26
  (pin 37) is the input planned for the car (wiring and levels in
  [docs/24](24-can-adapter-mcp2515.md#reverse-gear-input-gpio-26)). The backend
  opens the line through `/dev/gpiochip0`, which its package gives the
  `gpio` group.
- The gear is `IN`, `OUT` or `UNKNOWN`. If the line cannot be opened or
  read, it is `UNKNOWN`, never `OUT`; the backend tries again every 5 s and
  logs each new error once.
- `SystemService`: `GetReverseGear` returns the status (source, gear, time
  of the last change), `StreamReverseGear` sends it first and then every
  change. `SetReverseGear` works only with `source = "demo"` and returns
  `FAILED_PRECONDITION` otherwise, so no client can overrule the car.

```bash
media_grpc_client <endpoint> reverse-gear            # status now
media_grpc_client <endpoint> reverse-gear-stream     # status, then each change
media_grpc_client <endpoint> set-reverse-gear in     # in|out|unknown, demo only
```

Tested so far in WSL (demo source, a GPIO source without a chip, and the
CAN source against `vcan0`), not yet on a Pi with a real switch or a real
CAN bus (#137 stays open for that).

#### Switches over MQTT

Since #134 (in `feature/backend` since 2026-12-18, ADR-040) a control on
the page "Controls" can be a device at an MQTT broker. The broker is not part
of the image. It stands in the car's LAN, e.g. a mosquitto on a router or on
a Home Assistant box. The backend speaks MQTT 3.1.1 over plain TCP, without
TLS. All keys with their defaults are explained in
`resources/config/carnine.toml`; the short form:

```toml
[mqtt]
broker = "mqtt://broker.local:1883"  # or "host:port" or "host" (port 1883)
# client_id = "carnine-<hostname>"    # two clients with one id throw each other out
# username = "carnine"                # only if the broker wants it
# password = "..."                    # not shown on the expert page or in debug output
# keep_alive_seconds = 30             # 5-3600
# publish_controls = false            # announce our own controls, see below
# base_topic = "carnine/<client id>"  # client id in lower case, other characters as _
# discovery_prefix = "homeassistant"

[[controls]]                          # topics by hand
id = "awning_light"
name = "Markisenlicht"
type = "switch"                       # a slider sends its level 0-100
chip = "mqtt"
topic = "cmnd/markise/POWER"
state_topic = "stat/markise/POWER"    # optional: the device's report is the state
# payload_on = "ON"
# payload_off = "OFF"
# restore = false                     # true: send the last value on the first connect

[[controls]]                          # a device that announces itself
id = "outdoor_light"
name = "Außenlicht"
type = "switch"
chip = "mqtt"
discovery_id = "example_outdoor_light"  # its unique_id (or object id)
# state_path = "a.b"                  # only if its value_template is more than a path
```

- The backend connects only when a control has `chip = "mqtt"` or
  `publish_controls` is on. A broker that nothing uses is logged and left
  alone.
- Topics are plain, without `+` or `#`. A switch also understands `1`/`0`,
  `true`/`false` and `on`/`off` on its state topic; a slider understands a
  number.
- With `discovery_id` the backend reads `<discovery_prefix>/.../config` and
  takes the device with that `unique_id`. Switches fit a `switch` or a
  `light`, sliders a `number` (the slider's 0–100 spans its min–max, in
  its steps) or a light with brightness (also schema `json`). Such a control is available while the
  broker is there and the device reports `online` (without an availability
  topic: always). Until its first report the page shows the last known
  value. There is no `restore` for it.
- **Nothing is sent at start, on a reconnect or when the backend exits.** A
  restart of the car PC does not switch off what someone else switched on.
- With `publish_controls = true` our own switches and sliders (not the MQTT
  ones, not the backlight, only ids of `a-z`, `0-9`, `_` and `-`) appear
  in Home Assistant by MQTT discovery: a switch as `switch` with ON/OFF, a
  slider as `number` 0–100. `<base>/<id>/set` takes commands, retained ones
  are ignored. `<base>/<id>/state` and `<base>/<id>/availability` carry the
  state, `<base>/availability` the device (last will `offline`, also sent
  on exit).
- **Security:** with `publish_controls` anyone who may publish on
  `<base>/<id>/set` switches the car's relays. Give the broker users and
  ACLs, and keep it in the car's own LAN. The password goes to the broker
  in clear text (no TLS). The configuration holds it in plain text too:
  the image installs `/etc/carnine/config.toml` as `0660 root:carnine`; a
  drop-in with the password needs the same.

Tested with the backend in WSL: against mosquitto 2, and on 2026-12-13
with an ESP32 at the same mosquitto in the LAN (a Tasmota-style relay, a
light with `schema: json`, a set point 5–30 in steps of 0.5). Not tried on
a Pi yet.

#### Clock without network

The Raspberry Pi has no battery-backed clock. At boot systemd-timesyncd
starts from the time it saved at the last shutdown and corrects it over NTP
once a network is there; in the car there usually is none.

**With a DS3231 module** the time survives without network. The image loads
its driver (`dtoverlay=i2c-rtc,ds3231` in `config.txt`) and ships `hwclock`
(`util-linux-extra`). The driver sets the system clock itself when it
registers `/dev/rtc0`, about 2.4 s into the boot, and with network the
kernel writes the NTP time back into the module every 11 minutes
(`RTC_SYSTOHC`). A new module is set once, when the system time is right
(network, GPS fix or SSH from a laptop): `sudo hwclock -w`; `sudo hwclock -r`
reads it. Without the module the driver should find nothing at 0x68 and
create no `rtc0` (not tried yet). Tried on carnine-pc
(2026-10-10): system time set to 2025 by hand, NTP off, reboot, and the time
came from the module. Tried without network (2026-10-11): jeep-pi 3.5
minutes without power and LAN, the kernel set the clock from the module and
every log line had the right time; the first NTP sync later moved it by at
most a second (the module counts whole seconds). Whether the cell keeps the
time over hours without power is not tried yet. `i2cdetect -y 1` (i2c-tools,
in the image) shows the module at 0x68 and 0x57.

The module keeps its time on a CR2032 coin cell. Without the cell and
without power (for example while soldering) the time is lost: at the next
boot the kernel logs `rtc-ds1307 1-0068: SET TIME!` and `hctosys: unable to
read the hardware clock`, the system starts from the time systemd-timesyncd
saved at the last shutdown, and the log carries that wrong time until NTP
corrects it; from then on the kernel writes the right time back into the
module. With the cell back, `sudo hwclock -r` shows whether the module holds
the time.

**Without a module**, with
`set_system_clock = true` in `[navigation]` (the device drop-in sets it) and
the serial source, the backend sets the clock from the first valid GPS fix:

- only while the kernel reports the clock as not synchronized, so NTP always
  wins when it is available;
- only when it is more than 2 seconds off, and once per backend start;
- after the week-number rollover correction above.

The log says `system clock set from GPS time` with the old and new time. The
unit grants `CAP_SYS_TIME` for this. Without the capability, for example when
the backend runs in WSL, it logs `could not set the system clock` once and
carries on. The replay source never sets the clock.

The image sets the time zone to `Europe/Berlin`, which is what the clock in
the UI shows; logs stay in UTC. Another zone:
`sudo timedatectl set-timezone <Zone>`, then restart `carnine-frontend`.

A settings change through `ConfigService` rewrites `config.toml` with the
merged values. The drop-ins are applied after it on the next start and still
win.

#### Audio output

Without a setting the backend plays through cpal's
`default_output_device()` (`src/backend/src/cpal_audio_engine.rs`), which on
the Pi is ALSA's `default` device, and sets the volume with
`amixer -M -c 0 set PCM` (`src/backend/src/audio_volume.rs`). Both therefore
follow **ALSA card 0**, which the image variant chooses (below). Since #48
(4c9a7ae) `[audio] output_card` can name the card instead (see
[Choosing the output in the configuration](#choosing-the-output-in-the-configuration)).

**Buffer** (cpal 0.18, #239/#240, since v0.24.0): the stream asks ALSA for
a period of **50 ms**, within the range the device allows; cpal keeps two
periods, so the buffer holds 100 ms, as with cpal 0.16. On carnine-pc ALSA
reports 48 kHz, period 2400 and buffer 4800 frames. With the device's own
period (two short periods) there were audible dropouts. An underrun (xrun)
no longer ends the output: cpal recovers by itself, and the backend only
logs it: the first as `cpal audio output underrun (xrun), recovered by
cpal` (warn), then every 100th as `cpal audio output underruns so far`
(info), the others at debug. Only a lost device drops the stream. For listening tests
`CARNINE_AUDIO_PERIOD_MS` (5–500, default 50; other values are ignored)
changes the period, for example in a systemd drop-in for
`carnine-backend.service`. It is meant for tests only and has no setting in
the configuration.

The Pi 4 has three cards (`config.txt` from pi-gen
keeps `dtparam=audio=on`):

| ALSA name | Output |
|---|---|
| `vc4hdmi0` | HDMI0, the port next to USB-C, where the panel is |
| `vc4hdmi1` | HDMI1 |
| `Headphones` | 3.5 mm jack (`snd_bcm2835`) |

Without a setting, which one becomes card 0 depends on the order the modules
load. On carnine-pc HDMI0 came first because `vc4` is in the initramfs (for
the EDID override and Plymouth) and `snd_bcm2835` is not; on jeep-pi the jack
came first. **The image therefore fixes HDMI0 as card 0** (step "Choose ALSA
card 0" in `resources/debos/raspbian.yaml`, `carnine-audio-output.sh`)
by reserving the card slots per driver in the ALSA core module `snd`:

```
# /etc/modprobe.d/carnine-audio.conf
options snd slots=vc4,vc4,snd_bcm2835
```

The two vc4 cards take 0 and 1, the jack stays available as card 2. Tried on
jeep-pi, where the jack loads first: the line moved HDMI0 from card 1 to card
0. Check after a reboot:

```bash
cat /proc/asound/cards                  # 0 [vc4hdmi0 ], 1 [vc4hdmi1 ], 2 [Headphones]
cat /sys/module/snd/parameters/slots    # vc4,vc4,snd_bcm2835,...
```

Where `snd` already loads from the initramfs together with `vc4` (carnine-pc
and the image), the file must be in the initramfs too, since dracut runs with
`hostonly="no"` and does not take `/etc/modprobe.d` along by itself. The
image step therefore also writes

```
# /etc/dracut.conf.d/carnine-audio.conf
install_items+=" /etc/modprobe.d/carnine-audio.conf "
```

and the later `dracut --regenerate-all` builds it in. Check with
`sudo lsinitrd -f etc/modprobe.d/carnine-audio.conf /boot/initrd.img-$(uname -r)`.
On jeep-pi the file worked without this.

On a device set up before this step, write both files by hand, keep a copy
of the old initramfs, rebuild it for the running kernel and reboot:

```bash
sudo cp /boot/initrd.img-$(uname -r) /root/initrd.img-$(uname -r).bak
sudo dracut --force /boot/initrd.img-$(uname -r) $(uname -r)
sudo systemctl reboot
```

dracut copies the result to `/boot/firmware/initramfs8` itself, the file the
firmware loads.
On carnine-pc this gave `vc4,vc4,snd_bcm2835` in
`/sys/module/snd/parameters/slots` and HDMI0 as card 0.
`options snd_bcm2835 index=2` does **not** work: the driver has no `index`
parameter (only `enable_hdmi`, `enable_headphones`, `force_bulk`,
`num_channels`), and modprobe ignores the line without a word.

**Using the jack instead** (a panel without speakers, or a car without
speakers on HDMI): build the image with `-t audio_output:jack` (#64), or on a
running device swap the order in the same file,

```
options snd slots=snd_bcm2835,vc4,vc4
```

so the jack becomes card 0, and rebuild the initramfs as above. Tried on
carnine-pc, where `vc4` loads from the initramfs: 0 Headphones,
1 vc4hdmi0, 2 vc4hdmi1, the backend played on the jack and used amixer.
Again on 29.09.2026 on the Pi 3 by the steps in the user guide: 0 Headphones,
1 vc4hdmi, `audio volume restored percent=65` (-33.24 dB on the jack), playback
ran on card 0; dracut takes one to two minutes there.
Two things differ from HDMI:

- The jack's `PCM` is a mono hardware control with another range
  (-102.39 … +4 dB against -51 … 0 dB on HDMI). Without `-M` amixer mapped
  percent linearly onto that raw range, and the same percentage was far
  quieter on the jack (65 %: -33.24 dB against -17.80 dB). Since #65 the
  backend uses `-M`, which follows the dB curve, so the outputs sound alike.
  Measured on the Pi 3: 42 % is -18.00 dB on HDMI and -18.61 dB on the jack,
  50 % is -14.60 dB on HDMI, 25 % is -32.12 dB on the jack.
- The stored volume applies to both outputs, so after switching the backend
  starts at the same percentage.

The state file holds `42 mapped` since #65. A bare number from an older
version is on the old linear scale: at the next start the backend sets it
the old way once, reads the mapped percent back and keeps that, so the level
does not change with the update (on carnine-pc 65 became 42, -17.80 dB then
-18.00 dB).

Since 0.23.0 the output can be chosen in the UI, on the
expert page (**Settings → System → Experts**, `audio.output_card`, #207);
it takes effect at the next start of the backend.

The `PCM` control on an HDMI card does not come from the driver, which has
no mixer: `/usr/share/alsa/cards/vc4-hdmi.conf` (package `libasound2-data`)
builds the card's `default` device as plug → softvol `PCM` → IEC958, since
vc4 only accepts `IEC958_SUBFRAME_LE` (see
[20 – Media Backend Plan](20-media-backend-plan.md#the-pop-comes-from-the-hdmi-sink-not-from-the-backend)).
No own `asound.conf` is needed for it. Two catches:

- The softvol control only exists once the device has been opened. At boot
  `alsa-restore` creates it from `/var/lib/alsa/asound.state`, where the
  entry "PCM Playback Volume" has to be. The image ships such a file
  (`resources/debos/alsa/asound.state`, 50 %), and the backend starts after
  `alsa-restore`. Without it the backend's first open creates the control,
  and the kernel lets only the handle that created it write it while softvol
  keeps it open: every `amixer set` then fails with "Invalid command!"
  (EPERM) and the volume stays at 100 % for that whole session (#61).
- The backend decides **once at startup** whether it can use amixer. If
  `PCM` is missing at that moment, the volume slider has no effect until the
  backend is restarted. The output chosen on the expert page (#207) also
  applies only from the next start.

On a device that has never played through HDMI, create and store the control
once:

```bash
speaker-test -D default -c 2 -t sine -l 1
sudo alsactl store
amixer -c 0 get PCM                         # the control is there
sudo systemctl restart carnine-backend
```

Then check in the UI that music plays on the panel and that the volume
slider changes `amixer -c 0 get PCM`.

#### Choosing the output in the configuration

Since #48 (4c9a7ae) the output can be chosen without another image or the
modprobe and initramfs steps above: name the card in a drop-in such as
`/etc/carnine/config.d/50-audio-output.toml` and restart the backend
(`sudo systemctl restart carnine-backend`); the setting is read at start.

```toml
[audio]
output_card = "Headphones"   # ALSA card id from /proc/asound/cards
# mixer_control = "PCM"      # default; a USB card may call it "Speaker" or "Master"
```

- The id is the name in brackets in `/proc/asound/cards`, e.g. `Headphones`
  for the jack, `vc4hdmi0` / `vc4hdmi1` for the HDMI ports. It stays the same
  across boots, the card number may not.
- At start, before anything else runs, the backend sets `ALSA_PCM_CARD=<id>`
  (#214). ALSA's `default` device is then that card's own default, with the
  card's configuration (softvol, IEC958 on the Pi's HDMI). The volume is set
  with `amixer -M -c <id>` on `mixer_control` (`amixer -c <id> scontrols`
  lists the controls of a card). The log says
  `audio output: configured card card="<id>" alsa_pcm_card=Some("<id>")`.
- **Since v0.24.0 the backend opens the card by its name** (#250, PR #254):
  from cpal's device list it takes, best first, `default:CARD=<id>` (the
  card's own configuration), then `sysdefault:CARD=<id>`, then
  `plughw:CARD=<id>` (format conversion only), never `hw`. The log says
  `cpal opens the configured card by name card="<id>" device=…`. If the list
  has none of them, it warns `no ALSA device of the configured card to open
  by name, playing on default` with the names it saw, and plays on
  `default` as before. Up to v0.23.0 it opened ALSA's `default` and relied
  on `ALSA_PCM_CARD` alone.
- **In 0.22.0 the choice did not take effect:** the backend looked for a
  device named `default:CARD=<id>`, which cpal does not list, so playback
  stayed on card 0 while the volume went to the configured card. Fixed with
  #214, since 0.23.0. No device had `output_card` set.
- A card that is not in `/proc/asound/cards` gives the warning
  `configured audio output not found, playing and setting the volume on card 0`;
  playback and volume then both stay on card 0, as without the setting.
- Without `output_card` nothing changes: the image variant
  (`carnine-audio-output.sh`) stays the default way to set the output.
- **With the `hdmi-ac3` variant** `/etc/asound.conf` sets ALSA's `default`
  itself (softvol "PCM" on card 0 → loopback → `carnine-ac3.service`).
  - **Since v0.24.0** `output_card` works there too, because the backend
    opens the named card directly. `default:CARD=<id>` is then missing from
    the list (the `pcm.!default` overrides it), so it takes
    `sysdefault:CARD=<id>`, as intended. Tested on jeep-pi on 2026-11-27
    with `output_card = "Headphones"`: the loopback (card 3) closed, the
    jack (card 2) open with 2 channels at 48 kHz, sound from the jack.
    Without the drop-in it went back to AC-3 with 4 channels.
  - **Up to v0.23.0** `ALSA_PCM_CARD` had no effect there. The sound kept
    going through the AC-3 encoder, while the volume went to the named card
    and the slider did nothing. On those versions leave `output_card` unset
    with this variant.
- **One volume for all cards:** the backend keeps a single volume in
  `volume_state_path`, whichever card plays. After a switch of the card the
  new card starts at the volume last set on the old one (jeep-pi
  2026-11-27: back on AC-3 at 18 % instead of 32 % after the jack test).
  Check the volume after changing `output_card`, above all before the
  amplifier plays.

`AudioService.ListAudioOutputs` lists the cards, the configured one, whether
it is present, and the card and control the volume is set on:

```bash
media_grpc_client <endpoint> audio-outputs   # "*" marks the configured card
```

Tested on jeep-pi on 20.11. with #214, through a test binary: with
`output_card = "Headphones"` the stream ran on the jack's card (2) and
`set-volume` changed only that card; with a missing card the warning came and
playback and volume stayed on card 0, and `audio-outputs` showed
`present=false`. The jack was checked through the ALSA state
(`/proc/asound/card2/pcm0p` RUNNING), not by ear: nothing is connected there.

#### Four speakers over AC-3 (`hdmi-ac3`)

For a car with front and rear speakers, the sound can leave HDMI0 as an AC-3
(Dolby Digital) bitstream to a 5.1 decoder between the Pi and the panel, such
as the HDMI splitter with analogue outputs on jeep-pi (since 13.10.2026). Such
a decoder takes multichannel sound only as AC-3 or DTS; its EDID offers no
multichannel PCM, and plain stereo PCM it plays in front only.

**What the backend does** (fdc3b66, 3dd494d). With `[audio] channels = 4` it
opens the output with four channels in ALSA's order: front left/right, rear
left/right (with 6, centre and LFE stay silent). The mixer renders front and
rear apart:

| | Front | Rear |
|---|---|---|
| Music | yes, lowered during an announcement (`music_under_percent`) | yes, always at the rear level |
| Announcements | yes | no |
| Pause | silent | silent |

`[audio] rear_percent` (0–100, 100 unless given) scales the rear channels
after the mixer, for a rear amplifier much stronger than the front one. It
is linear like the music level under announcements: 50 ≈ −6 dB,
30 ≈ −10 dB, 10 = −20 dB. On jeep-pi (160 W behind, 20 W in front) 30 fitted
by ear; the template `resources/config/carnine.toml` carries it as an
example. Without `channels` (or with 2) everything is stereo as before and
`rear_percent` does nothing. The configuration check refuses `channels` other
than 2, 4 or 6 and `rear_percent` above 100. Both are read at start, so a
change needs `sudo systemctl restart carnine-backend`; the UI does not
touch them.

**The chain.** The encoding runs in a service of its own, behind the ALSA
loopback (`snd-aloop`), not inside ALSA's `default` device (037837a):

```
backend (4 ch, 48 kHz) → plug → softvol "PCM Playback Volume" (card 0)
  → plug (S16_LE, 48 kHz, 4 ch) → hw:CARD=Loopback,DEV=0
hw:CARD=Loopback,DEV=1 → carnine-ac3: ffmpeg (AC-3 quad, 448 kbit/s, IEC 61937)
  → aplay → hdmi:CARD=vc4hdmi0,AES0=0x06
```

- `/etc/asound.conf` replaces the `default` device with the first line. The
  volume control keeps the full name `vc4-hdmi.conf` gives it, so
  `alsa-restore` and the backend's `amixer -c 0 sset PCM` find one control,
  not two (e11179e: with a plain `PCM` the first start on jeep-pi stayed
  silent). It sits in front of the encoder, because a bitstream cannot be
  scaled afterwards. `card 0` is safe: `options snd slots=vc4,vc4,snd_bcm2835`
  (`carnine-audio.conf`) keeps card 0 for vc4hdmi0, and the loopback is
  always addressed by its name.
- `/etc/modprobe.d/carnine-ac3.conf` loads the loopback as
  `snd-aloop id=Loopback pcm_substreams=1`, `/etc/modules-load.d/carnine-ac3.conf`
  loads it at boot.
- `carnine-ac3.service` (user and group `carnine`, supplementary group `audio`,
  `Restart=always`)
  runs `/usr/local/sbin/carnine-ac3-encoder`: `ffmpeg` reads the four channels
  from the other end of the loopback, encodes AC-3 and packs it as non-audio
  IEC 61937 (`-f spdif`), `aplay` sends it to HDMI0 as 2 channels at 48 kHz
  (buffer 200 ms, period 50 ms); `AES0=0x06` marks the stream as non-audio.
  The layout is fixed to `quad` (front left/right, rear left/right, AC-3 mode
  2/2): left to itself, ffmpeg guesses "4.0", centre plus one rear channel.
  `CARNINE_AC3_INPUT` and `CARNINE_AC3_OUTPUT` change the devices for tests.
- The backend opens the device at 48 kHz whenever `channels` is set
  (5bfbf8f). At 44.1 kHz the plug resamples and reports "ready" too early,
  and the audio thread spins.

`channels = 6` would need `channels 6` in `pcm.carnine_loop`, `-channels 6`
and the layout `5.1` in the encoder.

**Why not the `a52` plugin.** The first chain (fdc3b66, 3dd494d) put the
`a52` plugin of `libasound2-plugins` straight into `default`. It played, but
cost about one core all the time: on jeep-pi the backend took 66–101 % of a
core instead of 9–22 % with stereo, the whole system 32–42 % of four cores.
Almost all of it was system time in the audio thread `cpal_alsa`. `a52`
passes the device's "ready" on although it cannot take data yet, so the
writer spins (about 19,000 `SYNC_PTR` calls in 5 s, with silence too); its
periods are fixed at 1536 frames (alsa-plugins 1.2.12). A `dmix` in between
would calm it, but `dmix` cannot feed vc4 HDMI, which takes only IEC958
subframes. Behind the loopback the backend writes into a plain hardware
buffer and the encoder blocks properly.

**Switching it on.** Build the image with `-t audio_output:hdmi-ac3`: HDMI0
stays card 0 as with `hdmi`, and `carnine-audio-output.sh` writes
`/etc/asound.conf`, the two `snd-aloop` files, the encoder script, the
service (enabled) and `/etc/carnine/config.d/20-audio-ac3.toml`
(`[audio]` `channels = 4`). `ffmpeg` is in the image anyway, no extra
package is needed. Add `rear_percent` in a drop-in of its own if the rear is
too loud. On a running device the same by hand, as the user guide page
[Ton über vier Boxen](bedienung/ton-vier-boxen.md) shows; `modprobe snd-aloop`
saves the reboot, a new initramfs is not needed.

**Switching it off.** `systemctl disable --now carnine-ac3`, delete
`/etc/asound.conf`, the drop-in (or the `channels` line), the service, the
encoder script and the two `snd-aloop` files, and restart the backend: it is
stereo PCM on HDMI0 again, exactly as before. Building with `hdmi` or `jack`
removes all of them too.
There is no switch in the UI on purpose: without an AC-3 decoder in front of
it, a panel or TV that takes only PCM stays silent. A switch would belong on
the expert page (#138).

**Checks.** The backend log names the channels when the stream starts:

```
cpal audio output stream started … channels=4 sample_format=F32
```

ALSA's plug offers I8 first, which the stream cannot write, so the backend
picks f32, i16 or u16 with the asked channels. If the device offers none,
the backend logs "offers no usable configuration with 4 channels" and
behaves as without an
output device: it reports `AUDIO_OUTPUT_UNAVAILABLE`, the UI shows its hint,
and the player retries (#55, #56).

On carnine-pc (13.10.2026, the chain into the ALSA loopback instead of HDMI,
nothing audible) the encoder kept four discrete channels (`quad(side)`), the
volume control lowered all four alike, and the backend at `channels = 4` put
music on front and rear at −22 dB, during an announcement front −32 dB plus
speech and rear −22 dB without speech. On jeep-pi Michael heard it through
the splitter (switch set to 5.1) on four speakers.

`journalctl -u carnine-ac3` shows underruns of `aplay`. One right after the
start of backend and frontend is harmless; regular ones would mean that the
clocks of loopback and HDMI drift apart.

**CPU.** The stream runs all the time, also while the music is paused
(silence in the bitstream, so the decoder keeps its lock). On jeep-pi with
music and replay announcements (13.10.2026, 3 × 60 s):

| | Backend (% of one core) | ffmpeg | aplay | System (% of four cores) |
|---|---|---|---|---|
| Stereo, HDMI | 9–22 | – | – | 18–23 |
| `a52` plugin, 44.1 kHz | 66–101 | – | – | 32–42 |
| Loopback + `carnine-ac3` | 10–23 | 6.8 | 0.7 | 17–22 |

So AC-3 now costs little more than the encoder. In a run of almost ten hours
(13.10.2026, 08:23–18:07, music and replay announcements all the time, 1381
announcements) there was one underrun of 0.02 ms (12:28:23, without an
announcement or any other event in the journal), no pattern, and no restart
of `carnine-ac3` or the backend. The backend averaged 2.5 % of a core (peaks
up to 31 % are the speech synthesis), ffmpeg 6.9 % (5.7–8.6 %), 31–39 °C,
`throttled` 0x0 throughout, nobody heard a crackle.

**No pop.** The splitter does not pop when playback stops: the carrier never
breaks off, because pause is silence inside the running AC-3 stream. That
fits the finding that the pop comes from the Waveshare panel losing the HDMI
carrier, not from the Pi
([20 – Media Backend Plan](20-media-backend-plan.md#the-pop-comes-from-the-hdmi-sink-not-from-the-backend)).

On jeep-pi the panel runs with an EDID override that joins the 1024×600
timings of the 7H to the audio block of the splitter
(`waveshare-7h-splitter-261013.bin`), so the Pi keeps the panel's mode while
the splitter announces AC-3.

#### Spoken turn announcements

The package `carnine-voice` (installed by the image recipe) brings
sherpa-onnx 1.13.8 and the German voices `thorsten-medium` (default) and
`thorsten-low`; the backend loads them at run time and runs on silently
without them. `[voice]` picks the voice, the core (default 3) and the levels;
switch, loudness and the music's level set over gRPC are saved in the media
database (schema 13) and win over the configuration. Since #257 (#159) the
backend adds spoken lane hints ("Die rechten zwei Spuren benutzen.") to the
advance notice where the lanes are clear; `[voice] lane_hints` (default
`true`) sets the default, the saved switch (schema 16) wins, a change counts
from the next route. Details, the flow and the
measurements: [26 – Spoken Turn Announcements](26-turn-announcements.md).

#### Music from the phone (Bluetooth)

Since 0.24.0 (#225) the image installs `bluez-alsa-utils`,
`libasound2-plugin-bluez` and `firmware-realtek` and sets up bluetoothd and
bluealsa with `resources/debos/carnine-bluetooth.sh` (checked during the
build): pairable only in a window the backend opens, by code comparison,
Secure Connections on (not `only`, with it a new phone hung at "pairing",
#327; a test Pi set up before needs a reboot after the change), bluealsa
as `a2dp-sink` only, `bluealsa-aplay` masked, Bluetooth unblocked in
rfkill at boot. The backend wants `bluetooth.service` but runs without it.
`[bluetooth]` is off by default; the switch in the settings is saved in the
media database (schema 18). Details, the rules and the
command-line client: [28 – Music from the Phone](28-music-from-phone.md).

#### Updates on request from GitHub releases

Since #148 (from 0.25.0) the device can update itself from the GitHub
releases of `DerKleinePunk/carnine2`, **only on request** and never while
driving. The decision, the keys and what was left out: ADR-027. Map data
stays with `carnine-install-maps`; kernel, overlays and `config.txt` come
with apt or a new image.

**What a release carries:** `carnine-backend.deb` and `carnine-frontend.deb`,
`carnine-valhalla.deb` and `carnine-voice.deb` only when they changed, the
SBOMs, `SHA256SUMS` and `SHA256SUMS.minisig`. The device downloads only
`SHA256SUMS`, its signature and the packages listed there. How a release is
made and signed: "Signed release for the update on the device" in
[CONTRIBUTING.md](../CONTRIBUTING.md).

**Configuration** (`[update]`, off without the section). The image switches
it on from 0.25.0, the version of the first signed release (Michael,
2026-12-01); images before that and devices updated by hand need the
section:

```toml
# /etc/carnine/config.d/<name>.toml
[update]
enabled = true
# source = "https://api.github.com/repos/DerKleinePunk/carnine2/releases/latest"
# keys_dir = "/usr/share/carnine/update-keys"
# cache_dir = "/var/cache/carnine/update"
# keep_versions = 2      # releases kept in the cache, the installed one included
```

`source` may be plain `http://` for a test server: the signature decides
what is installed, not the transport. `keys_dir` is used only by the
backend's check; the root helper below always reads the fixed
`/usr/share/carnine/update-keys`, since `config.d` is writable by `carnine`.

**Flow:**

1. **Check:** once, 60 s after the backend started (time for WLAN or the
   phone's hotspot), and on `CheckForUpdate`. It asks GitHub's API for the
   newest release (no token; GitHub allows 60 requests an hour, so never
   more often). Only a plain `X.Y.Z` that is newer than the running backend
   counts; an older or the same release is never offered. Without a network
   the state is "unavailable" with the reason "no network", quietly, not as
   an error in the log. A certificate that looks expired or not yet
   valid is reported as "clock wrong" (see "Clock without network").
2. **Download** (`DownloadUpdate`): into
   `/var/cache/carnine/update/<version>.partial/`, then the signature check:
   `SHA256SUMS.minisig` must be valid for the main or the emergency key, its
   trusted comment must be `carnine2 <version>` of this very release, and
   every package must match its line. Only then the folder becomes
   `<version>/`, so a folder named like a version is always complete.
   Progress comes about every 256 KiB. After a download the cache keeps the
   installed release and the newest others up to `keep_versions` and
   removes the rest and any unfinished download.
3. **Install** (`InstallUpdate`): refused while the GPS receiver reports a
   valid fix faster than 1.5 m/s (the trade fair tour does not count; without
   a fix it is allowed, the UI is to ask first, #20). The backend puts the
   power supply into service mode, so its watchdog does not cut the Pi while
   the backend is replaced, and starts `carnine-update@<version>.service`.
   That unit runs `carnine-backend update-install <version>` as root. It
   copies list, signature and packages into its own folder
   `/var/lib/carnine-update/staging/`, checks the **copies** again and runs
   `apt-get install --allow-downgrades -o Dpkg::Options::=--force-confold`
   on them (local changes to configuration files stay; missing dependencies
   may come from the network). Then it restarts `carnine-frontend.service`,
   which its package does not do itself. Progress and result go to
   `/var/lib/carnine-update/status.json`; the new backend reads it after its
   restart, reports "installed" or "failed" (with the end of apt's output)
   and leaves service mode. An install that reports nothing for 30 minutes
   counts as failed. On ignition off the backend waits up to 11 s for a
   running install to finish and only then shuts down (the power supply cuts
   the power hard 15 s after ignition off, also in service mode). The
   install takes about 10 s (measured 2026-12-01 on carnine-pc). One that takes longer is cut off, and dpkg can
   stay half done; the next start does not repair that by itself, it needs
   `sudo dpkg --configure -a` by hand (known limit).
4. **Going back:** `InstallUpdate` with a version from `cached_versions`
   installs an older release from the cache, checked the same way. GitHub is
   never asked for an older one.
   An image of a signed release brings that release in its cache, so a
   device can go back to it before its first update: the image build gets
   the downloaded release (`-t update_release:<folder>`), stops unless it is
   exactly the release the image was built from (same version, same package
   files), copies the listed files to `/var/cache/carnine/update/X.Y.Z/` and
   checks the signature there with `carnine-backend update-verify X.Y.Z`
   ([resources/debos/README.md](../resources/debos/README.md)). Test images
   and images without that option start with an empty cache.

**Rights:** the backend runs as `carnine` and may not run apt. The polkit
rule `/usr/share/polkit-1/rules.d/60-carnine-update.rules` allows it exactly
one thing: `start` of `carnine-update@X.Y.Z.service` with a plain version.
systemd makes `/var/cache/carnine` for the backend (`CacheDirectory=` in its
unit).

**Keys:** the backend package installs the two public minisign keys:
`carnine-main.pub` (key ID 90BC623BFA2899BB, signs every release) and
`carnine-emergency.pub` (5724A787B9B67B0D, only when the main key is lost or
leaked). The secret keys are only with Michael, never in the repository, an
issue or a release.

**Try it by hand:** `media_grpc_client` (backend examples) has
`update-status`, `update-stream`, `update-check`, `update-download` and
`update-install [version]`.

**While installing** the backend restarts (music that plays stops and comes
back paused) and so does the frontend. Since #349 (0.25.0) the backend's
stop ends cleanly; before, the voice thread could crash with SIGSEGV while
it stopped, which left a crash in the journal although the install went
through.

**Verified** on carnine-pc (2026-12-01, test keys and a test server on the
Pi): check, download and install of two test releases, back to the first
from the cache (9–11 s each in the root helper); service mode on during the
install and off afterwards; a package changed in the cache refused by the
backend and by the root helper; polkit refused everything for `carnine`
except `start carnine-update@X.Y.Z`. Ignition off during an install: the
backend waited 3.8 s for it, then shut down; after the restart the install
was "installed" and `dpkg --audit` empty.

#### Operating System
- **OS**: Debian trixie (arm64) with the Raspberry Pi kernel and firmware from
  archive.raspberrypi.com, built as an SD-card image with debos
  (`resources/debos/raspbian.yaml`, see 3.1)
  • `systemd` for service management, `systemd-networkd` for the network
    (DHCP on every wired and wireless interface). Wi-Fi is off by default;
    since the release after 0.9.5 `sudo carnine-wlan` unblocks it, scans,
    and stores the network for `wpa_supplicant@wlan0`
    (`/etc/wpa_supplicant/wpa_supplicant-wlan0.conf`, root only); `--off` and
    `--on` switch it off and back on across reboots.
    **Band** (since 0.23.0, #227): the scan list shows the
    band each network was seen on (2,4 / 5 / 2,4+5 GHz), `--status` also the
    frequency. `--band 5` stores the network with a `freq_list` of every
    5 GHz channel (36–177; wpa_supplicant drops what the country or the
    adapter does not allow); `--band any` stores it as before. Without the
    option the default comes from `BAND=` in `/etc/carnine/wlan.conf` (only
    that line is read, the file is not sourced), else `any`. The band is
    fixed when a network is stored; to change it, set the network up again.
    With `BAND=5`, a network seen only on 2.4 GHz is refused before the
    password question, with the hint to set the phone's hotspot to 5 GHz;
    nothing is stored. Since #230 this holds for a name typed in or given
    with `--ssid` too: with `BAND=5` the script scans first; a network not
    seen at all is stored as a hidden network for 5 GHz, with a line saying
    so. The scan no longer waits a fixed 4 s: it reads the results every
    second until they are stable, scans once more and stops after 15 s at
    the latest (`CARNINE_SCAN_STEP`/`CARNINE_SCAN_MAX`; 4 s was too short
    for the USB stick right after wpa_supplicant started).
    Why: in the car the phone's hotspot runs on 5 GHz, away from Bluetooth,
    which shares 2.4 GHz (music from the phone, #225). On 2026-11-23 the
    USB stick RTL8822BU moved no traffic on two 2.4 GHz home networks, but
    the Pi's built-in WLAN failed there too, so it was probably those
    networks. On the phone's hotspot at 2.4 GHz (2026-11-27, jeep-pi, stick
    on the powered hub, channel 6) it uploaded at 28 Mbit/s, the limit of
    the mobile network; on 5 GHz it downloaded at 77–93 Mbit/s.
    *Tested* (jeep-pi, 2026-11-23, #227 at 4b626f0, stick on the powered
    hub, `--interface wlan1 --band 5`): the phone's hotspot on 2.4 GHz was
    refused with the hint, no password asked, nothing stored; on 5 GHz it
    connected on channel 149 (`freq=5745`). The changes of #230 are covered
    by the script's tests, not tested on the device again.
    The image does **not** ship `BAND=5` yet; that comes with the stick in
    #225. `--interface <name>` picks a WLAN device other than the first
    `wl*` one, e.g. a USB stick next to the built-in WLAN; the files and the
    service then carry that name (`wpa_supplicant-<name>.conf`,
    `wpa_supplicant@<name>`)
  • **Updates.** The image build pulls Debian trixie fresh, adds the
    Raspberry Pi archive, `trixie-security` and `trixie-updates`, and runs
    `apt-get dist-upgrade`, so every Debian and Raspberry Pi package is at the
    state of the build day. The Carnine packages (`carnine-backend`,
    `carnine-frontend`, `carnine-valhalla`, `carnine-voice`) come in as files
    and are exactly as old as those files; check the Valhalla and voice
    packages before building an image. The device itself does not update
    anything on its own (no `unattended-upgrades`); `sudo apt full-upgrade`
    by hand brings it up to date.
  • **Bootloader** (Pi 4 EEPROM, images from 0.18.0): the image
    contains `rpi-eeprom` (e1c0118). Its `rpi-eeprom-update.service` runs
    `rpi-eeprom-update -s -a` at every boot, channel `default`, and flashes
    **only** when the bootloader is older than the package's
    `BOOTLOADER_AUTO_UPDATE_MIN_VERSION` (2025-05-08 in October 2026).
    Raspberry Pi raises that minimum only for important fixes that affect
    most users, such as a security hole; the new bootloader is staged at one
    boot and written at the next. Newer releases without that step stay a
    manual job: `sudo rpi-eeprom-update` shows the installed and the
    available version (also `vcgencmd bootloader_version`),
    `sudo rpi-eeprom-update -a` and a reboot install it. `rpi-eeprom-update`
    ends by suggesting `sudo raspi-config`; the image has no `raspi-config`,
    `-a` is the way. On carnine-pc with the 0.18.0 image (2026-10-14) the
    service logged „Skipping automatic bootloader upgrade. current … >= min …“
    and staged nothing (bootloader 2026-05-17, 2026-09-23 available by
    hand). New bootloader files
    only arrive with a new image or `apt full-upgrade`. The package adds 28
    packages, about 78 MB.

#### Runtime Dependencies (on Pi)
The Debian packages pull in everything they need; the image installs them:
- **Backend** (`src/backend/Cargo.toml`, `[package.metadata.deb]`):
  `ffmpeg`, `libasound2t64`, `alsa-utils`, `udisks2`
- **Frontend** (`src/frontend/debian/control`): `libdrm2`, `libgbm1`,
  `libegl1`, `libgles2`, `libinput10`, `libxkbcommon0`, `libudev1`,
  `libsystemd0`, `libseat1`, `libdisplay-info2`, `seatd`, `libatomic1`,
  `fontconfig`, `fonts-liberation`, `libjpeg62-turbo`, `libglib2.0-0t64`
  (since #269, for the GObject layer of MapLibre Native). The frontend unit
  wants `seatd.service`; `drm-kms-egl` hangs silently on `libseat` without it
- **Map and routing**: `carnine-valhalla.deb` (`resources/valhalla/`)

### Workstation (x86_64 Linux)

#### Build Dependencies (Workstation Only)

**Rust Backend Cross‑Compilation**
- Rust toolchain with `aarch64-unknown-linux-gnu` target (installed via `rustup`)
- `cargo-deb` (`cargo install cargo-deb`)
- `cargo-about` (`cargo install cargo-about --locked --features cli`);
  `build_pi.sh` stops without it
- Cross linker `aarch64-linux-gnu-gcc` (`gcc-aarch64-linux-gnu`)
- An arm64 sysroot with the ALSA development files at
  `build/sysroots/carnine-pi-arm64` (override `CARNINE_ARM64_SYSROOT`);
  `build_pi.sh` stops if `alsa.pc` is missing there
- `protobuf-compiler` 3.20+
- Standard build tools (gcc, make, pkg‑config), `rsync`, `dpkg-deb`

**Flutter Frontend Cross‑Compilation**
- [`emb_cli`](https://github.com/toyota-connected/emb_cli) **0.8.0** from
  pub.dev, the version release builds use since v0.24.0 (#222; up to
  v0.23.0 it was 0.4.1):

  ```
  dart install emb_cli 0.8.0
  emb --version          # 0.8.0
  ```

  Compared with 0.4.1 the frontend renders the same (frame timings on
  jeep-pi unchanged, 2026-11-27), and the package is about 3 MB smaller:
  0.8.0 no longer puts the JIT snapshots (`vm_snapshot_data`,
  `isolate_snapshot_data`), which a release build does not use, into the
  bundle. The build log now notes `build.app_path is deprecated` from the
  ivi-homescreen manifest; harmless, because `build_pi.sh` passes `--app`.
  Going back: `dart install emb_cli 0.4.1`, the old `emb.lock` and
  `emb.lock.mcp`, and the boards synced for 0.4.1.

  Older releases do not work: 0.3.6 and 0.3.7 reject the code assets emb
  stages itself (`libsqlite3.so`,
  [emb_cli#255](https://github.com/toyota-connected/emb_cli/issues/255)),
  and 0.4.0 finds no board files with its default source
  ([emb_cli#261](https://github.com/toyota-connected/emb_cli/issues/261)).
  After a change of the emb version sync the boards as 3.3 describes; if the
  build then reports a lock drift, build once with `CARNINE_EMB_UPDATE_LOCK=1`
  (see 3.3).

  It worked if the build finishes and the bundle's `lib/` holds
  `libapp.so`, `libflutter_engine.so`, `libihs_shared.so.1`,
  `libsqlite3.so` (ARM aarch64) and `libvideo_grabber_view.so`; with the
  MapLibre map also `libmaplibre_view.so`, `libmaplibre-native-c.so` and
  `libmaplibre-native-ffi-gobject-0.so.0`, and the bundle has `glyphs/`
  (see 3.3).
- An emb workspace with the Flutter SDK emb pins and an
  [ivi-homescreen](https://github.com/toyota-connected/ivi-homescreen) checkout
  (see 3.3); the Flutter SDK on `PATH` is not used for Pi builds (ADR-020)
- `protoc-gen-dart` for the Dart gRPC code (`dart pub global activate protoc_plugin`)
- Standard build tools

#### System Packages (apt) on Workstation

```bash
sudo apt-get update && sudo apt-get install -y \
  build-essential \
  pkg-config \
  gcc-aarch64-linux-gnu \
  protobuf-compiler \
  rsync \
  git \
  curl
```

#### Development & Debugging Tools
- **SSH client** (for deploying binaries to Pi)
- **gdb‑multiarch** or **lldb** (remote debugging on Pi)
- **IDE with Rust/Dart support**:
  - VS Code + Rust Analyzer + Dart extensions
  - JetBrains IntelliJ / CLion / Android Studio
- **Remote debugging setup**: IDE extensions for remote debugging over SSH

---

## 7.3 Installation Steps

### 3.1 Operating System Setup

The device runs a complete SD-card image, built with debos from
`resources/debos/raspbian.yaml` (Debian trixie plus the Raspberry Pi archive).
It already contains the Carnine packages, the `carnine` user, the runtime
directories and the configuration; there is no manual OS setup with
`raspi-config`. `resources/debos/README.md` describes the build (podman with
`godebos/debos`) and its switches:

- `-t display:waveshare-1024x600`: Waveshare panel with its EDID (docs/22);
  default `auto`
- `-t audio_output:jack`: headphone jack as card 0 instead of HDMI (see
  [Audio output](#audio-output))
- `-t audio_output:hdmi-ac3`: HDMI0 as card 0, four channels as AC-3 for a
  5.1 decoder in front of the panel (see
  [Four speakers over AC-3](#four-speakers-over-ac-3-hdmi-ac3))
- `-t power_supply:auprv1`: car power supply with `gpio-poweroff` (docs/23)
- `-t allow_mcp:yes`: lets a frontend built with MCP (version ending in
  `+mcp`) into the image, only for a test device; without it the build stops
  right after installing such a frontend (see MCP under
  [3.3](#33-build-frontend-flutter-via-emb_cli--ivi-homescreen))
- `-t target_hostname:<name>`, `-t "ssh_public_key:…"`; on the device the
  name changes with `sudo carnine-rename <name>` (since the release after
  0.9.5)
- `-t rootpassword:<password>`: password of the user `pi`, default
  `raspberry`. SSH accepts it; since the release after 0.9.5 every
  interactive login warns while it is still the default
  (`carnine-password-check`, `/etc/profile.d/carnine-password.sh`). Changing
  it and the hostname on the device: `docs/bedienung/nach-der-installation.md`

**Faster builds (since #186).** Two things speed up the apt downloads of the
build, and neither is left in the image:

- **apt cache, optional.** Set `CARNINE_APT_CACHE` on the build machine to
  an apt-cacher-ng, for example `CARNINE_APT_CACHE=http://aptcache:3142` in
  the home network. `resources/debos/apt-cache-arg.sh` then adds
  `-e http_proxy:http://<ip>:<port>` to the podman call, but only when the
  cache answers within 3 s; it resolves the name on the build machine,
  because the build VM may not know local names. Without the variable, or
  when the cache is silent, the build fetches from the mirrors as before.
  The cache is meant for image builds only, not for the devices.
- **No apt pipelining while building.** `raspbian.yaml` sets
  `Acquire::http::Pipeline-Depth "0"` in
  `/etc/apt/apt.conf.d/99carnine-build-no-pipelining` before the first apt
  run and removes the file before the package list for the SBOM is taken.
  With pipelining, every apt run stalled about 30 s on a package from
  archive.raspberrypi.com.

Measured on 2026-11-16 (hdmi image, same machine, v0.20.1 tree): 1272 s before,
1119 s without pipelining (−12 %), 1064 s with the cache as well (−16 %);
all three images had the same 513 packages in the same versions. The script
is tested by `resources/debos/tests/apt-cache-arg-test.sh` in the
image-scripts CI job.

The result is `raspbian.img.gz` with the block map `raspbian.img.bmap` and
the build log below `build-logs/`. Write it to the card with `bmaptool copy`,
or from Windows with an imaging tool, after checking which card is selected.

CAN is not set up in the image yet: there is no CAN code in the backend, and
the adapter depends on the vehicle.

### 3.2 Build Backend (Rust)

`./build_pi.sh` builds the backend together with the frontend on the
workstation. For the backend it

1. checks the arm64 sysroot (`CARNINE_ARM64_SYSROOT`, default
   `build/sysroots/carnine-pi-arm64`),
2. cross-compiles with `aarch64-linux-gnu-gcc` as linker and `PKG_CONFIG_*`
   pointing into the sysroot, with `CARNINE_VERSION` and `CARNINE_BUILD_ID`
   from `VERSION` and the commit,
3. writes the licence texts of every crate in the binary with
   `cargo about` (`src/backend/about.toml`, `about.hbs`) into
   `target/third-party-licenses.txt`; a crate under a licence that
   `about.toml` does not accept stops the build,
4. packages that binary with `cargo deb --no-build --target
   aarch64-unknown-linux-gnu` and stages the result as
   `resources/debos/carnine-backend.deb`; the licence texts go to
   `/usr/share/doc/carnine-backend/third-party-licenses.txt`.

With `cargo-auditable` installed (`cargo install cargo-auditable --locked`)
step 2 runs `cargo auditable build`, so the binary carries its dependency
list; `--no-build` keeps cargo-deb from building it again without that list. After the build,
`build_pi.sh` writes an SBOM (CycloneDX and SPDX) and a grype CVE report next
to each package in `resources/debos/` (`<package>.cdx.json`, `.spdx.json`,
`.grype.txt`, #41): the backend's from the unpacked package, the frontend's
from the `pubspec.lock` it was built with. ivi-homescreen gets its own files
next to them (`carnine-frontend-ivi-homescreen.cdx.json`, `.openvex.json`,
`.grype.txt`): it vendors its C++ libraries as git submodules without package
metadata, which syft cannot see, so `resources/tools/sbom/gen_sbom.py` reads
the pinned submodules from the checkout in the emb workspace and writes them
as CycloneDX, with a CPE for the ones NVD lists (rapidjson, fmt), plus an
OpenVEX document that grype reads with `--vex`. A VEX entry marks a CVE
`not_affected` only if the build checks that the fixing commit is an ancestor
of the pinned submodule (CVE-2024-38517 in rapidjson, fixed by 8269bc2b). If
that check fails (the pin moved, or the submodule lacks the history), the
script stops and `build_pi.sh` warns, writes no ivi-homescreen report and
builds on. A CVE without an upstream fix to check, such as CVE-2024-39684,
stays in the report. The script follows ivi-homescreen #746, which our pin
predates. Not covered is the Flutter engine. Accepted findings are listed with
their reason in `.grype.yaml`. These are reports only; a finding never stops
the build. Without `cargo-auditable`, `syft` or `grype` the build goes on with
a warning (`CARNINE_SYFT`/`CARNINE_GRYPE` name other binaries). The image gets
its own report: the recipe keeps the package list in
`<image>.<audio_output>.sbom-input/` (one folder per variant, `.auprv1`
added with the power supply), and `resources/debos/image-sbom.sh` turns it into an
SBOM and a report on the host (`resources/debos/README.md`).

**Licences (#123).** Each of our packages carries the licences of what it
ships, under `/usr/share/doc/<package>/`: the backend the crate licences
above; the frontend a `copyright` that names its parts and points to
`opt/carnine/frontend/data/flutter_assets/NOTICES.Z` (Flutter collects the
licences of the engine and every Dart package there), plus
`ivi-homescreen-licenses.txt`, which `gen_sbom.py --licenses-output` writes
from a fixed list of files per submodule (a delivered submodule without an
entry, or a missing file, stops the build); Valhalla a `copyright` for
Valhalla 3.9.0, prime_server 0.13.1 and the third_party parts compiled in.
The image recipe adds `/usr/share/doc/carnine/SOURCE-OFFER.txt`
(from `resources/debos/source-offer.txt`, with the version filled in): where
the sources are, and a written offer of the GPL and LGPL sources for three
years on request to software@carnine.de. Next to it,
`source-packages.txt` lists every source package of the image with its
version, read from the image's dpkg database after the last install.

The backend hands these texts to the user interface:
`SystemService.GetLicenses` reads a fixed list below `/usr/share/doc`
(`src/backend/src/licenses.rs`) in this order: source offer, backend
`copyright`, Rust crates, frontend `copyright`, ivi-homescreen, MapLibre
(`maplibre-licenses.txt`, see 3.3; #312), Valhalla, voice. A file that is
not installed is left out (in the WSL the list may be empty), one above
4 MB or unreadable is left out with a warning. Titles are German. `media_grpc_client <endpoint> licenses [full]` lists them (with
`full` the texts too). The frontend shows them under Settings → System →
**Lizenzen** (#123 point 4, 0.24.0), followed by its own Flutter and Dart
licences, which it always has; known titles are translated, the texts stay
as they are. User manual: [Optionen, Lizenzen](bedienung/optionen.md#lizenzen).

Every package carries `DEBIAN/md5sums` (`resources/tools/deb/md5sums.sh`;
the backend is repacked after `cargo deb`, which writes none; conffiles stay
out), so `dpkg -V <package>` on a device shows a changed file.

`./deploy_pi.sh` installs the staged packages on a device, and the debos
recipe takes them into a new image.

### 3.3 Build Frontend (Flutter via emb_cli / ivi-homescreen)

The frontend runs under ivi-homescreen with the `drm-kms-egl` backend and is
cross-built with `emb_cli` (ADR-020). `build_pi.sh` does all of the following;
the steps are listed for provisioning a new build host.

1. **Provision the emb workspace** (once per host, default
   `~/develop/emb-workspace`, override with `CARNINE_EMB_WORKSPACE`):

   ```bash
   W=~/develop/emb-workspace
   mkdir -p $W/app
   git clone --recursive https://github.com/toyota-connected/ivi-homescreen.git $W/app/ivi-homescreen
   emb flutter -w $W --flutter-version 3.47.5
   emb boards sync
   cd $W/app/ivi-homescreen
   git switch -c carnine 92c2353a
   emb cross . --target rpi4-trixie --backend drm-kms-egl -D DISABLE_PLUGINS=ON --fetch-only -w $W
   ```

   The checkout is pinned to 92c2353a on `v3.0`, without local patches. The
   display froze for good under load on 2026-09-26 (panning the Germany map;
   the app kept running, a VT switch thawed it): page-flip state was published
   after a nonblocking commit (ivi-homescreen #649). Upstream fixed it in #652,
   #654, #655 and #658 and added #659, which recovers a display whose flip
   event got lost. Both Pis ran 522e1d4b (#658, before #659) for about four
   hours on 2026-09-27 under synthetic pan/zoom without a freeze. A pin older
   than 15ab00f3 brings the freeze back.

   `emb boards sync` fetches the boards from emb's default source
   `emb-public`, matching the emb version (`emb boards list` shows
   `installed (emb-public)` with `rpi4-trixie`). A host that still carries the
   workaround for emb 0.4.0
   ([emb_cli#261](https://github.com/toyota-connected/emb_cli/issues/261)), a
   source `emb-boards` in `~/.config/emb/boards.yaml`, drops it with
   `emb boards remove emb-boards` and runs `emb boards sync` again; emb then
   restores `emb-public` by itself.

   The fetch downloads the Arm GNU toolchain and a RaspiOS trixie sysroot
   (several GB, cached under `~/.cache/emb`). The build also compiles a
   host-native `wayland-cxx-scanner` and needs `sudo apt install libpugixml-dev`
   on the workstation.

   After a change of the emb version, the first build can stop with
   `emb.lock drift … re-run with --update-lock` (0.4.0 to 0.4.1 did not;
   for 0.8.0 the locks of a trial build were taken over; they differ
   from the old ones only in `emb_version`, and normal builds (customer
   and MCP) then ran without drift). Then build once with
   `CARNINE_EMB_UPDATE_LOCK=1 ./build_pi.sh`: it adds `--update-lock` to its
   own emb call, so the lock matches exactly that call. Then build normally.
   The `--fetch-only` command above with `--update-lock` is not enough; it
   lacks `--app` and the other build options, and the next build reports the
   drift again.

2. **Build** with `./build_pi.sh`. It copies `src/frontend` to
   `build/emb-app/carnine_frontend` (emb writes into the app directory),
   stamps the version there, and runs
   `emb cross . --target rpi4-trixie --build --backend drm-kms-egl --app <copy> --mode release -D DISABLE_PLUGINS=ON`.
   Never judge performance from a debug build: `executor_lib` and other
   isolate pools fall back to the main isolate in debug.

   **MCP, for trade-fair and test devices only:** MCP is ivi-homescreen's
   local control socket, through which tests read the widget tree and tap
   or type on the interface. `CARNINE_FRONTEND_MCP=1 ./build_pi.sh` builds
   it in (`-D BUILD_ACCESSIBILITY=ON -D BUILD_MCP=ON` besides
   `DISABLE_PLUGINS`) and marks the frontend version with `+mcp`, for
   example `0.19.1+git20261017062742.7255dd5cdd14+mcp`, so `dpkg -l` and the version line
   under Settings → System show what is installed. The default `0` leaves it
   out: **customer packages never carry MCP.**
   - `emb.lock` pins the build inputs, the defines among them. The MCP build
     therefore keeps its own lock, `emb.lock.mcp` next to it (pinned on its
     first run), and puts the customer lock back afterwards, also when the
     build fails; switching between the two builds causes no lock drift.
   - After the build, `build_pi.sh` checks that the MCP server is in
     `lib/libihs_shared.so.1` exactly when it was asked for (marker: the
     protocol's method name `tools/call`), and stops otherwise.
   - The image build checks it too (since 3e226a0): `build_pi.sh` leaves its
     package in `resources/debos/carnine-frontend.deb`, whichever build came
     last. Right after the frontend is installed, `carnine-package-check.sh`
     reads its version from the image's dpkg status and stops the build on
     `+mcp` or a missing frontend; the fix is to build the frontend again
     without `CARNINE_FRONTEND_MCP`. `-t allow_mcp:yes` (exactly `yes`) lets
     an MCP frontend through, for an image meant for a test device.
   - Built in, MCP is still off until the frontend starts with
     `--enable-mcp`. The socket is then
     `$XDG_RUNTIME_DIR/ivi-homescreen/mcp.sock` (on the Pi
     `/run/user/1000/…`, owner `pi`, mode 0600), local only, not reachable
     over the network. jeep-pi has the flag in its own frontend unit and
     has run an MCP build since 2026-10-17 (7255dd5); carnine-pc runs the
     customer build without it. Without `BUILD_MCP` the flag does nothing
     but still logs `MCP Surface: … true`.

   **MapLibre map** (#269, merge 833b004): `local_map` 0.13 can draw the map
   with MapLibre Native through the platform view of the package
   `ihs_maplibre_view` (v0.1.0). Like `video_grabber`, emb leaves that
   plugin out of the bundle, so `build_pi.sh` stages it with
   `src/frontend/maplibre/stage-maplibre.sh`, **only when the frontend's
   dependencies contain `ihs_maplibre_view`**; otherwise it builds as before
   and removes MapLibre files left in the bundle by an earlier build.
   - The script builds the plugin from a copy of the package (the pub cache
     stays untouched) against the same shell build as the bundle, with the
     emb toolchain for arm64.
   - The plugin's own `tools/fetch_maplibre.sh` fetches the pinned MapLibre
     Native libraries (SHA-256 checked); all three go into the bundle's
     `lib/`.
   - The glyphs for the map labels: only `Open Sans Regular` from
     openmaptiles/fonts v2.0 (SHA-256 pinned, 256 ranges, 0.4 MB, Apache
     2.0), into the bundle's `glyphs/`. Downloads are kept in
     `build/maplibre-pi` and reused.
   - The licence texts of everything it adds go into the package as
     `/usr/share/doc/carnine-frontend/maplibre-licenses.txt`.
   - `build_pi.sh` stops when `libmaplibre_view.so` is missing or not arm64,
     or when the package lacks the libraries or the glyphs. The log is
     `pi-<time>-maplibre.log`.

3. **Install** the resulting `resources/debos/carnine-frontend.deb` with
   `./deploy_pi.sh`. The package installs the bundle to
   `/opt/carnine/frontend`; `/usr/bin/carnine-frontend` starts
   `homescreen -b /opt/carnine/frontend -f -c` (`-c`: touch only, no
   pointer). `CARNINE_HOMESCREEN_ARGS` in a systemd drop-in adds further
   embedder flags without a rebuild, for example `-d --drm-pipeline-depth 2`.
   When the bundle has `glyphs/`, the start script exports
   `CARNINE_MAP_GLYPHS=file:///opt/carnine/frontend/glyphs/{fontstack}/{range}.pbf`
   unless a drop-in already sets it. Which renderer draws the map is
   `CARNINE_MAP_RENDERER` (frontend since #270, `local_map` 0.13.1 since
   #278): `flutterMap` (the default), `maplibre` or `auto`,
   case-insensitive; any other value keeps flutter_map. With `maplibre` or
   `auto`, `local_map` falls back to flutter_map by itself where the
   MapLibre view cannot run, and logs why, for both values:
   - When the MapLibre libraries are missing, once:
     `[local_map] MapLibre requested (<value>) but libmaplibre_view.so could
     not be loaded, using flutter_map`. The plugin adds
     `Failed to load dynamic library …` (with 0.13.0 that line was the only
     hint).
   - When the view fails only while being created (a shell without platform
     views, a style that does not load):
     `[local_map] MapLibre failed, falling back to flutter_map: <reason>`.

   With 0.13.1 the vehicle glides with the camera to the next fix, as with
   flutter_map, instead of jumping ahead of its place, and following does
   not pull the camera away while a finger is on the map.

   Until the switch in the settings exists (#261), a drop-in sets it:

   ```ini
   # /etc/systemd/system/carnine-frontend.service.d/maplibre.conf
   [Service]
   Environment=CARNINE_MAP_RENDERER=maplibre
   ```

   Without the setting nothing changes; to switch back, remove the drop-in
   (or rename it), run `systemctl daemon-reload` and restart the frontend.

   Tested on jeep-pi (Pi 4) on 2026-12-02 with the frontend of c3260f3,
   besides the WSL (3.4):
   - Labels from the bundled glyphs, route, arrow, follow mode and
     heading-up, attribution: as with flutter_map.
   - 15 rounds map → media → camera (the camera is a second platform view):
     same process, no crash, the map is back at once. Memory over these
     rounds +25 MB with MapLibre, +53 MB with flutter_map.
   - One hour map ↔ media (442 rounds): memory flat between 236 and 248 MB,
     open files constant. The rise in the first ~50 changes is caches
     filling up, not a leak.
   - Without the libraries the frontend falls back to flutter_map and keeps
     drawing; with no drop-in it stays on flutter_map as before.

   Since then jeep-pi runs with MapLibre in daily use.

4. **Stop it by hand** with `pkill -x homescreen`. `pkill -f homescreen`
   also matches the SSH command line that runs it.

### 3.4 Run Locally in WSL2 (ivi-homescreen on WSLg)

`./run_wsl.sh` runs backend and frontend on the workstation, with the frontend
under ivi-homescreen as on the Pi rather than in the GTK runner of
`flutter run -d linux`. It uses the same emb workspace as 3.3 but builds
natively for x86_64 with the `wayland-egl` backend, which WSLg's compositor
provides. The Arm toolchain and sysroot are not needed for this.

```bash
./run_wsl.sh             # build what changed, then start both
./run_wsl.sh --no-build  # start the last build again
```

The window opens at 1024x600, the panel's size. Closing it or Ctrl+C in the
terminal stops the frontend, the backend and the Valhalla tunnel together.

What the script does:

1. Generates the protobuf stubs, copies `src/frontend` to
   `build/emb-app-local/carnine_frontend` and runs
   `emb cross . --build --backend wayland-egl --app <copy> --mode debug -D DISABLE_PLUGINS=ON`
   in the ivi-homescreen checkout. Without `--target`, emb builds for the host.
   The first build takes about a minute. When the frontend's dependencies
   contain `ihs_maplibre_view` (the MapLibre map, see 3.3), the shell is
   built with `-D BUILD_COMPOSITOR=ON` as well, because WSLg shows platform
   views only that way, and `stage-maplibre.sh` puts the x64 plugin,
   libraries and glyphs into the bundle (downloads in `build/maplibre-wsl`).
2. Builds the backend with `cargo build` and writes a configuration to
   `build/wsl-dev/config.toml`. The script regenerates it on every start, so
   change the script instead of the file. The database, covers, logs and
   socket all live in `build/wsl-dev/`. The media folder gets the repository
   test MP3 if it is empty.
3. Starts the backend with that configuration. It drops `CARNINE_SOCKET_PATH`
   and `CARNINE_TCP_ADDRESS` from the environment first, because a dev shell
   that exports them would otherwise take precedence over the configuration.
4. Tunnels the Pi's Valhalla to `127.0.0.1:8002`, because there is no local
   routing service. Without the Pi, the map still renders but shows no route.
5. Starts `homescreen -b <bundle> -w 1024 --height 600` with
   `CARNINE_EMBEDDED=1`, the socket from step 2, the map tiles and
   `CARNINE_MAP_GLYPHS` pointing to the bundle's `glyphs/`.

Overrides, each an environment variable:

| Variable | Default | Purpose |
|---|---|---|
| `CARNINE_EMB_WORKSPACE` | `~/develop/emb-workspace` | emb workspace from 3.3 |
| `CARNINE_FRONTEND_BUILD_MODE` | `debug` | `debug`, `profile` or `release` |
| `CARNINE_MAPS_DIR` | `~/develop/carnine-maps` | Folder with `hessen.mbtiles` and `germany_names.db` |
| `CARNINE_MAP_TILES`, `CARNINE_NAMES_DATABASE` | from `CARNINE_MAPS_DIR` | Individual map files |
| `CARNINE_REPLAY_FILE` | the tour shipped with the resolved `local_map` revision | NMEA replay for the own position |
| `CARNINE_WSL_MEDIA` | `build/wsl-dev/media` | Music folder; for example `/mnt/c/Users/<user>/Music` |
| `CARNINE_VALHALLA_TUNNEL` | `pi@192.168.2.51` | SSH target for the Valhalla tunnel; empty disables it |
| `CARNINE_WSL_SOCKET` | `build/wsl-dev/carnine.sock` | Backend socket; set it to a path on a Linux file system (for example `/tmp/carnine-wsl.sock`) when the repository lies on a Windows drive (`/mnt/c`, `/mnt/d`), which cannot hold a Unix socket. Without it the backend does not start there |
| `CARNINE_MAP_GLYPHS` | the bundle's `glyphs/` | Glyph URL for the MapLibre map, `{fontstack}` and `{range}` as placeholders |
| `CARNINE_MAP_RENDERER` | unset (flutter_map) | `maplibre` draws the map with MapLibre (see 3.3) |

Known differences from the Pi:

- WSLg has no GPU driver for EGL, so Mesa falls back to software rendering.
  The `libEGL warning` and `ZINK: failed to choose pdev` lines at startup are
  expected. Frame rates therefore say nothing about the Pi, and neither does a
  debug build (see 3.3).
- There is no UDisks2 in WSL, so the backend logs that the storage listener
  stopped and USB import cannot be tested here.
- Audio goes through cpal's default ALSA device, which WSLg routes to
  PulseAudio. The volume backend reports `pactl`.
- The frontend logs `NOTIFY_SOCKET is not set` because systemd does not start
  it here. This is harmless.

### 3.5 Run on a Linux Desktop (Debian 13, GTK window)

`./run_linux.sh` builds and runs CarNine on an x86_64 desktop with Debian 13
(trixie): the backend natively, the frontend as a normal GTK window of
1024x600 (window_manager keeps it at that size). It needs neither the emb
workspace nor ivi-homescreen nor root; nothing is installed and no service is
set up.

```bash
./run_linux.sh             # check the tools, build what changed, start both
./run_linux.sh --no-build  # start the last build again
./run_linux.sh --check     # only check the tools
```

Closing the window or Ctrl+C in the terminal stops the frontend and the
backend.

**What it needs once:**

```bash
sudo apt install build-essential clang cmake ninja-build pkg-config \
  libgtk-3-dev liblzma-dev libasound2-dev protobuf-compiler ffmpeg \
  alsa-utils pulseaudio-utils psmisc rsync git curl unzip xz-utils
curl -sSf https://sh.rustup.rs | sh              # Rust >= 1.88; trixie's 1.85 is too old
git clone -b 3.47.5 https://github.com/flutter/flutter.git ~/flutter
export PATH="$HOME/flutter/bin:$PATH"            # Dart >= 3.12.2
```

`--check` (and every build) names what is missing and prints the apt line
above when packages are missing.

Measured in a fresh `debian:trixie` (04.12.2026): rustup and cargo 0.8 GB,
Flutter 1.2 GB, pub cache 0.4 GB, backend `target/` 0.65 GB,
`build/linux-dev/` 0.2 GB, about 3.3 GB in the home directory together, plus
the apt packages and the map data. The map folder has to be writable: the
backend builds the place search's word index (`*_names.words.fst`) beside the
names database on the first start.

What the script does:

1. Builds the backend with `cargo build --release --jobs 2`
   (`CARNINE_BUILD_JOBS` changes the 2; few jobs spare the memory of small
   machines).
2. Copies `src/frontend` to `build/linux-dev/frontend`, adds the GTK runner
   there with `flutter create --platforms=linux` (only the first time; the
   repository has no `linux/` folder and gets none) and runs
   `flutter build linux --release`. The protobuf stubs in `lib/` are used as
   they are, so `protoc-gen-dart` is not needed.
3. Writes `build/linux-dev/config.toml` anew on every start: socket,
   database, covers, logs and volume state all in `build/linux-dev/`, voice
   output off, the demo controls of the "Controls" page. Own settings go into
   `build/linux-dev/config.d/*.toml`, which the script does not touch.
4. Starts the backend, waits for its socket and starts the frontend with
   `CARNINE_SOCKET_PATH`, `CARNINE_MAP_TILES` and `CARNINE_LOG_PATH`.

Overrides, each an environment variable:

| Variable | Default | Purpose |
|---|---|---|
| `CARNINE_MAPS_DIR` | `~/carnine-maps` | Folder with the map data |
| `CARNINE_MAP_TILES` | `map.mbtiles` in `CARNINE_MAPS_DIR`, else the first other `*.mbtiles` (never `contours.mbtiles`) | Map tiles; a name other than `map.mbtiles` becomes `map_region`. The frontend reads `contours.mbtiles` beside it by itself, so a whole unpacked map package can go into the folder |
| `CARNINE_NAMES_DATABASE` | first `*_names.db` in `CARNINE_MAPS_DIR` | Place search index |
| `CARNINE_MEDIA_DIR` | `~/Musik`, else `build/linux-dev/media` with the test MP3 | Music folder |
| `CARNINE_REPLAY_FILE` | `GPS-Adnan-Tour.txt` in `CARNINE_MAPS_DIR`, else the tour shipped with the resolved `local_map` revision | NMEA replay for the own position; without it there is none |
| `CARNINE_BUILD_JOBS` | `2` | Parallel compile jobs of the backend |

What is missing compared with the car:

- **Routing:** there is no Valhalla for x86_64 Debian, so the map shows no
  route and destination guidance does not start. The replay tour still moves
  the own position, but its line is not drawn: map-matching it needs Valhalla,
  so the backend logs `replay route failed … Valhalla unreachable` now and
  then, which is expected here.
- **MapLibre:** it is a platform view of ivi-homescreen; the map is
  flutter_map. Likewise the reversing camera.
- **Spoken announcements, GPS mouse, power supply, Bluetooth:** not
  configured.
- **Music library:** the script sets `rescan_on_start = true`, so the backend
  reads the music folder once in the background at every start (#286); the
  log says `media scan at start finished` with the number imported. It reads
  MP3, FLAC and Ogg files (`supported_formats` in the generated
  configuration). Music
  added while it runs needs "Rescan" on the media page. The image keeps
  `rescan_on_start = false`: in the car the library stays in the database and
  a USB import reads it in.
- **Volume:** the backend tries `amixer` on the `PCM` control first and falls
  back to `pactl`. A sound card whose mixer calls it differently is set with
  `mixer_control` in a drop-in (see [Audio output](#audio-output)).

**Log lines that are expected here** and need no action (#339):

| Where | Line | Why |
|---|---|---|
| backend | `replay route failed … Valhalla unreachable` (now and then) | no Valhalla on the desktop, see "Routing" above |
| backend, info | `voice not loaded; speech output is off` | the script turns speech off and installs no voice |
| backend, info | `voice thread not pinned: no such core here, it runs on any core` | `[voice] cpu` (default 3) is meant for the Pi 4; a PC with fewer cores runs the voice thread on any core |
| frontend, warning | `UI readiness reported to backend, but NOTIFY_SOCKET is not set` | the frontend runs without systemd, so there is nobody to tell it is ready |

Before 5f8207d (0.24.0 and older) the two voice lines were warnings
(`no speech output: the voice did not load …`, `voice thread not pinned …
Invalid argument`); they mean the same.

**Tested in CI:** the workflow `run_linux.sh (Debian 13)`
(`.github/workflows/run-linux.yml`) does what a new user does on a fresh
`debian:trixie`: `--check` on the bare system must fail and print the apt
line, then the script's own apt line, rustup and Flutter 3.47.5, `--check`
again, and `resources/tools/run-linux/run-linux-smoke.sh` under Xvfb. The
smoke test builds and starts (first frame of the frontend, start scan imports
the sample song), checks that a second start is refused, stops with Ctrl+C,
starts with `--no-build` and closes the frontend; after each stop nothing may
keep running. It runs without a map folder, so the map path of the script
(missing data only warns) is covered too. The workflow runs only when
`run_linux.sh`, the smoke test, the backend, the frontend or `VERSION`
change, because the two release builds make it the slowest job. The smoke
test also runs on a real desktop (it needs `DISPLAY`).

---

## 7.4 Backend Connectivity and Debugging

The installed backend's primary and only production transport is a Unix
domain socket at `/run/carnine/carnine.sock` (ADR-002), created on start by
systemd's `RuntimeDirectory=carnine` and owned by the `carnine` user with
mode `0600`. Frontend and backend run as the same user on the same machine,
so this needs no separate auth layer - only filesystem permissions - and,
unlike a TCP port, is not reachable over the network even by mistake. The
image recipe must not add a network-facing `tcp_address` to
`/etc/carnine/config.toml`.

`0600` is the default, not a hard-coded value: `server.socket_mode` (or the
`CARNINE_SOCKET_MODE` environment variable) accepts an octal mode, and modes
granting world access are rejected. Widening it to `0660` lets every member of
the `carnine` group reach the service — convenient on a test device where a
second login needs to run a gRPC client, and a deliberate weakening anywhere
else. The backend logs a warning at startup whenever the mode is not `0600`.
Both the socket and the `RuntimeDirectory=carnine` directory have to be
widened; the directory's `0700` alone already blocks a second account.

On the test device this is set through a systemd drop-in rather than
`/etc/carnine/config.toml`, because `deploy_pi.sh` overwrites that file from
the repository on every deployment:

```ini
# /etc/systemd/system/carnine-backend.service.d/testing-group-access.conf
[Service]
Environment=CARNINE_SOCKET_MODE=0660
RuntimeDirectoryMode=0750
```

plus `sudo usermod -aG carnine pi`. The generated image must not ship either.

Verify the service directly on the Pi:

```bash
sudo systemctl is-active carnine-backend.service
ls -l /run/carnine/carnine.sock
sudo -u carnine grpcurl -plaintext -import-path . -proto carnine.proto \
  -unix /run/carnine/carnine.sock carnine.MediaService/GetServiceVersion
```

(`grpcurl` supports Unix sockets via `-unix`; install it separately, it does
not ship with the image. The backend offers no gRPC reflection, so grpcurl
needs `src/proto/carnine.proto`, copied next to it. `GetServiceVersion`
exists on `MediaService`, `AudioService` and `NavigationService`.)

For debugging from a development machine against a Pi in the field, forward
the remote Unix socket to a local one over SSH instead of exposing the
backend on the network - OpenSSH (6.7+) forwards Unix sockets the same way
it forwards TCP ports:

```bash
ssh -N -L /tmp/carnine-debug.sock:/run/carnine/carnine.sock pi@<pi-ip>
```

In a second terminal, point any Unix-socket-aware gRPC client at the local
end of the tunnel, e.g.:

```bash
grpcurl -plaintext -import-path src/proto -proto carnine.proto \
  -unix /tmp/carnine-debug.sock carnine.MediaService/GetServiceVersion
```

### Local development (WSL2/desktop): TCP loopback fallback

`media_grpc_client` (`cargo run --example media_grpc_client`) only speaks
TCP, so local smoke-testing still needs the optional fallback transport from
ADR-002. Enable it for a `cargo run` session with:

```bash
CARNINE_SOCKET_PATH=/tmp/carnine-dev.sock \
CARNINE_TCP_ADDRESS=127.0.0.1:50051 \
cargo run
```

(`CARNINE_SOCKET_PATH` is also required in this setup: `/run/carnine` is
root-owned tmpfs and a plain dev user cannot create it, unlike the installed
service which gets it from `RuntimeDirectory=carnine`.) Then:

```bash
cargo run --example media_grpc_client -- http://127.0.0.1:50051 version
```

Use `127.0.0.1`, not `[::1]`, for this fallback: WSL2's localhost port
forwarding between Windows and the WSL2 VM has historically been unreliable
for IPv6-only loopback listeners, which is what caused the frontend's
original "not connected" symptom when both were mismatched. This TCP
fallback is also the path for a Flutter debug build running as a native
Windows process (VS Code's default "Windows" run target) against a backend
inside WSL2, since the two do not share a kernel/socket namespace and
Unix domain sockets cannot cross it - only Flutter runs from *within* WSL2
(e.g. `flutter run -d linux`) can use the Unix socket directly, matching the
production transport on the Pi.

Never enable `tcp_address` (or `CARNINE_TCP_ADDRESS`) in the versioned
configuration (`resources/config/carnine.toml`) or the generated image - it
must stay unset there, as a purely local, opt-in development convenience.

---

## 7.5 Network Exposure and Firewall Policy

Remote control must be reachable only from the local network (LAN). Public internet exposure is not allowed.

### Inbound Policy (default deny)
- Block all unsolicited inbound traffic from WAN interfaces.
- Allow only explicit LAN inbound rules required for operations.
- Prefer binding control endpoints to LAN interface addresses, not `0.0.0.0`.

### Example `nftables` baseline

```bash
sudo tee /etc/nftables.conf > /dev/null <<'EOF'
#!/usr/sbin/nft -f

flush ruleset

table inet filter {
   chain input {
      type filter hook input priority 0;
      policy drop;

      iif "lo" accept
      ct state established,related accept

      # Optional: SSH from LAN only
      ip saddr 192.168.0.0/16 tcp dport 22 accept

      # Optional: Remote control API from LAN only
      ip saddr 192.168.0.0/16 tcp dport 50051 accept

      # ICMP for diagnostics
      ip protocol icmp accept
      ip6 nexthdr ipv6-icmp accept
   }

   chain forward {
      type filter hook forward priority 0;
      policy drop;
   }

   chain output {
      type filter hook output priority 0;
      policy accept;
   }
}
EOF

sudo systemctl enable nftables
sudo systemctl restart nftables
```

### Operational Notes
- If remote control is not yet implemented, keep the remote control port closed.
- If remote control is enabled, require TLS and application-level authentication.
- Keep SSH disabled by default unless required for maintenance windows.
