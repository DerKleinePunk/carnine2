# 29 – Deployment Notes

Measurements, history and longer background that belong to
[07 – Deployment View](07-deployment.md). Chapter 07 says how a device is set
up and what runs on it; this page keeps how we found out, what we measured
and how it was in older versions. The sections follow the order of 07. Dates
are those of the measurement; names of test devices (carnine-pc, jeep-pi)
are our bench units.

## SSD behind a USB hub

On jeep-pi the boot SSD (NVMe in a USB 3 enclosure, RTL9210B) dropped out
several times while it hung on a powered USB hub: `err -75`, a uas reset,
I/O errors, the root file system read-only, and cold starts that hung. On
2026-12-17 the SSD went straight onto a blue USB 3 port of the Pi; read
tests of 32 GB then ran without an error, and cold starts with the SSD
alone were clean in 4 of 5 runs (once black before Linux, cause open).
The cause was the path through the hub (hub or cable), not the SSD and not
the 5 V supply. The message "U1 failed" at each start through the hub was
not the cause. If an enclosure needs it, the kernel quirk that turns off
link power management is `usbcore.quirks=<vid>:<pid>:k`, not
`usb-storage.quirks`; none is set.

## Case fan and display backlight (PWM)

Channel 0 drives the case fans: two 5 V fans with two wires each, in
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
Channel 1 is for the backlight of a display modified for it (Waveshare
    7H: a resistor out, its pad to GPIO 19); no test unit has that yet. The
    settings set it (SystemService `GetDisplayBrightness` /
    `SetDisplayBrightness`), it never goes below `min_percent` (10 %), and it
    stays on when the backend exits. Until the backend runs, such a display
    stays dark.

## CPU fan of the test units

Both test units, carnine-pc and jeep-pi, have a CPU fan fed from header pins 4 (5 V) and 6 (GND). It runs
whenever the Pi has power; carnine2 does not switch it. The enclosure adds two case fans
(ebm-papst 405 FH, air in at the front, out at the back) on the IO board, speed set over PWM (see the hardware list above). Keep those two pins free for other wiring
(pin list in [24 – CAN Adapter](24-can-adapter-mcp2515.md#pins-on-the-pi-4)).

## Expert page (99-ui.toml): device test

Tested in WSL against the real backend, and on carnine-pc (Pi 4) on
2026-11-23 through the CLI: `install-settings` in German, English and
Japanese, and saving `audio.output_card=Headphones`, then resetting it, each
with a backend restart (the jack's card opened, then HDMI again; checked
through the ALSA state, not by ear). The frontend's
expert page is **Settings → System → Experts**, behind the exit password
(#207, user guide [Experten](bedienung/optionen.md#experten)).

## Volume state on test setups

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

## Media database schema history (0.9.0 to 0.10.0)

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

### Media database schema 7 and 8 (0.9.4)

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

### Media database schema 9 and 10 (0.10.0)

- **9** adds the table `camera_settings` for the reversing camera.
- **10** adds its column `width`.

Both only add; nothing existing changes. As before, an older backend refuses
the newer file, so keep a copy before the update as shown above.

## Map data: word index measured

Measured on the PC on 2026-11-10: Hessen
190 000 words, 1.3 MB, built in 0.3 s; Germany 840 000 words, 5.8 MB, 2.2 s;
a search with typos takes 2-24 ms, one spelled right as long as without the
index. A Pi 4 took about four times as long for the build (probe of
2026-10-25).

## Valhalla: why SIGINT

The unit stops Valhalla with SIGINT and a
3 s timeout: after SIGTERM `valhalla_service` lingers about 29 s (measured
on the test Pi, 2026-09-25), longer than the 15 s the vehicle power supply
allows for the shutdown; on SIGINT it ends at once. The package 3.9.0 in the
images 0.13.0 to 0.15.0 lacks this; a device with such an image gets it by
installing the current package with `sudo apt install ./carnine-valhalla_<version>.deb`.

## Routing by country: measured

**Measured on jeep-pi, 2026-11-16** (Germany and Switzerland from the DACH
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

## Routes inside the installed countries: measured

**Measured on jeep-pi, 2026-11-20** (Germany and Austria): Berlin–Vienna
  868.8 km over Bavaria, 8.5 s fully cold, 1.4 s for a new route to the
  same destination (also from Dresden). Munich–Salzburg and Passau–Linz
  needed no second request.

## Map data on our test devices

**Our own test devices run with DACH** (Germany, Austria, Switzerland):
`./deploy_maps.sh pi@<device> --dach` takes `dach.mbtiles` (22.1 GB),
`dach_names.db` (2.3 GB) and their own `valhalla_tiles.tar` (6.6 GB) from
`~/develop/carnine-maps/dach` (`CARNINE_DACH_DIR`), a copy of the map
project's build with its `SHA256SUMS`; the demo tour is the same as for
Hessen. Replacing Germany with DACH needs about 29 GB free on the device (7 GB more
data plus the rsync copy of the tiles). jeep-pi and carnine-pc run with
DACH; on carnine-pc (then still a Pi 3, 100 Mbit/s Ethernet) the 31 GB took 74 minutes
on 2026-10-01, at 8 to 10 MB/s.

Before that, **carnine-pc showed all of Germany** from 2026-09-26 to 2026-10-01:
`germany.mbtiles` (17.2 GB) and its `germany_names.db` (1.8 GB, 3.95 million
names) from `~/develop/carnine-maps/germany/`, deployed with
`CARNINE_MAP_TILES` and `CARNINE_NAMES_DATABASE` and `map_region =
"Deutschland"`. The Hessen tiles (2.3 GB) remain the default for testers and
smaller cards, with `germany/hessen_names.db`, as in the package for
`carnine-install-maps`.

## Reversing camera: measured

The decoder came with video_grabber a6bc71f
(carnine2 27d4373). Proven so far with one camera for a short run: the
LifeCam on carnine-pc gave 12 frames/s, 118 decoded, 0 broken, 7.8 ms per
frame. On 2026-10-23 the USB camera on jeep-pi (Jieli 1224:2a25) ran
30 min in MJPEG on the camera page: 30 frames/s, one broken frame right
after opening and none after, the frontend at about 17 % of one core, its
memory not growing; the picture arrived after 57–60 ms instead of 154 ms in
YUYV, also with 5ce03e5 and no drop-in (docs/10, "Rear camera latency").

## Reversing camera: gspca, width 720, hot-plugging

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

## Clock module: tried

Without the module the driver should find nothing at 0x68 and
create no `rtc0` (not tried yet). Tried on carnine-pc
(2026-10-10): system time set to 2025 by hand, NTP off, reboot, and the time
came from the module. Tried without network (2026-10-11): jeep-pi 3.5
minutes without power and LAN, the kernel set the clock from the module and
every log line had the right time; the first NTP sync later moved it by at
most a second (the module counts whole seconds). Whether the cell keeps the
time over hours without power is not tried yet. 

## Audio: card order tried

The two vc4 cards take 0 and 1, the jack stays available as card 2. Tried on
jeep-pi, where the jack loads first: the line moved HDMI0 from card 1 to card
0. Check after a reboot:

## Audio: fixing card 0 by hand on an older device

The image writes `/etc/modprobe.d/carnine-audio.conf` (`options snd slots=vc4,vc4,snd_bcm2835`) and
`/etc/dracut.conf.d/carnine-audio.conf` (07, "Audio output"). On jeep-pi the file worked without this.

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

## Audio: jack tried

With `options snd slots=snd_bcm2835,vc4,vc4` and a new initramfs the jack becomes card 0. Tried on
carnine-pc, where `vc4` loads from the initramfs: 0 Headphones,
1 vc4hdmi0, 2 vc4hdmi1, the backend played on the jack and used amixer.
Again on 29.09.2026 on the Pi 3 by the steps in the user guide: 0 Headphones,
1 vc4hdmi, `audio volume restored percent=65` (-33.24 dB on the jack), playback
ran on card 0; dracut takes one to two minutes there.

## Audio: jack levels measured

Measured on the Pi 3: 42 % is -18.00 dB on HDMI and -18.61 dB on the jack,
50 % is -14.60 dB on HDMI, 25 % is -32.12 dB on the jack.

## Audio: volume state file format (#65)

The state file holds `42 mapped` since #65. A bare number from an older
version is on the old linear scale: at the next start the backend sets it
the old way once, reads the mapped percent back and keeps that, so the level
does not change with the update (on carnine-pc 65 became 42, -17.80 dB then
-18.00 dB).

## Audio: output_card in 0.22.0

**In 0.22.0 the choice did not take effect:** the backend looked for a
  device named `default:CARD=<id>`, which cpal does not list, so playback
  stayed on card 0 while the volume went to the configured card. Fixed with
  #214, since 0.23.0. No device had `output_card` set.

## Audio: output_card with hdmi-ac3 tested

With the `hdmi-ac3` variant the backend takes `sysdefault:CARD=<id>`. Tested on jeep-pi on 2026-11-27
with `output_card = "Headphones"`: the loopback (card 3) closed, the
jack (card 2) open with 2 channels at 48 kHz, sound from the jack.
Without the drop-in it went back to AC-3 with 4 channels.

## Audio: output_card with hdmi-ac3 up to 0.23.0

**Up to v0.23.0** `ALSA_PCM_CARD` had no effect there. The sound kept
  going through the AC-3 encoder, while the volume went to the named card
  and the slider did nothing. On those versions leave `output_card` unset
  with this variant.

## Audio: output_card tested (#214)

Tested on jeep-pi on 20.11. with #214, through a test binary: with
`output_card = "Headphones"` the stream ran on the jack's card (2) and
`set-volume` changed only that card; with a missing card the warning came and
playback and volume stayed on card 0, and `audio-outputs` showed
`present=false`. The jack was checked through the ALSA state
(`/proc/asound/card2/pcm0p` RUNNING), not by ear: nothing is connected there.

## AC-3: why not the a52 plugin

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

## AC-3: first tests

On carnine-pc (13.10.2026, the chain into the ALSA loopback instead of HDMI,
nothing audible) the encoder kept four discrete channels (`quad(side)`), the
volume control lowered all four alike, and the backend at `channels = 4` put
music on front and rear at −22 dB, during an announcement front −32 dB plus
speech and rear −22 dB without speech. On jeep-pi Michael heard it through
the splitter (switch set to 5.1) on four speakers.

## AC-3: CPU, long run, no pop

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

## WLAN: band, tests and background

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

## Bootloader: seen on carnine-pc

On carnine-pc with the 0.18.0 image (2026-10-14) the
service logged „Skipping automatic bootloader upgrade. current … >= min …“
and staged nothing (bootloader 2026-05-17, 2026-09-23 available by
hand). New bootloader files
only arrive with a new image or `apt full-upgrade`. The package adds 28
packages, about 78 MB.

## Image build: measured

Measured on 2026-11-16 (hdmi image, same machine, v0.20.1 tree): 1272 s before,
1119 s without pipelining (−12 %), 1064 s with the cache as well (−16 %);
all three images had the same 513 packages in the same versions. The script
is tested by `resources/debos/tests/apt-cache-arg-test.sh` in the
image-scripts CI job.
