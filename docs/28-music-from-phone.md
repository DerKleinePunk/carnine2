# 28 – Music from the Phone (Bluetooth A2DP + AVRCP)

**Status:** part of 0.24.0: image and backend (PR #311, 2026-12-06) and
the UI (#284, Jonas, 2026-12-07): Settings → Devices → Bluetooth (switch,
pairing with the code, paired phones; 4e5b38b) and the phone as source on the
media page and the start page (a1b1ab0); tried there with a Galaxy S23+. The
user guide describes it in `optionen.md` and `medien.md`.
Tried with a phone on carnine-pc on 2026-12-04 (see [Tests](#tests)); the
parts without a radio are covered by unit tests. Binding plan: flutter_local_map
`docs/plan-musik-vom-handy.md` (Fassung 4b), pairing shared with
`docs/plan-ble-kopplung.md` (Fassung 3).

The driver pairs a phone once by comparing a six-digit code on the car's
screen with the one on the phone. From then on the phone's music plays
through CarNine: through the backend's own mixer, so announcements still
lower it and the AC-3 and four-speaker outputs work as for the own music.
The phone's buttons (play, pause, next, previous) and its track show on
the media page.

## Who does what

| Part | Where | Job |
|---|---|---|
| bluetoothd (BlueZ 5.82) | image, `resources/debos/carnine-bluetooth.sh` | the radio, pairing, profiles; only pairable while the backend opens the window |
| bluez-alsa (`bluealsa -p a2dp-sink`) | image | receives the phone's A2DP stream and offers it as an ALSA PCM; `bluealsa-aplay` is masked, nothing else touches the sound card |
| Pairing manager | backend, `src/backend/src/bluetooth/manager.rs` | the rules: window, code, limit, trusted, reconnect; behind the `Bluez` trait |
| BlueZ side | `bluetooth/dbus.rs` | the trait over zbus, the agent `org.bluez.Agent1`, BlueZ's signals |
| Phone streams | `bluetooth/bluealsa.rs`, `phone_audio.rs` | which phone sends sound (`Running`), start and stop |
| Capture and buffer | `bluetooth/capture.rs`, `pacer.rs` | ALSA capture of the bluealsa PCM, buffer, clock, gain, limiter |
| Player | `src/backend/src/media_player.rs` | the source rules and announcements |
| Remote control | `bluetooth/avrcp.rs` | AVRCP: play, pause, next, previous, track, full volume |
| gRPC | `bluetooth/service.rs` | `BluetoothService` for the UI |

## Pairing

- Bluetooth is **off** by default (`[bluetooth] enabled = false`); the
  driver switches it on in the settings, which is saved in the media
  database (schema 18, table `bluetooth_state`) and wins over the file.
  Schema 18 also adds the lane guidance columns of schema 17 when they are
  missing: the test backend of #225 on carnine-pc had recorded this table
  as version 17.
- "Handy koppeln" opens a window of `pairing_window_seconds` (120 s): the
  car is visible and pairable only then (`AlwaysPairable = false`,
  `DiscoverableTimeout` set). A tap while it is open keeps it.
- The agent (capability **DisplayYesNo**) is registered only while the
  window is open. `RequestConfirmation` becomes the event
  `BLUETOOTH_CONFIRM_PASSKEY` with the six digits (zero-padded); the
  backend waits for `ConfirmPairing(true|false)` until the window ends.
  Just Works, PIN and passkey entry are refused by the agent; the image
  also refuses Just Works re-pairing (`JustWorksRepairing = never`). The
  link key stays authenticated (P-256, Secure Connections).
- One request at a time; a second phone asking meanwhile is refused, also
  after the code was confirmed on the screen.
- A code confirmed on the screen is kept with its phone (#366). If the
  window ends while that pairing is still in flight, it is held once for
  up to 30 s, then the request fails with `Timeout`. Only that phone is set
  trusted (three tries); if trusting fails for good, the phone is removed
  and the pairing is reported as `Cancelled`. Another device that BlueZ reports as
  paired during the window is removed.
- The agent is registered fresh for each window: a registration left over
  (adapter gone with the window open, unregistering failed, or
  `RegisterAgent` through but `RequestDefaultAgent` failed) is dropped
  first, so it no longer blocks every later window with `AlreadyExists`
  (#367).
- A paired phone is set trusted and remembered as the last phone, which is
  connected again at start. Services are authorized only for paired phones
  and only A2DP and AVRCP (UUIDs 110b, 110c, 110d, 110e).
- Only a paired phone counts as connected (#365). A phone that leaves
  changes the screen only if it is the one shown; then a paired phone
  still connected takes its place on the screen and as the last phone.
- At `max_paired_devices` (5) the window does not open
  (`RESOURCE_EXHAUSTED`); one has to be removed first.
- Every BlueZ call has its own limit (5 s, reconnecting 15 s). Without an
  adapter, or when bluetoothd stops, nothing crashes: the backend reports
  `BLUETOOTH_ADAPTER_UNAVAILABLE` and sets the adapter up again when it
  comes back.

## The phone as a sound source

- bluez-alsa 4.x exports each stream as `org.bluealsa.PCM1` through the
  ObjectManager at `/org/bluealsa` (the plan's `PCMAdded` is the 3.x
  name). A phone's music is transport `A2DP-sink`, mode `source`, rate in
  `Sampling` (44.1 kHz SBC in the pre-test).
- A connected phone has its PCM all the time; only when sound flows
  (`Running`) does it become the source, so connecting alone never pauses
  the own music.
- The backend captures `bluealsa:DEV=<address>,PROFILE=a2dp` with the
  alsa crate (cpal cannot open the device by name) on its own thread.
- The phone sends in bursts every 130–145 ms on its own clock. The pacer
  keeps `buffer_ms` (500) ahead, converts to the mixer's rate and speeds up
  or slows down by at most 0.5 % from the fill averaged over 4 s. When it
  runs dry it fades out within 10 ms and fades in again once half the
  buffer is there. Missing time, the longest gap and dropouts are logged
  once a minute when there were any ("phone: sound missing in the last
  minute").
- A feed thread keeps the mixer's ring at two output periods plus 20 ms
  (120 ms at the default 50 ms period); the mixer never waits.
- Level: when the phone starts, its AVRCP volume goes to full
  (`MediaTransport1.Volume = 127`); then `phone_gain_db` (default +4 dB,
  from the hearing test of 2026-12-04; +10 dB was too loud with Samsung Music) with a soft limiter that bends
  everything above 0.8 and never goes above 0.98.
- The mixer takes stream sources by whole frames only (since 10ea5d8, also
  in 0.24.0 as PR #283): half a frame in the ring used to swap left and
  right.

## Rules between the sources

- **The last one started wins.** The phone starting pauses the own music
  where it is; it does not come back on its own when the phone stops.
- Playing or resuming the own music, also Next, Previous, a queue entry or
  starting the track again (#357), stops the phone's sound and sends the
  phone **Stop** over AVRCP (not Pause: Spotify ignored Pause and sent sound
  again after about 15 s). Spotify then stays silent but still shows
  "playing"; known, left as it is (Michael 2026-12-04).
- **Announcements** lower the phone like the music (`music_under_percent`,
  also when it starts under one). At 0 % the phone is paused over AVRCP and
  played again afterwards, only if this pause was the backend's and the own
  music did not take over meanwhile. With rear speakers the phone plays on
  there, like the music.
- `PlayerState.source` says `PLAYBACK_SOURCE_PHONE` with `phone_name`; a
  change goes out as `PLAYER_SNAPSHOT` with the new state (the UI handles
  every event type the backend sends; a guard test in the frontend sees
  to that).

## Configuration

```toml
[bluetooth]
enabled = false                # the driver switches it in the settings
name = "carnine"               # what phones show
pairing_window_seconds = 120   # 30 to 600
max_paired_devices = 5         # 1 to 20
a2dp = true                    # music from the phone through the mixer
buffer_ms = 500                # 100 to 1500; more rides out longer gaps, delays as much
phone_gain_db = 4.0            # -20 to 20
```

The image sets `/etc/bluetooth/main.conf` (`ControllerMode = dual`,
`SecureConnections = on`, `JustWorksRepairing = never`, `Privacy =
device`, `AlwaysPairable = false`, `DiscoverableTimeout`/`PairableTimeout
= 120`, `Name = carnine`, `Class = 0x240420`), runs bluetoothd with
`--noplugin=sap` and bluealsa as `a2dp-sink` only, unblocks Bluetooth in
rfkill at boot and lets the backend want (not require) `bluetooth.service`.
The built-in WLAN stays on; a USB WLAN stick (RTL8822BU) is only installed.

**`SecureConnections = on`, not `only`** (#327, commit 1900e82). With
`only` a new phone hung at "pairing": the code comparison went through
(link key "Authenticated Combination key from P-256") and the Pi showed
"paired", but then the Pi starts the LE pairing over the classic link
(CTKD, SMP over BR/EDR). The phone answers without the SC bit, which is
allowed there, and a kernel in SC-only mode refuses it (`Pairing Failed,
Reason: Authentication requirements (0x03)`); the kernel log shows
`unexpected SMP command 0x08/0x09/0x0a`, and the Pi drops the phone about
7 s later. Phones paired before reconnected without trouble. With `on`
the pairing goes through (btmon, carnine-pc-843d, 2026-12-11); pairing
still needs the code comparison. A counter-test with a Samsung Galaxy A55
on carnine-pc-4cc9 (2026-12-12) showed both sides with one phone: with `only`
the same `Pairing Failed (0x03)`, the three SMP lines in the kernel log and
the drop after about 6 s; with `on` the same exchange without the failure,
keys in both directions, the phone paired, bonded, trusted and connected.
The link key was "Authenticated Combination key from P-256" both times,
so `on` costs no security. The backend cannot tell this case: over
the D-Bus nothing arrives (the pairing came from the phone, the agent was
already released, `Paired` stays true), so there is no
`BLUETOOTH_PAIRING_FAILED` for it.

- `carnine-bluetooth.sh check` stops the build on `only` or `off`.
- `only` came into the image on 2026-12-04 with #225 and is in no release,
  so installed devices need no migration step. A test Pi set up before
  #327: set `SecureConnections = on` in `/etc/bluetooth/main.conf`, then
  **reboot the Pi** or run `sudo btmgmt sc on`.
  `systemctl restart bluetooth` is not enough: bluetoothd sets the SC mode
  only when it is off, so the kernel stays in SC-only mode. Check with
  `sudo cat /sys/kernel/debug/bluetooth/hci0/sc_only_mode` (`N` = right).

## gRPC and the command line

`BluetoothService` in `src/proto/carnine.proto`: `GetBluetoothStatus`,
`SetBluetoothEnabled`, `StreamBluetoothEvents` (status snapshot first),
`StartPairing`, `CancelPairing`, `ConfirmPairing`, `ListPairedDevices`,
`RemovePairedDevice`, `ControlPhone`, `GetPhoneTrack`. Without a system
bus the service still answers: `available = false`, FAILED_PRECONDITION
for actions, an empty track.

`media_grpc_client` (examples): `bt-status`, `bt-enable on|off`,
`bt-events [count]`, `bt-pair`, `bt-pair-cancel`, `bt-confirm yes|no`,
`bt-devices`, `bt-remove <address>`, `bt-phone play|pause|next|previous`,
`bt-track`; `state` shows the source. Pairing by hand: `bt-events` in one
shell, `bt-pair` in another, then `bt-confirm yes` once the code matches
the phone.

## Tests

Unit tests without a radio: the manager against a fake BlueZ (window,
code, refusals, limit, reconnect, adapter gone, hanging bluetoothd), the
D-Bus translation and the agent, the pacer with a simulated phone (bursts
below the buffer play without a pause, a 0.6 s gap at 500 ms is one pause
with fades, a clock off by 0.1 % plays ten minutes without a dropout), the
capture through the real engine, the source rules and announcements in the
player, AVRCP path finding and the service end to end through the manager.
Each part was counter-checked by planting mistakes.

On the device (carnine-pc, Pi 4, 2026-12-04, Samsung Galaxy A55 with
Spotify): pairing with the code, sound without gaps, announcements over the
phone's music (the phone gets quieter), pause and resume on the phone,
"next" over AVRCP with title, artist and album, the own music taking over,
getting out and in again (Bluetooth off and on at the phone: the phone
reconnects and plays after Play on the phone), and a phone that stays
connected across a backend restart. The loudness was
judged by ear: +4 dB matches the own music (`phone_gain_db`). Three faults
showed only with the phone and are fixed (a crash fetching the phone's
name, a 40 ms buffer in front of 50 ms output blocks, the missing
"connected" after pairing).

Still to do on the device: bluetoothd restart, the phone as hotspot at the
same time, four-speaker and AC-3 output.
