# 07 Deployment View

## Overview

CarNine runs on one **Raspberry Pi 4** in the car. Everything it needs while
driving is on the device: user interface, backend, maps, routing and voice.
The network is optional and only used outbound.

```mermaid
flowchart LR
  subgraph PI["Raspberry Pi 4 (Debian trixie, arm64)"]
    FE["carnine-frontend.service<br/>Flutter under ivi-homescreen"]
    BE["carnine-backend.service<br/>Rust, gRPC"]
    VH["valhalla.service<br/>127.0.0.1:8002"]
    AC3["carnine-ac3.service<br/>(image variant hdmi-ac3)"]
    FE -- "gRPC, /run/carnine/carnine.sock" --> BE
    BE -- HTTP --> VH
    BE -. "4 ch via ALSA loopback" .-> AC3
  end
  BE --- HW["Display, sound, GPS, camera,<br/>IO board, power supply, CAN"]
  PH["Phone"] -- "Bluetooth A2DP/AVRCP" --> BE
  BE -. "MQTT, optional" .-> MQ["Broker in the car's LAN"]
  BE -. "HTTPS, on request" .-> GH["GitHub releases"]
  WS["Workstation<br/>build_pi.sh, deploy_pi.sh,<br/>deploy_maps.sh"] -. "SSH" .-> PI
```

| Node | What runs there | Described in |
|---|---|---|
| Raspberry Pi 4 | the image with the CarNine packages, the map data | 7.1, 7.2, 3.1 |
| Workstation (x86_64 Linux, WSL2 works) | cross builds, packaging, image build, deployment over SSH | 7.2 "Workstation", 3.2–3.5 |
| Phone | music over Bluetooth; its hotspot gives the device a network | [28](28-music-from-phone.md) |
| MQTT broker (optional) | switches of other devices, Home Assistant | [Switches over MQTT](#switches-over-mqtt) |
| GitHub | signed releases for the update on request | [Updates on request from GitHub releases](#updates-on-request-from-github-releases) |

New versions reach a device as Debian packages (`deploy_pi.sh`), as a new
SD-card image, or from 0.25.0 as a signed GitHub release that the device
installs on request ("Updates on request from GitHub releases" below, #148).
Measurements, history and longer background for the sections of this
chapter are collected in [29 – Deployment Notes](29-deployment-notes.md).

---

## 7.1 Hardware Environment

### Target Platform
- **Hardware**: Raspberry Pi 4 Model B, 4 GB or 8 GB RAM. It is the only
  board we release and test.
- **Boot medium**: a fast microSD card, 64 GB recommended (a slow 32 GB card
  held carnine-pc up), or an SSD in a USB 3 enclosure. Put the SSD
  **straight on a USB 3 port of the Pi**, not behind a hub: on jeep-pi the
  SSD dropped out repeatedly through the hub ([29](29-deployment-notes.md#ssd-behind-a-usb-hub)).
- **Storage for maps**: Hessen needs about 7.5 GB, DACH about 31 GB
  (["Where the map data comes from"](#where-the-map-data-comes-from)).
- **Other boards**: CarNine also runs on a BIGTREETECH Pi2 from the arm64
  packages on Armbian, set up by hand and not tested regularly: see
  [27 – BIGTREETECH Pi2](27-bigtreetech-pi2.md).

### Peripherals and Interfaces

All of them are optional; without one the backend runs on and reports the
part as unavailable (§8.2).

| Part | Interface on the Pi | Configured in | Details |
|---|---|---|---|
| Display Waveshare 7" HDMI (H), 1024 × 600 | HDMI0 (port next to USB-C), touch over USB | image switch `display`, EDID override | [22](22-waveshare-display-1024x600.md) |
| Sound | HDMI0, 3.5 mm jack, or 4 channels as AC-3 | image switch `audio_output`, `[audio]` | [Audio output](#audio-output) |
| GPS receiver (NMEA 0183) | USB or UART, `/dev/gps` | `[navigation]` | [GPS receiver](#gps-receiver) |
| Reversing camera: USB grabber STK1160 or `uvcvideo` camera | USB 2, straight on the Pi | `[camera]`, settings page | [Reversing camera](#reversing-camera) |
| Reverse gear | GPIO 26 (pin 37) or a CAN message | `[reverse_gear]` | [Reversing camera](#reversing-camera), [24](24-can-adapter-mcp2515.md) |
| Vehicle power supply AuPrV1_1 / motherboard | uart5, `/dev/powersupply`; `gpio-poweroff` on GPIO 5 | image switch `power_supply`, `[power_supply]` | [23](23-power-supply.md) |
| IO board (relays) | I²C, MCP23017 at 0x20 | `[[controls]]` | [06 – Scenario 5](06-runtime.md) |
| Case fans, display backlight | hardware PWM GPIO 18 (pin 12) / GPIO 19 (pin 35) | `[[controls]] chip = "pwm"`, `[display.backlight]` | [29](29-deployment-notes.md#case-fan-and-display-backlight-pwm) |
| Clock module DS3231 | I²C at 0x68 (EEPROM 0x57), 3.3 V on pin 1 | image (`dtoverlay=i2c-rtc,ds3231`) | [Clock without network](#clock-without-network) |
| CAN adapter MCP2515 | SPI0, interrupt GPIO 25 | `[reverse_gear] source = "can"` | [24](24-can-adapter-mcp2515.md) |
| Bluetooth (built in) | | `[bluetooth]` | [Music from the phone](#music-from-the-phone-bluetooth) |
| WLAN (built in, or a USB stick for 5 GHz) | | `carnine-wlan` | "Operating System" below |
| Devices at an MQTT broker | network | `[mqtt]`, `[[controls]] chip = "mqtt"` | [Switches over MQTT](#switches-over-mqtt) |

The pins in use and the ones kept free are listed in
[24 – CAN Adapter, "Pins on the Pi 4"](24-can-adapter-mcp2515.md#pins-on-the-pi-4).
The image enables both PWM channels (`dtoverlay=pwm-2chan,pin=18,func=2,pin2=19,func2=2`),
and the backend package's udev rule gives the `gpio` group their sysfs files.

### System Integration
- **Cooling**: a CPU fan is needed in the car; both test units have one on
  header pins 4 (5 V) and 6 (GND), always on. The enclosure adds two case
  fans on the IO board, speed set over PWM; with `boost_on_overheat = true`
  they run at full while the CPU overheat warning is on (06, Scenario 6).
- **Power**: in the car the power supply feeds the Pi and switches it with
  the ignition; on the bench a USB-C supply with at least 5 V / 3 A.
- **Network**: none needed while driving. Ethernet or WLAN for setup,
  updates and maintenance over SSH.
- **Enclosure**: an own enclosure for the motherboard is being fitted; the
  mechanical details are out of scope here (03).

---

## 7.2 Software on the Device

### Raspberry Pi (Runtime Only)

#### Packages

| Package | Built by | Installs | Depends on (besides libraries) |
|---|---|---|---|
| `carnine-backend` | `build_pi.sh` (cargo-deb, `src/backend/Cargo.toml`) | `/usr/bin/carnine-backend`; units `carnine-backend.service` (enabled and started on install) and `carnine-update@.service`; udev rules `60-carnine-gps`, `60-carnine-gpio`, `61-carnine-powersupply`, `61-carnine-pwm`; polkit rules `60-carnine-backend-power`, `60-carnine-update`; the update keys in `/usr/share/carnine/update-keys/`; licence texts | `ffmpeg`, `alsa-utils`, `udisks2` |
| `carnine-frontend` | `build_pi.sh` (emb_cli, `src/frontend/package-deb.sh`) | the bundle in `/opt/carnine/frontend/`, the starter `/usr/bin/carnine-frontend`, `carnine-frontend.service`, a Plymouth drop-in | `seatd`, `fontconfig`, `fonts-liberation`, `libjpeg62-turbo`, `libglib2.0-0t64` and the DRM/EGL/input libraries (`src/frontend/debian/control`) |
| `carnine-valhalla` | `resources/valhalla/package-deb.sh` (Valhalla 3.9.0 built on a Pi) | `/opt/valhalla/`, `/etc/valhalla/valhalla.json`, `valhalla.service` | |
| `carnine-voice` | `resources/voice/package-deb.sh` | sherpa-onnx and the German voices | |

The image installs all four. `deploy_pi.sh` installs only backend and
frontend; Valhalla and voice change rarely and are installed by hand with
`sudo apt install ./carnine-valhalla_<version>.deb` (or `-voice`).
Every package carries `DEBIAN/md5sums`, so `dpkg -V <package>` shows a
changed file (see 3.2).

#### systemd units

| Unit | From | Type, user | Notes |
|---|---|---|---|
| `carnine-backend.service` | backend package | `Type=notify`, user `carnine`, groups `audio dialout`, `CAP_SYS_TIME` | `RuntimeDirectory=carnine` (0700, the socket), `LogsDirectory=carnine`, `CacheDirectory=carnine`; `Restart=on-failure` after 1 s, `TimeoutStopSec=10s`; ordered after sound, ALSA restore, Bluetooth and D-Bus; wants `bluetooth.service` but runs without it |
| `carnine-frontend.service` | frontend package | `Type=notify`, user `carnine`, groups `render video input` | wants `seatd` and the backend, deliberately **not** ordered after the backend (both start side by side, ADR-026); conflicts with `getty@tty1`, which comes back 5 s after the frontend stops; exit code 75 (the restart in the settings) starts it again |
| `valhalla.service` | Valhalla package | `Type=simple`, `DynamicUser=yes` | only if `/var/lib/valhalla/valhalla_tiles.tar` exists; stops with SIGINT, `TimeoutStopSec=3` |
| `carnine-update@<version>.service` | backend package | oneshot, root | installs a downloaded release; the backend may start it through polkit, nothing else ([Updates on request](#updates-on-request-from-github-releases)) |
| `carnine-ac3.service` | image, variant `hdmi-ac3` | user `carnine`, group `audio` | AC-3 encoder behind the ALSA loopback ([Four speakers over AC-3](#four-speakers-over-ac-3-hdmi-ac3)) |
| `carnine-hostname`, `carnine-ssh-hostkeys`, `expand-rootfs` | image | oneshot, first boot | host name with serial number, own SSH host keys, root file system to the card's size |
| `carnine-password-check.path/.service` | image | | the login warning while the password of `pi` is still the default |

The journal is volatile in the image (`journald.conf.d/volatile.conf`,
`Storage=volatile`); the backend's own log in `/var/log/carnine/` survives a
restart.

#### Carnine Runtime User

The backend and the frontend run as the dedicated system user `carnine`
(no login shell). The image adds it to the groups `audio`, `render`, `video`,
`input` and `i2c`; the backend package adds it to `gpio` (creating that
group if needed) and to `i2c` if the group exists. The backend unit adds
`dialout` (serial lines for GPS and power supply) and the capability
`CAP_SYS_TIME` (clock from GPS).

What the user may do beyond its files is fixed by rules:

| Rule | Allows |
|---|---|
| udev `60-carnine-gpio`, `61-carnine-pwm` (backend package) | group `gpio`: GPIO chips (reverse gear) and the sysfs PWM channels (fans, backlight) |
| udev `60-carnine-i2c`, `60-carnine-videocore` (image) | group `i2c`: `/dev/i2c-*` (IO board, clock); group `video`: `vcio`, `vchiq` (`vcgencmd`) |
| udev `60-carnine-gps`, `61-carnine-powersupply` (backend package) | the names `/dev/gps` and `/dev/powersupply` |
| polkit `60-carnine-backend-power` (backend package) | user `carnine` may power the Pi off through logind (ignition off, docs/23) |
| polkit `60-carnine-update` (backend package) | user `carnine` may `start` `carnine-update@X.Y.Z.service`, nothing else |
| polkit `50-carnine-udisks` (image) | user `carnine` may mount USB sticks (media library) |

Directories (the image creates them, systemd the ones of the unit):

- `/etc/carnine`: `root:carnine`, `0770`; `config.toml` `0660`,
  `config.d/` `0770` (the backend writes its own drop-ins there; the backend
  package's `postinst` fixes an older `0750`)
- `/var/lib/carnine`: `carnine:carnine`, `0750`, with `maps/`, `media/` and
  the media database
- `/var/log/carnine`: `carnine:carnine`, `0750` (also `LogsDirectory=` of the
  backend unit). The backend writes `backend.log` there, capped at 50 MB:
  past that it moves to `backend.log.1`, replacing an older one, so at most
  about 100 MB lie on the card (#59). The frontend writes `frontend.log`
  there **without a cap** (#378).
- `/var/cache/carnine` (`CacheDirectory=`, update downloads) and
  `/var/cache/carnine-frontend` (the frontend's `HOME`)
- `/run/carnine` (`RuntimeDirectory=`, `0700`): the gRPC socket

#### Paths, sockets and ports

| What | Where | Notes |
|---|---|---|
| gRPC between frontend and backend | `/run/carnine/carnine.sock`, `0600` | the only production transport (ADR-002, 7.4) |
| gRPC over TCP | `[server] tcp_address` | off by default, for development only (7.4) |
| Valhalla | `127.0.0.1:8002` | local only |
| Configuration | `/etc/carnine/config.toml` and `config.d/*.toml` | next section |
| Media database | `/var/lib/carnine/media.sqlite3` | library, playlists, resume, settings; schema below |
| Volume | `/var/lib/carnine/audio-volume` | `[audio] volume_state_path` |
| Map data | `/var/lib/carnine/maps/`, `/var/lib/valhalla/` | [Where the map data comes from](#where-the-map-data-comes-from) |
| Recorded drives | `/var/lib/carnine/tracks/` | [Recording drives](#recording-drives) |
| Spoken texts | `/run/carnine/voice` | cache of WAV files |
| Update cache | `/var/cache/carnine/update/` | [Updates on request](#updates-on-request-from-github-releases) |
| Logs | `/var/log/carnine/backend.log`, `frontend.log`; `journalctl -u <unit>` | |
| Inbound network | SSH (22), avahi (mDNS) | 7.5; CarNine itself listens on no network port |

#### Configuration and drop-ins

The backend reads `/etc/carnine/config.toml` (from
`resources/config/carnine.toml`) and lays the drop-ins of `config.d/` over
it. Which drop-ins exist:

| Drop-in | Written by | Holds |
|---|---|---|
| `10-navigation.toml` | image (`resources/config/config.d/`) | position source, replay tour, map region, names database, Valhalla |
| `20-audio-ac3.toml` | image, variant `hdmi-ac3` | `[audio] channels = 4` |
| `30-update.toml` | image (`resources/config/config.d/`) | `[update] enabled = true` |
| `30-exit-password.toml` | backend (`SetExitPassword`) | hash of the exit password |
| `90-messe.toml` | `resources/config/messe/messe-einrichten.sh` | the demo setup for trade fairs ([25](25-demo-and-touch-tools.md)) |
| `99-ui.toml` | backend (expert page) | installation values; always applied last |
| any other, e.g. `20-power-supply.toml`, `30-camera.toml`, `40-controls.toml`, `40-reverse-gear.toml`, `50-audio-output.toml` | by hand, per device | whatever belongs to that device |

The installation values are read only at start, so a change needs
`sudo systemctl restart carnine-backend` (§8.6). The backend never writes
`config.toml` itself; it writes only `30-exit-password.toml` and
`99-ui.toml`, each in one step (temporary file, then `rename`), which is why
the group needs write access to `config.d/`.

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
- **A bad file does not stop the start (#410).** A drop-in that cannot be
  read or makes the configuration invalid is left out; the backend starts
  with the others and logs `configuration drop-in left out: ...` with the
  reason. The files are taken in name order as long as the configuration
  stays valid, and one left out gets another try once the others are in, in
  case it needs a later one. If `config.toml` itself cannot be used, the
  backend runs on its built-in defaults (the `resources/config/carnine.toml`
  it was built with) with the drop-ins over them and logs `configuration file
  unusable, running on the built-in defaults`. The socket is bound and the
  power supply gets its sign of life, so the car does not loop through
  restarts. `ConfigService.GetInstallSettings` names every file left out
  (`config_problems`) and says `safe_mode`; the interface shows it (#411).
  The start fails only when not even the built-in defaults work, e.g. with a
  broken `CARNINE_*` override.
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
  keys and secrets are refused. Since 0.24.0 `audio.output_card` works with
  the `hdmi-ac3` image variant too: a named card then plays instead of the
  AC-3 chain (see
  [Choosing the output in the configuration](#choosing-the-output-in-the-configuration)).
- **Saving** (`ConfigService.SaveInstallSettings`) needs the exit password
  (otherwise `PERMISSION_DENIED`). Before writing, the backend checks the whole
  configuration with the change exactly as at start; if it would be invalid,
  nothing is written and the answer (`INVALID_ARGUMENT`) gives the reason.
  The previous file is kept as `99-ui.toml.bak`; a file that is not valid
  TOML is replaced, and kept as `.bak` too. Values take effect at the
  next start of the backend.
- **Never locked out:** if `99-ui.toml` makes the configuration invalid at
  start, the backend starts without the file, logs a warning and reports the
  reason to the page (`ui_drop_in_error`). Since #410 the same holds for
  every other drop-in and for `config.toml` (see above); saving on the page
  checks the values against what is active, files left out at start left out.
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

#### Media database schema

The media database (`[media] database_path`, by default
`/var/lib/carnine/media.sqlite3`) has schema **18** (0.24.0). A newer backend
migrates an older file on its first start; nothing is to be done by hand.
Each step runs in one transaction with its version entry (#403), so a power
cut during the migration leaves the last complete version, and the next
start goes on from there.
There is no way back: an older backend refuses a newer file ("database schema
version … is newer than supported version …"), 0.23.0 for example refuses
the file 0.24.0 has migrated. Before an update of a device whose library,
playlists or settings matter, stop the services and keep a copy (no WAL
files, the one file is enough):

```bash
sudo systemctl stop carnine-frontend carnine-backend
sudo cp -a /var/lib/carnine/media.sqlite3 /var/lib/carnine/media.sqlite3.<old version>
```

To go back, stop the services, put the copy back and install the old
version. What each schema added, from 0.9.0 on:
[29 – Deployment Notes](29-deployment-notes.md#media-database-schema-history-090-to-0100)
and the comments in `src/backend/src/database.rs`.

#### Where the map data comes from

carnine2 does not build any map data. Tiles, names database, routing tiles
and the demo tour are made with the scripts in the map project
[DerKleinePunk/flutter_local_map](https://github.com/DerKleinePunk/flutter_local_map),
directory `scripts/`. Use the tag that `src/frontend/pubspec.yaml` pins for
`local_map` (currently `local_map-v0.14.2`), so the data matches the library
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
| `germany/hessen_names.db` | `scripts/extract_names_to_sqlite.py`, run by `tilemaker.sh` as `<region>_names.db` | Installed as `germany_names.db`, built from `hessen.mbtiles`. FTS5 index for `SearchPlaces` and the `reverse_*` tables for `GetLocationName`. **A names database belongs to its tiles**: positions and each name's area come from them, so build it from the very `.mbtiles` that is installed. Since local_map 0.5.0 (September 2026) it carries the area and grid cells; an older one is still searched, but country-wide, without area and without a location name. It no longer uses WAL: after replacing it on a device, stop the services, delete a leftover `-wal`/`-shm` and start them again, which `deploy_maps.sh` does. |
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
the search works as without it.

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
(listening on `127.0.0.1:8002`). The unit stops Valhalla with SIGINT and a 3 s timeout, so it ends within
the 15 s the vehicle power supply allows for the shutdown
([29](29-deployment-notes.md#valhalla-why-sigint)).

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
   names another source folder. Before copying it checks the free space on
   the device: the new files plus a copy of the largest, since rsync writes
   the new file beside the old one. The services run on during the copy:
   each file is replaced only once its copy is complete, and an interrupted
   one waits in `.rsync-partial` for the next run (#374). Afterwards it sets
   `map_region` in `/etc/carnine/config.d/10-navigation.toml` to the region
   deployed (`Hessen` or `DACH`; a missing file or line is an error, and
   nothing is restarted) and restarts `valhalla`, the backend and the
   frontend in one go on the device, unless `--no-restart` is given. The
   backend is stopped no longer than for a restart, which the power
   supply's watchdog allows.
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
- Loading and removing countries from the user interface is not built.

**DACH** (Germany, Austria, Switzerland) instead of Hessen:
`./deploy_maps.sh pi@<device> --dach` takes `dach.mbtiles` (22.1 GB),
`dach_names.db` (2.3 GB) and their own `valhalla_tiles.tar` (6.6 GB) from
`~/develop/carnine-maps/dach` (`CARNINE_DACH_DIR`). It needs about 29 GB free
on the device (7 GB more data plus the rsync copy of the tiles). The Hessen
tiles remain the default for testers and smaller cards. What runs on our test
devices: [29](29-deployment-notes.md#map-data-on-our-test-devices).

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

**Losing the fix** (#406): the position counts as lost, and the position
stream reports `FIX_STATE_NO_FIX` without a location, when

- the receiver reports no fix (an RMC with status `V`, as many send without
  a fix),
- the reading ends (receiver unplugged), or
- no RMC arrives for 5 s (a hung receiver whose device is still there).

The replay is not affected. How the map shows it is #381 (frontend).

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
(carnine2 27d4373); measurements in [29](29-deployment-notes.md#reversing-camera-measured).

**Do not use `gspca` cameras** (the LifeCam VX-3000 froze a Pi 4 after
about two minutes). Keep the STK1160 at width 360: at 720 it fills USB 2.
Put grabber and camera **straight on the Pi**, not on a hub with the boot
SSD, and **plug them in only while the Pi is off**: a camera plugged in while
running hung the whole USB side of jeep-pi. Background:
[29](29-deployment-notes.md#reversing-camera-gspca-width-720-hot-plugging).

**Settings.** The backend keeps them (`CameraService`); the frontend reads
the settings in effect when it opens the page. Defaults come from `[camera]`
in the configuration (template in `resources/config/carnine.toml`, best set
in a drop-in such as `/etc/carnine/config.d/30-camera.toml`, then restart the
backend). What `SaveCameraSettings` stores goes into the database and wins
over the configuration, field by field. The settings page is **Settings →
Devices → Camera** (user guide [Kamera](bedienung/optionen.md#kamera));
the example client does the same:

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
create no `rtc0` (not tried yet). Tests: [29](29-deployment-notes.md#clock-module-tried). `i2cdetect -y 1` (i2c-tools,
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

The two vc4 cards take 0 and 1, the jack stays available as card 2. Check
after a reboot:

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
A device set up before this step needs both files and a new initramfs:
[29](29-deployment-notes.md#audio-fixing-card-0-by-hand-on-an-older-device).

**Using the jack instead** (a panel without speakers, or a car without
speakers on HDMI): build the image with `-t audio_output:jack` (#64), or on a
running device swap the order in the same file,

```
options snd slots=snd_bcm2835,vc4,vc4
```

so the jack becomes card 0, and rebuild the initramfs
([29](29-deployment-notes.md#audio-fixing-card-0-by-hand-on-an-older-device)).
Two things differ from HDMI:

- The jack's `PCM` is a mono hardware control with another range
  (-102.39 … +4 dB against -51 … 0 dB on HDMI). Without `-M` amixer mapped
  percent linearly onto that raw range, and the same percentage was far
  quieter on the jack (65 %: -33.24 dB against -17.80 dB). Since #65 the
  backend uses `-M`, which follows the dB curve, so the outputs sound alike.
- The stored volume applies to both outputs, so after switching the backend
  starts at the same percentage.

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
    `sysdefault:CARD=<id>`, as intended.
- **One volume for all cards:** the backend keeps a single volume in
  `volume_state_path`, whichever card plays. After a switch of the card the
  new card starts at the volume last set on the old one.
  Check the volume after changing `output_card`, above all before the
  amplifier plays.

`AudioService.ListAudioOutputs` lists the cards, the configured one, whether
it is present, and the card and control the volume is set on:

```bash
media_grpc_client <endpoint> audio-outputs   # "*" marks the configured card
```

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
change needs a restart of the backend; since 0.23.0 the expert page sets
them too (`audio.channels`, `audio.rear_percent`).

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
There is no switch for the chain itself in the UI on purpose: without an
AC-3 decoder in front of it, a panel or TV that takes only PCM stays silent.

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

`journalctl -u carnine-ac3` shows underruns of `aplay`. One right after the
start of backend and frontend is harmless; regular ones would mean that the
clocks of loopback and HDMI drift apart.

The stream runs all the time, also while the music is paused (silence in
the bitstream, so the decoder keeps its lock); it costs about 7 % of one core
for ffmpeg ([29](29-deployment-notes.md#ac-3-cpu-long-run-no-pop)).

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
   install takes about 9–10 s (measured 2026-12-01 and 2026-12-18 on
   carnine-pc). One that takes longer is cut off, and dpkg can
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
    since 0.10.0 `sudo carnine-wlan` unblocks it, scans,
    and stores the network for `wpa_supplicant@wlan0`
    (`/etc/wpa_supplicant/wpa_supplicant-wlan0.conf`, root only); `--off` and
    `--on` switch it off and back on across reboots.
    **Band** (since 0.23.0, #227): `--band 5` stores a network for 5 GHz only
    (the phone's hotspot, away from Bluetooth on 2.4 GHz), `--band any` as
    before; the default comes from `BAND=` in `/etc/carnine/wlan.conf`, else
    `any`. The image sets no `BAND=` (decided with #225); user guide:
    [nach-der-installation.md](bedienung/nach-der-installation.md).
    `--interface <name>` picks another WLAN device, e.g. the
    stick. Details: [29](29-deployment-notes.md#wlan-band-tests-and-background)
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
    `-a` is the way. New bootloader files only arrive with a new image or
    `apt full-upgrade`.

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
- **Voice**: `carnine-voice.deb` (`resources/voice/`)
- **Bluetooth** (image, #225): `bluez`, `bluez-firmware`, `bluez-alsa-utils`,
  `libasound2-plugin-bluez`, `firmware-realtek`
- `deploy_pi.sh` installs only backend and frontend (see "Packages")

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

- `-t display:waveshare-1024x600`: Waveshare panel; default `auto`. Such a
  build needs `-t "ssh_public_key:…"` and is called
  `raspbian-1024x600.img.gz`
- `-t edid:7h` (default) or `-t edid:none`: the EDID forced for the panel;
  `none` for the Waveshare 7C, which brings a usable one (docs/22)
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
  name changes with `sudo carnine-rename <name>` (since 0.10.0)
- `-t version:<X.Y.Z>` (written into the image) and `-t image:<name>`
  (another file name); `-t update_release:<folder>` puts the signed release
  of the image's version into the update cache
  ([Updates on request](#updates-on-request-from-github-releases))
- `-t rootpassword:<password>`: password of the user `pi`, default
  `raspberry`. SSH accepts it; since 0.10.0 every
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

The result is `raspbian.img.gz` with the block map `raspbian.img.bmap` and
the build log below `build-logs/`. Write it to the card with `bmaptool copy`,
or from Windows with an imaging tool, after checking which card is selected.

CAN is not set up in the image: the adapter depends on the vehicle
([24](24-can-adapter-mcp2515.md)).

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

`./deploy_pi.sh [user@host]` (default `pi@carnine-pc`) installs the staged
backend and frontend packages on a device, and the debos recipe takes them
into a new image. `build_pi.sh` reads `CARNINE_EMB_TARGET` (default
`rpi4-trixie`) and `CARNINE_FRONTEND_BUILD_MODE` (`release`, `profile` or
`debug`, default `release`). For an x86_64 machine, `./build_linux.sh
[--release]` builds the backend natively with its package and the frontend
for Linux; `run_linux.sh` (3.5) is the simpler way to try it.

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

   **MapLibre map** (#269, merge 833b004): `local_map` (since 0.13) can draw
   the map with MapLibre Native through the platform view of the package
   `ihs_maplibre_view`, which `local_map` pins. Like `video_grabber`, emb leaves that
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
| `CARNINE_MAPS_DIR` | `~/develop/carnine-maps` | Folder with `hessen.mbtiles` and `germany_names.db`; `deploy_maps.sh` keeps the names as `germany/hessen_names.db`, so link that file or set `CARNINE_NAMES_DATABASE` |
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

**`media_grpc_client` against a device.** The example client
(`<endpoint>` in the commands of this chapter) speaks only TCP, the device
only the Unix socket. OpenSSH forwards a local TCP port to the remote socket:

```bash
ssh -N -L 50051:/run/carnine/carnine.sock pi@<pi-ip>
cargo run --example media_grpc_client -- http://127.0.0.1:50051 version
```

On the Pi the forward runs as `pi`, who cannot open a socket of mode `0600`.
It needs the test-device drop-in above (`CARNINE_SOCKET_MODE=0660`,
`RuntimeDirectoryMode=0750`) and `pi` in the group `carnine`; on a customer
device leave both away and use `sudo -u carnine grpcurl` on the Pi instead.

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

Use `127.0.0.1`, not `[::1]`, for this fallback (the commented example in
`resources/config/carnine.toml` still shows `[::1]:50051`): WSL2's localhost port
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

**As the image ships** (risk 11 in [11](11-risks-debt.md)):

- CarNine itself listens on **no network port**: the gRPC socket is local,
  Valhalla binds `127.0.0.1:8002`, the TCP fallback of 7.4 is off. Outgoing
  only: NTP (systemd-timesyncd), the update check at GitHub (#148, off without
  `[update]`), an MQTT broker if one is configured (ADR-040).
- **SSH is on** (`ssh.service`) and accepts the password of `pi`; every login
  warns while it is still the default. A Waveshare image also carries the
  SSH key given at build time.
- **avahi** announces the device in the LAN (`<hostname>.local`).
- There is **no firewall** (no nftables rules in the image).

Before a device joins a network you do not trust, change the password of
`pi` (`docs/bedienung/nach-der-installation.md`), or better log in with a key
only (`PasswordAuthentication no` in `/etc/ssh/sshd_config.d/`).

**If a firewall is wanted**, a minimal `nftables` set that keeps SSH for the
local network and drops the rest:

```bash
sudo apt install nftables
sudo tee /etc/nftables.conf > /dev/null <<'EOF'
#!/usr/sbin/nft -f
flush ruleset
table inet filter {
   chain input {
      type filter hook input priority 0; policy drop;
      iif "lo" accept
      ct state established,related accept
      ip saddr 192.168.0.0/16 tcp dport 22 accept     # SSH from the LAN only
      udp dport 5353 accept                            # mDNS (avahi)
      ip protocol icmp accept
      ip6 nexthdr ipv6-icmp accept
   }
   chain forward { type filter hook forward priority 0; policy drop; }
   chain output { type filter hook output priority 0; policy accept; }
}
EOF
sudo systemctl enable --now nftables
```

Not tested on a device. Remote control from the LAN (a companion app) is an
idea, not built (03); when it comes, it needs authentication and TLS.
