# Media Backend Plan

## Purpose

This document is the shared working basis for the first backend support of
the audio media player. It sums up the confirmed functional decisions and
the planned order of work. It does not replace the architecture decisions in
`09-architecture-decisions.md` or the task list in `17-ideas-roadmap.md`.

**As of December 2026 (0.24.0):** The first version is implemented, and
so is the audio output rewrite (phases 1 to 6). Phase 6 came with the
turn announcements (ADR-025, [26](26-turn-announcements.md)): announcements run
as their own source over the music, and the music gets quieter meanwhile. The
phone was added as a second music source ([28](28-music-from-phone.md)). Still
open are the items under "Not part of the first version". Where the code
differs from this plan, the section in question says so; the implementation
status in ADR-016 sums it up. Sections marked "As of v0.9.x" describe the
state at that time.

Before implementation: if a new requirement contradicts this document, the
documentation and, where needed, the matching ADR must be updated first. Only
then may the proto contract or backend code be changed.

## Goal of the first version

The Rust backend has its own audio player for local audio files. The Flutter
frontend controls it over gRPC and shows its state. The player must also be
able to run without Flutter.

The first version concentrates on:

- local files on the internal disk
- several configurable media folders
- MP3, FLAC and OGG, as far as the chosen Debian audio stack supports them
- media database in SQLite
- full rescan, only when the UI explicitly requests it
- USB music import after explicit confirmation by the UI
- metadata import from the audio files
- search in the backend by title and artist
- saved playlists
- temporary queue
- Play, Pause, Stop, Next and Previous
- Repeat: off, queue and single track
- player, library and audio event streams

## Audio output rewrite

The former external process path is removed (b3bd847): `cpal` is the only
playback engine, `aplay`/`paplay` exist only in the example
`examples/external_ffmpeg_spike.rs`. The reason for the rewrite: a new `aplay` or `paplay` process
per track change, together with process signals and pipes, leads to clicks,
underruns and abort states that are hard to control.

The target architecture uses a `cpal` output that stays open and a central
backend AudioManager:

```text
Music decoder -------> music buffer ------\\
Navigation decoder --> navigation buffer -> cpal output stream -> ALSA
Speech decoder ------> speech buffer -----/
System sound --------> system buffer ----/
```

The cpal callback only mixes prepared, bounded audio blocks. It must not
block, allocate, log, read files or do decoder work. Decoders and control
logic run outside the callback.

### Rewrite phases

As of v0.9.3: phases 1 to 5 are implemented (`audio_source.rs`,
`audio_mixer.rs`, `cpal_audio_engine.rs`, `RetryingAudioEngine` in
`audio_engine.rs`). Phase 6 came with 0.14.0 (turn announcements, `voice.rs`).

1. Synthetic cpal spike with a permanent output, music channel, second
   test channel, gain fades and source changes.
2. Ring buffer and decoder source for a local audio file.
3. ALSA test on the Raspberry Pi, measuring underruns and process status.
4. AudioManager adapter behind the existing `AudioEngine` interface.
5. Integration into `MediaPlayer` and AudioService events.
6. Navigation, voice and ducking as further sources.

### Rewrite acceptance criteria

- No `SIGSTOP`/`SIGCONT` for normal audio state changes.
- No new `aplay` process on pause, resume or track change.
- The cpal output stays open for as long as the backend runs.
- Fade-out, source removal and track change are free of clicks on the Pi.
- No ALSA underruns during pause, resume or source change.
- No busy wait: in steady state the decoder thread uses practically no CPU.
  The ring buffer is almost always full, because FFmpeg decodes far faster
  than real time - that is the normal case and must not be waited out
  actively.
- Music, navigation and voice can later be ducked and mixed independently.
- The protobuf contract stays unchanged during the spike.

### Next audio milestones

Each step is tested and committed on its own. As of v0.9.3: milestones
1 to 5 are done, the production `MediaPlayer` runs on the cpal engine.
Milestone 6 is still open.

1. **Decoder source:** Wrap a reusable decoder thread with a bounded
  stereo ring buffer. The building block delivers PCM frames, knows neither
  cpal nor gRPC and can be stopped in a controlled way.
2. **Mixer source:** Feed the `AudioMixer` from a running decoder source
  instead of prepared test vectors. Pause, fade and end of source are
  tested without hardware.
3. **cpal output:** Test the mixer block adapter with a real decoder source on
  WSL and then on the Pi. Underruns, source changes and stop behaviour are
  logged.
4. **AudioEngine adapter:** Provide a new engine behind the existing
  `AudioEngine`/`Playback` interface. No proto or Flutter change yet.
5. **MediaPlayer integration:** Switch Play, Pause, Stop, Next and Previous to
  the new engine and extend the existing regression tests.
6. **AudioService sources:** Model music, navigation, voice and system sounds
  as prioritised mixer sources; only after that look at UI and proto
  extensions.

**Commit rule:** After each milestone the formatter, focused tests, the full
backend test suite and `git diff --check` must pass.

### Audio logging convention

Every audio source is made observable over its whole life cycle with
structured tracing events:

```text
source_started
source_pause_requested
source_resume_requested
source_stop_requested
decoder_stopped
source_removed
```

Where possible, the events contain `source_id`, media path, sample rate,
channel count, backend and `decoded_samples`. Errors are logged with
`error!` or a structured error field. The real-time cpal callback stays free
of logging, file I/O, blocking and allocations; it only processes prepared
audio blocks.

## Not part of the first version

These items stay on the to-do list on purpose:

- settings for media folders and resume mode in the UI
- editing and reordering the queue, removing single entries
- M3U import and export
- party mode
- gapless playback and cross-fading
- equalizer and SoundCurve
- video
- separate volume groups
- complete audio system policy
- several competing control clients
- recognising moved files by hashes

Implemented since then and therefore no longer in the list: USB import
(`ImportMusicVolume` with copying), direct track selection
(`PlayQueueEntry`), seeking by ±30 s (`Seek`, #8) and shuffle
(`SetShuffleMode`, #9).

## Service boundaries

All services stay in the single file `src/proto/carnine.proto`:

### CarnineService

Existing interface for CAN data during the current build-up phase. Generic
command RPCs are not part of the contract. A later functional interface for
vehicle data and a separate interface for controlling the vehicle will be
defined separately.

### MediaService

Responsible for:

- service version
- media library and sources
- full rescan
- backend search
- playlists
- queue
- player control
- player state
- player events
- library events

### AudioService

Responsible for the central audio manager and its events. It carries no audio
data. Later it is meant to coordinate music, system sounds and navigation
announcements, among other things.

`MediaService`, `AudioService` and `NavigationService` have a three-part
version with `major`, `minor` and `patch` (`GetServiceVersion`); the other
services do not. Capabilities and supported formats are documented, but not
queried programmatically in the first version.

## Configuration

The versioned runtime configuration template is in
`resources/config/carnine.toml`. On the installed system it is used as
`/etc/carnine/config.toml`. The debos recipe
`resources/debos/raspbian.yaml` stays responsible only for building the image
and for packages.

The configuration contains (as of December 2026; the template explains every
value):

- `[server]`: socket path and permissions, optionally a TCP address
- `[media]`: media folders, SQLite database path, supported formats,
  rescan at start (`rescan_on_start`), resume mode, cover cache
- `[audio]`: the file for the volume (`volume_state_path`), the
  sound card by ALSA name (`output_card`, #48), the volume control
  (`mixer_control`, otherwise `PCM`), the channel count (`channels`, 4 or 6
  for rear speakers) and their level (`rear_percent`)
- `[voice]`: voice, the CPU core for speech synthesis, level of the music under an
  announcement (`music_under_percent`)
- `[logging]`: log directory and log level
- plus `[system]`, `[navigation]`, `[power_supply]`, `[camera]`,
  `[reverse_gear]`, `[bluetooth]`, `[display.backlight]`, `[[controls]]` and
  `[exit_password]`

Audio backend (cpal over ALSA) and sample rate are not configurable.
How the sound card is chosen and how AC-3 gets to a 5.1 decoder is
described in [07 – Audio output](07-deployment.md#audio-output).

The UI does not change these files directly. The expert page changes
installation values such as `output_card`, `channels` and `rear_percent` over
`ConfigService.SaveInstallSettings` (#138): the backend checks the whole
configuration with the new values, writes `config.d/99-ui.toml` and
applies them at the next start. Nothing is re-read from the TOML files at
runtime. What the driver sets (volume, voice, level under the
announcement) is saved at once by the service in question (SQLite or the
volume file) and applied right away.

## USB detection, import and rescan

- There are several media sources or folders.
- The main folder will later be set in the settings.
- USB drives are detected automatically through UDisks2 events.
- A drive is only handled if its volume label is `MUSIK`, ignoring
  upper and lower case.
- If a matching volume is not mounted yet, the backend requests the mount
  through UDisks2. For this the image provides `polkitd` and a mount rule
  limited to the user `carnine`.
- After a successful mount the backend searches the volume recursively, only
  for files ending in `.mp3`, ignoring upper and lower case.
- During this detection the backend changes neither the media database nor
  the internal media directory.
- The backend tells the UI over the library event stream that a
  `MUSIK` volume is ready. The event contains at least `source_label`,
  `source_path` and `matching_files`.
- The UI shows the number of files found and decides with an explicit
  action "Import" ("Übernehmen" in the German UI) whether the import starts.
- Only the import action copies the selected or found MP3 files from the USB
  mount into the internal media directory.
- After a successful import the UI requests the full rescan through
  `MediaService.RescanMedia`.
- Only this UI-driven rescan reads metadata and updates the SQLite media
  database.
- A rescan is not blocked during playback (as of v0.9.3).
- The rescan reports progress in its own library stream, one event per
  folder.
- Files in the internal media directory are imported or updated; unchanged
  ones (same size and modification time) are skipped.
- A file whose metadata cannot be read is still added, with the file name as
  title; an earlier title and a cover are kept. Errors are reported per
  folder, not per file.
- A deleted file on a reachable source is marked as `MISSING`.
- `OFFLINE` for a source that is not connected exists in the schema, but is
  never set: USB music is copied into the internal directory.
- A playlist may be restored even when a source is offline.
- A single broken entry does not invalidate the whole rescan.

### Mandatory sequence

1. UDisks2 reports a volume that was added or mounted.
2. The backend checks the label `MUSIK` and mounts the volume if needed.
3. The backend counts the `.mp3` files and reports the mount and the count
  to the UI.
4. The UI shows the count and waits for the confirmation "Import".
5. On confirmation the backend copies the files into the internal media
  directory and reports import progress and result.
6. The UI then starts `RescanMedia`.
7. The rescan reads metadata and writes the database entries.

## Media model

Required data of a media entry:

- stable internal media ID, if possible without disproportionate
  effort
- title
- artist
- file path or URI

In addition the player needs at least:

- duration in milliseconds
- source or source ID
- media status

Covers are implemented (`has_cover_art`, `GetCoverArt`, `[media] cover_cache_dir`).
Further metadata such as album, genre, year, track number and disc number can
be added later.

The initial media status distinguishes:

- `AVAILABLE`: source and file are reachable.
- `OFFLINE`: the source, for example a USB drive, is not
  connected.
- `MISSING`: the source is reachable, but the file is gone.

Files are recognised on first import by their source and their path. Robust
recognition of moved files by hashes is not part of the first version.

## Playlist and queue

A playlist is an ordered list of playlist entries, saved permanently under a
name. A track may appear more than once in the same playlist. That is why
each playlist entry refers to a media ID separately and has its own entry
ID.

There are two separate concepts:

- The saved playlist is kept permanently in SQLite.
- The temporary queue exists for the running session.

A queue without an active playlist is empty after a restart (as of v0.9.4:
a single track comes back at its position, see below). When a single
track is started, the backend creates a temporary queue with that
track.

When a playlist is loaded, exactly this order applies:

1. stop current playback
2. clear the current queue
3. take the playlist into the queue
4. set the active playlist
5. select the saved track or playlist entry
6. select the saved position
7. leave playback paused, unless `[media] resume_mode` is `auto-play`

`Stop` does not change the queue.

## Playback and persistence

First control commands:

- `Play`
- `Pause`
- `Stop`
- `Next`
- `Previous`

`Stop` ends audio output and sets the current track back to the start.
Commands that stop one track and start another run one after the other
(#356): two quick Next commands move on two tracks and leave one playback.
A track that cannot be decoded is reported (`PlayerError` with its path) and
skipped; after one full round of such failures the player stops (#404).
Play or any other command, and a track that plays to its end, start the
count again.
In the first version `Previous` always went to the previous queue entry.
As of v0.9.4: from 3 s of playing time the UI's Back button calls
`RestartCurrentTrack`, also on the first track and on a single track.
Below that it calls `Previous`; with track repeat this replays the same
entry, with queue repeat it jumps to the last one, and with shuffle it goes
back in the order played so far (#33).

Repeat supports:

- off
- whole queue
- single track

Saved are the active playlist, current playlist entry, position, repeat and
shuffle. The resume mode is in the configuration
(`[media] resume_mode`). There are three resume modes:

- `restore_paused` (default): restore the playlist and stay paused
- `auto-play`: restore the playlist and play automatically
- `start-last-title`: restore the playlist and start at the beginning of the last track

Any other value is logged as a warning at start and works like
`restore_paused` (#402). A restore that fails at start (e.g. no audio output)
is not fatal: the backend starts without it and keeps the saved state for
the next start (#401). Removing the last entry of the loaded playlist also
clears the active playlist, so no empty playlist is saved as resume state.

The queue without an active playlist is not saved permanently. Since v0.9.4,
however, the resume state remembers the path of a single track that played
last; after the restart it comes back paused at its position. In addition,
each playlist has its own position (`playlist_resume`, schema 7, #68):
`PlayPlaylist` starts there, no matter what played in between.

The resume state is saved when a track starts or changes, when the queue
has ended, on stop, on a seek (`MediaService.Seek`, relative to the current
position, #8), when playlist, repeat or shuffle change, and on shutdown
(SIGTERM). There is no periodic saving.

## Event streams

There are three separate streams:

### Player stream

On opening it first delivers a full snapshot, then updates on:

- player status
- current media entry
- playlist and queue
- position and duration
- repeat and shuffle
- track changes
- play, pause and stop
- playback errors

### Library stream

The plan was:

- scan started
- progress
- imported and updated files
- removed or missing files
- skipped files
- unreadable files with error
- scan finished or failed

As of v0.9.3 the stream reports the start, one progress event per folder
(collected, after the folder has been scanned), errors per folder and the
end; there are no per-file events. In addition there are
`LIBRARY_METADATA_TOOL_MISSING` (ffprobe/ffmpeg missing, reported again to new
clients), `LIBRARY_MUSIC_FOUND` and `LIBRARY_MUSIC_GONE` (USB stick) and the
`LIBRARY_IMPORT_*` events of the import.

The `MediaService.StreamLibraryEvents` stream stays open for connected
clients. A full rescan publishes the same events as its direct
`RescanMedia` return stream. `scan_id` tells parallel rescans apart; if the
broadcast buffer overflowed, a client may drop stale events and wait for the
next scan.

### Audio stream

This is not an audio data stream. It delivers status and control events of
the central audio manager. As of v0.9.4: `AUDIO_READY` or, without an output
device, `AUDIO_OUTPUT_UNAVAILABLE` on connect; this state holds until
`AUDIO_OUTPUT_AVAILABLE` arrives (#56, the UI shows a notice until then).
`AUDIO_ERROR` is no longer sent. Also `AUDIO_SOURCE_STARTED`,
`AUDIO_SOURCE_PAUSE_REQUESTED`, `AUDIO_SOURCE_RESUME_REQUESTED`,
`AUDIO_SOURCE_STOP_REQUESTED`, `AUDIO_SOURCE_REMOVED` and
`AUDIO_DECODER_STOPPED`. `AUDIO_DEVICE_CHANGED` is defined, but not
generated yet. Originally planned were, for example:

- `audio_ready` with backend and output device on connect
- `device_changed` when the output device changes
- `source_started` and `source_stopped` when the audio source changes
- `audio_error` on an error of the audio manager
- navigation announcement started or ended
- ducking started or ended
- music paused or resumed
- audio errors

## Audio manager and interruptions

The central audio manager sits in the backend. Media, navigation and other
backend components talk to it. The announcements do not come through the
`AudioService` but through the `NavigationService` (`PrepareAnnouncements`,
`Announce`): the map library says what is spoken when, the backend turns it
into speech and plays it as its own source.

The decision is to **make the music quieter**, not to pause it: during an
announcement the music (or the phone) goes down to `music_under_percent`
(settings, otherwise `[voice] music_under_percent`); a new announcement fades
out the old one (#234). With four channels the announcement plays only at
the front, and only there does the music get quieter. The former switch
`navigation_interrupt` was never evaluated and was removed on 2026-10-10.

The Waveshare 7inch HDMI LCD (H) has two audio outputs, for headphones
and speakers; each speaker channel has a 2.6 W PA
amplifier. The volume is not managed by the MediaService but by
`AudioService.GetVolume`/`SetVolume`: the backend uses
`amixer -M` to set the control `PCM` (or `[audio] mixer_control`) on the card
from `[audio] output_card`, otherwise on ALSA card 0 (percent as the ear
hears it, #65; on WSL through `pactl`), and remembers the value in
`[audio] volume_state_path`. Without a saved value it starts at 50 %.
Separate volume groups and the complete audio system policy come later.

## FFmpeg and audio decision

FFmpeg is the preferred first direction for the decoder. The WSL2 check on
Ubuntu 24.04 was successful:

- WSLg provides PulseAudio through `unix:/mnt/wslg/PulseServer`.
- The default sink is `RDPSink`.
- MP3, FLAC and OGG were decoded with FFmpeg.
- The repository MP3 was played audibly through FFmpeg and `paplay`.
- WSL offers no physical ALSA target device; Raspberry Pi output is therefore
  not validated yet.

The first implementation is to try an external FFmpeg process as an
exchangeable decoder adapter. The `PlaybackManager` is not to know the
concrete decoder technique. A direct integration of the FFmpeg library
remains possible as a second variant.

**Decided (as of v0.9.3):** In production the external FFmpeg process runs
(`ExternalPcmSource` in `audio_source.rs`) behind `AudioEngine`/`Playback`; the
role of the `PlaybackManager` is taken by `MediaPlayer`. The library variant
stays behind the Cargo feature `direct-ffmpeg-library-spike`.

The isolated Rust spike now supports the process commands `play`,
`pause` and `stop`. `pause` halts FFmpeg and `paplay` together, `play` lets both
continue. `stop` ends both processes in a controlled way.
These signals are only a spike mechanism; the production media API must
later use its own player state and a robust audio engine
abstraction.

Compared are:

- time to the first sound
- CPU and memory use
- play, pause, stop and process end
- position and track change
- errors on missing or damaged files
- long-term stability
- Debian packaging and ARM64 portability
- extensibility for ducking and a later SoundCurve

The shared audio output stays the same for both variants. The decision is
documented before the Raspberry Pi implementation.

## Repository test medium

The file `resources/musik/1-Here We Go Now (Single Edit).mp3` is in the
repository as a test medium. According to the band's confirmed permission it
may be distributed with the repository.

Known metadata:

- Title: `Here We Go Now (Single Edit)`
- Artist: `Kensington Road`
- Album: `Here We Go Now`
- Format: MP3, 128 kbit/s, 44.1 kHz
- Duration: about 175 seconds

## Implementation order

1. Finish the WSL FFmpeg and PulseAudio spike.
2. Wrap the external FFmpeg process in a small Rust test program.
3. Test PCM output, play, pause, stop, process errors and end of track.
4. Check the direct FFmpeg library variant as an isolated comparison.
5. Document the decoder decision and Debian packaging.
6. Design and confirm the proto contract in `src/proto/carnine.proto`.
7. Regenerate the Rust and Dart stubs.
8. Implement the AudioEngine abstraction and an exchangeable audio output adapter.
9. Implement the MediaService with player control and player state.
10. Implement the AudioService with a mock audio manager and event stream.
11. Implement the SQLite schema and migrations.
12. Integrate media rescan, search, playlist, queue and resume.
13. Do the Debian/debos integration and then the Raspberry Pi test.

### Earlier work section

This section describes an earlier state; the steps above are all done by
now. The full RPC list is in
`src/proto/carnine.proto`.

The first MediaService vertical slice without Flutter is implemented. The
backend focus back then was on resume persistence and real event streams:

- `AudioEngine` stays the technical exchange boundary.
- `MediaPlayer` wraps player commands and state.
- `MediaService` provides version, Play, Pause, Stop, Next, Previous, PlayPlaylist,
  search, rescan and playlist RPCs over the typed gRPC contract.
- The Rust service is validated with the test client and on the Raspberry Pi.
- The Flutter task for the UI is described in GitHub issue #6.

## Current status

Done:

- functional requirements for the first version agreed
- ADR-016 written
- runtime flow documented
- media to-dos and deferred features documented
- WSLg PulseAudio endpoint confirmed
- MP3, FLAC and OGG decoding confirmed
- repository MP3 played successfully through FFmpeg
- FFmpeg decoding without audio output confirmed in isolation
- decoded PCM WAV through `paplay` confirmed in isolation
- FFmpeg directly to the WSLg PulseAudio sink confirmed in isolation
- a 60-second test without Rust, through FFmpeg directly to WSLg/PulseAudio,
  also showed clearly audible dropouts
- direct `ffmpeg-next` library decoding as an isolated Rust example
- direct library PCM output validated independently with FFmpeg
- typed ConfigService contract and backend RPCs implemented
- runtime configuration validated on read and write
- atomic TOML update with restart notice implemented
- versioned SQLite schema for sources, media, playlists and resume state
- rescan reads title, artist and duration through `ffprobe` and saves them in SQLite
- persistent playlist entries and resume state can be saved and loaded
- playlist creation, entries and ordered loading are reachable through MediaService RPCs
- saved playlists can be loaded into the temporary player queue through `PlayPlaylist`
- typed media model IDs defined in the proto contract
- MediaService with Play, Pause, Stop, Resume and player status implemented
- resume state with playlist, queue and playback position integrated
- real live player events over a broadcast channel implemented
- library and audio event streams completed
- stop fade and graceful `SIGTERM` shutdown validated on the Raspberry Pi
- Debian/debos audio dependencies and ARM64 packaging validated
- full Linux build of backend, package and Flutter bundle validated
- local developer starts with writable paths and WSLg PulseAudio documented
- FLAC playback on the Raspberry Pi from 44.1 to 192 kHz and with a 5.1 source
  validated (see "FLAC on the Pi")

Still open:

- full comparison of external process against FFmpeg library for live
  output, pause/resume and long-term behaviour; the pure decoder comparison is
  finished
- ~~Investigate the Rust PCM pipe and process signal control for audio dropouts
  and pause latency~~ — closed on 2026-09-23. Since the
  decoder thread no longer spins on the full ring buffer (see
  "The decoder thread burned a core"), neither dropouts nor a sluggish pause
  have been noticed on the target hardware. **Closed by ear, not
  measured** — if it happens again, reopen it and then measure with
  `resources/debos/debug-pi-audio.sh`
- WSLg/PulseAudio output remains a known test limitation for subjective audio
  quality; local starts go through cpal's ALSA default device, which WSLg
  passes on to PulseAudio (`run_wsl.sh`, see
  `07-deployment.md` 3.4), the Raspberry Pi goes directly through ALSA
- check a fully buffered audio output as a later reference implementation
  (the click at the end of `stop` suspected here earlier is resolved,
  see below)
- applying changeable audio and media configuration at runtime, without a
  restart
- ~~`Play` with a path resumes an already loaded, even paused, playback
  and ignores the new path~~ — fixed: `Play` with a path plays the file
  from the start as a queue with one track, also over a running track
- ~~`GetPlayerState` reports `duration_ms=0` during playback~~ — fixed:
  the duration comes from the library (`set_duration_lookup`)

## Audio regression measurements

Two findings from 2026-09-22 on the test Pi. Both were unclear for a long
time, both are now measured instead of guessed - and both get a fixed check,
so that they do not come back unnoticed.

### The pop comes from the HDMI sink, not from the backend

The long-hunted pop happens **when the HDMI PCM stream is closed**,
not when it is opened and not on the `stop` command. Evidence:

- Across a full `stop`, `trigger_time` stays constant and `hw_ptr`
  runs monotonically without gaps: no XRUN, no recover, no stream restart.
- The pop occurs with plain
  `aplay -D plughw:CARD=vc4hdmi0,DEV=0 -f S16_LE -c 2 /dev/zero`, that is
  **without any backend code and with digital silence**. It is not a signal
  jump and not a fade problem.
- It occurs **at 44100 Hz and 48000 Hz alike**; both rates run
  natively on the hardware. The cause suspected earlier, "the display wants
  48 kHz", is thereby disproved. The display (LEN L1950wD) reports through ELD
  `sad0_rates 32000 44100 48000`.

Cause: as long as the stream is open, the Pi sends a valid IEC958
carrier. On closing it breaks off abruptly, the sink loses
the lock, and its DAC jumps to idle level. On opening it stays muted during
the lock - that is why only one direction pops.

The obvious countermeasure, keeping the stream open from a second process,
**does not work on this hardware**: `dmix` fails with
`requested or auto-format is not available`, because the vc4 driver only
accepts `IEC958_SUBFRAME_LE` and `dmix` needs linear PCM. `vc4hdmi0`
also has only one subdevice without hardware mixing. Remaining options, should
the pop ever bother anyone: `snd-aloop` with `alsaloop` as a permanent bridge,
a permanent PipeWire/PulseAudio daemon, or accepting it - in operation it is
practically only audible at shutdown and on every deployment.

Cross-check on 2026-10-13 on jeep-pi: with the 5.1 HDMI splitter and the
`hdmi-ac3` variant setting (set up by hand) nothing pops any more. There the AC-3 stream runs
without a break (pause is silence in the stream), and the splitter's decoder
never loses the lock. That fits the finding above: the pop is a property of
the sink (the Waveshare panel), not of the Pi
([07 – Deployment, "Four speakers over AC-3"](07-deployment.md#four-speakers-over-ac-3-hdmi-ac3)).

### The decoder thread burned a core

Measured on the Pi during normal playback: **99.9 % CPU** on the
decoder thread, 10.8 s of CPU time in 11 s of playing time. The cause was a
`while producer.try_push(value).is_err() { thread::yield_now() }` in
`audio_source.rs`. Since the ring buffer holds two seconds and FFmpeg decodes
far faster than real time, "ring full" is the normal state - so the spin
ran practically without a break, during pause as well. Cross-measured on
the Pi: with the fix the same thread is at 0.7 % instead of 99.9 %. On the Pi it
thereby competes directly with the cpal callback, which runs as an ordinary
`SCHED_OTHER` thread with a 25 ms deadline (`Max realtime priority: 0`,
no RtKit installed, and cpal 0.16 does not even know the feature
`audio_thread_priority`). Fixed by block-wise `push_slice` with short sleeps
instead of spinning.

### What is checked automatically

`decoder_sleeps_instead_of_spinning_while_the_ring_is_full` in
`src/audio_source.rs` runs on every `cargo test`. The test measures the
**CPU time of the decoder thread itself** through `CLOCK_THREAD_CPUTIME_ID`,
while the ring is full and nobody drains it. Wall-clock time cannot tell a
sleeping thread from a spinning one, thread CPU time can. Against the old
code the test reports 100.02 % and fails; with the fix it is close to zero.

### What is re-measured regularly on the Pi

After every change to audio and before every release, check on the real
hardware - `resources/debos/debug-pi-audio.sh` prints both:

- **CPU per thread during playback.** No backend thread may draw noticeable
  CPU permanently; the cpal callback is in the low single-digit percent
  range.
- **PCM status across a stop.** `trigger_time` must stay constant
  and `hw_ptr` must keep running monotonically. If either of them jumps, the
  stream was set up again - that is an XRUN, and it is otherwise invisible,
  because cpal handles `EPIPE` silently and does not call the error callback.

## FLAC on the Pi

Checked on 2026-09-25 on the test Pi with an external amplifier on the display.
The test files are there under `/var/lib/carnine/media/Flac-Test/`; all
four were recognised by the rescan with title, artist, duration and cover,
including the cover embedded in the file.

| File | Format | Result | CPU free |
|---|---|---|---|
| `I-Robot-441.flac` | 44.1 kHz, stereo, 24 bit | plays | ~94 % |
| `I-Robot-48k.flac` | 48 kHz, stereo, 24 bit | plays | ~96 % |
| `1 - I Robot.flac` | 192 kHz, stereo, 24 bit, embedded cover | plays | ~89 % |
| `04 - Kraftwerk - Numbers.flac` | 88.2 kHz, 5.1, 24 bit | plays | ~93 % |

By ear acoustically flawless, no warnings or errors in the log. The
backend starts FFmpeg with `-ac 2` and, as `-ar`, the default rate of the
cpal output device; so every source is converted to this rate and to
stereo; the 5.1 downmix includes the center channel. The
FLACs sound quieter than the library's MP3s. It is the same under Windows:
high-resolution recordings are usually mastered with more dynamic range, and
the downmix lowers the level further. Not an issue for the trade fair; should
it bother later, ReplayGain or loudness normalisation is the way.

Multichannel output (5.1) is recorded as an idea in `17-ideas-roadmap.md`.
For it, channel count and channel layout would have to be passed through from
FFmpeg to the cpal output. That is also the precondition for
putting navigation announcements only on the front speakers. Hardware options:
HDMI (up to 8 channels LPCM) through an audio extractor, a
USB multichannel sound card or a car DSP with multichannel input. S/PDIF
carries only stereo PCM.
