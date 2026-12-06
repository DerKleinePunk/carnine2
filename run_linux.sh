#!/usr/bin/env bash
set -euo pipefail

# Builds and runs CarNine on a Linux desktop (Debian 13 trixie, x86_64): the
# backend natively, the frontend as a normal GTK window of 1024x600 instead of
# under ivi-homescreen. No root, no services, nothing under /etc. See
# docs/07-deployment.md "3.5 Run on a Linux Desktop".
#
#   ./run_linux.sh             check the tools, build what changed, start both
#   ./run_linux.sh --no-build  start the last build again
#   ./run_linux.sh --check     only check the tools
#
# Everything it writes stays under build/linux-dev/. Closing the window or
# Ctrl+C in the terminal stops the frontend and the backend.
#
# What it leaves out compared with the car: routing (no Valhalla, the map shows
# no route), the MapLibre map (the map is flutter_map), the reversing camera,
# spoken announcements and the hardware (GPS mouse, power supply, Bluetooth).
#
# Settings, all optional:
#   CARNINE_MAPS_DIR        map folder (default ~/carnine-maps)
#   CARNINE_MAP_TILES       MBTiles file (default: map.mbtiles there, else the
#                           first *.mbtiles other than contours.mbtiles)
#   CARNINE_NAMES_DATABASE  place names index (default: the first *_names.db there)
#   CARNINE_MEDIA_DIR       music folder (default ~/Musik, else a sample song)
#   CARNINE_REPLAY_FILE     NMEA tour for an own position (default: GPS-Adnan-Tour.txt
#                           in the map folder, else the one in local_map)
#   CARNINE_BUILD_JOBS      parallel compile jobs for the backend (default 2)
# Own settings for the backend go into build/linux-dev/config.d/*.toml; the
# config.toml beside it is written anew on every start.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BACKEND_DIR="$ROOT_DIR/src/backend"
FRONTEND_DIR="$ROOT_DIR/src/frontend"
DEV_DIR="$ROOT_DIR/build/linux-dev"
FRONTEND_STAGING_DIR="$DEV_DIR/frontend"
FRONTEND_BUNDLE="$FRONTEND_STAGING_DIR/build/linux/x64/release/bundle"
BACKEND_TARGET_DIR="${CARGO_TARGET_DIR:-$BACKEND_DIR/target}"
BACKEND_BIN="$BACKEND_TARGET_DIR/release/carnine-backend"
MAPS_DIR="${CARNINE_MAPS_DIR:-$HOME/carnine-maps}"
BUILD_JOBS="${CARNINE_BUILD_JOBS:-2}"

# Oldest versions that build: tonic and zbus need Rust 1.88 (Debian 13 ships
# 1.85, so Rust comes from rustup); the frontend's pubspec needs Dart 3.12.2.
MIN_RUST="1.88.0"
MIN_DART="3.12.2"
# Packages for Debian 13 (trixie). pulseaudio-utils brings pactl, which the
# backend sets the volume with when amixer has no "PCM" control (PipeWire or
# PulseAudio desktops); psmisc brings fuser, which tells a running backend.
APT_PACKAGES="build-essential clang cmake ninja-build pkg-config libgtk-3-dev liblzma-dev libasound2-dev protobuf-compiler ffmpeg alsa-utils pulseaudio-utils psmisc rsync git curl unzip xz-utils"

MODE=build
case "${1:-}" in
  "") ;;
  --no-build) MODE=run ;;
  --check) MODE=check ;;
  *)
    echo "Usage: $0 [--no-build | --check]" >&2
    exit 1
    ;;
esac

log() { echo "[linux] $*"; }

# True when version $1 is at least $2 (both dotted numbers).
version_at_least() {
  [[ "$(printf '%s\n%s\n' "$2" "$1" | sort -V | head -n 1)" == "$2" ]]
}

check_tools() {
  local missing_packages=() problems=()
  local tool package

  if [[ "$(uname -m)" != "x86_64" ]]; then
    problems+=("this script is made for x86_64, this machine is $(uname -m)")
  fi

  # Tool from a Debian package: command, then package.
  for tool in cc:build-essential clang:clang cmake:cmake ninja:ninja-build \
    pkg-config:pkg-config protoc:protobuf-compiler ffmpeg:ffmpeg ffprobe:ffmpeg \
    amixer:alsa-utils fuser:psmisc rsync:rsync git:git curl:curl unzip:unzip xz:xz-utils; do
    command -v "${tool%%:*}" >/dev/null 2>&1 || missing_packages+=("${tool#*:}")
  done
  if command -v pkg-config >/dev/null 2>&1; then
    pkg-config --exists gtk+-3.0 || missing_packages+=(libgtk-3-dev)
    pkg-config --exists liblzma || missing_packages+=(liblzma-dev)
    pkg-config --exists alsa || missing_packages+=(libasound2-dev)
  fi

  if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
    problems+=("Rust is missing: install it with rustup (https://rustup.rs), not from apt")
  else
    local rust_version
    rust_version="$(rustc --version | awk '{print $2}')"
    if ! version_at_least "${rust_version%%-*}" "$MIN_RUST"; then
      problems+=("Rust $rust_version is too old, at least $MIN_RUST is needed: rustup update stable")
    fi
  fi

  if ! command -v flutter >/dev/null 2>&1; then
    problems+=("Flutter is missing: clone it (git clone -b 3.47.5 https://github.com/flutter/flutter.git) and put its bin/ into PATH")
  else
    local dart_version
    dart_version="$(flutter --version --machine 2>/dev/null | sed -n 's/.*"dartSdkVersion": *"\([0-9.]*\).*/\1/p')"
    if [[ -z "$dart_version" ]] || ! version_at_least "$dart_version" "$MIN_DART"; then
      problems+=("Flutter brings Dart ${dart_version:-?}, at least Dart $MIN_DART is needed (Flutter 3.47.5)")
    fi
  fi

  if [[ -z "${DISPLAY:-}" && -z "${WAYLAND_DISPLAY:-}" && "$MODE" != check ]]; then
    problems+=("no graphical session (DISPLAY is empty): start it from a terminal on the desktop")
  fi

  if [[ ${#missing_packages[@]} -gt 0 ]]; then
    # Unique, in the order found.
    local unique=() seen=" "
    for package in "${missing_packages[@]}"; do
      [[ "$seen" == *" $package "* ]] && continue
      seen+="$package "
      unique+=("$package")
    done
    problems+=("packages missing: ${unique[*]}")
  fi

  if [[ ${#problems[@]} -gt 0 ]]; then
    log "Not ready:"
    local problem
    for problem in "${problems[@]}"; do
      echo "  - $problem"
    done
    if [[ ${#missing_packages[@]} -gt 0 ]]; then
      echo
      echo "  Install the packages with:"
      echo "    sudo apt install $APT_PACKAGES"
    fi
    return 1
  fi
  log "All tools there."
}

# Missing tools only stop a build; a start needs just the runtime ones.
if [[ "$MODE" != run ]]; then
  check_tools
  if [[ "$MODE" == check ]]; then
    exit 0
  fi
fi

mkdir -p "$DEV_DIR/logs" "$DEV_DIR/covers" "$DEV_DIR/config.d"

if [[ "$MODE" == build ]]; then
  VERSION="$(tr -d '[:space:]' < "$ROOT_DIR/VERSION")"

  log "Building backend (release, $BUILD_JOBS jobs; the first build takes long)..."
  (
    cd "$BACKEND_DIR"
    cargo build --release --jobs "$BUILD_JOBS" --target-dir "$BACKEND_TARGET_DIR"
  )

  # A copy, so that the GTK runner flutter create adds never lands in the
  # repository; the protobuf stubs in lib/ are used as they are.
  log "Staging frontend: $FRONTEND_STAGING_DIR"
  mkdir -p "$FRONTEND_STAGING_DIR"
  rsync -a --delete \
    --exclude=/build/ --exclude=/.dart_tool/ --exclude=/linux/ \
    "$FRONTEND_DIR/" "$FRONTEND_STAGING_DIR/"
  if [[ ! -d "$FRONTEND_STAGING_DIR/linux" ]]; then
    log "Adding the GTK runner..."
    (
      cd "$FRONTEND_STAGING_DIR"
      flutter create --platforms=linux --org de.carnine --project-name carnine_frontend .
    )
  fi

  log "Building frontend (release)..."
  (
    cd "$FRONTEND_STAGING_DIR"
    flutter pub get
    flutter build linux --release \
      --dart-define=CARNINE_VERSION="$VERSION" \
      --dart-define=CARNINE_BUILD_VERSION="$VERSION+linux"
  )
fi

if [[ ! -x "$BACKEND_BIN" || ! -x "$FRONTEND_BUNDLE/carnine_frontend" ]]; then
  log "ERROR: no build found; run $0 without --no-build first"
  exit 1
fi
for tool in ffmpeg ffprobe amixer; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    log "WARNING: $tool not found; music needs it (sudo apt install ffmpeg alsa-utils)"
  fi
done

# Map data: given, or found in the map folder. The map package names the map
# map.mbtiles and puts contours.mbtiles beside it, which the frontend reads
# by itself and which must never become the map.
# A missing map folder is no error here (find fails, and with pipefail the
# whole script would end without a word); the warnings below say what is
# missing.
first_file() {
  { find "$MAPS_DIR" -maxdepth 1 -type f -name "$1" ! -name contours.mbtiles 2>/dev/null || true; } | sort | head -n 1
}
MAP_TILES="${CARNINE_MAP_TILES:-}"
if [[ -z "$MAP_TILES" ]]; then
  if [[ -f "$MAPS_DIR/map.mbtiles" ]]; then
    MAP_TILES="$MAPS_DIR/map.mbtiles"
  else
    MAP_TILES="$(first_file '*.mbtiles')"
  fi
fi
NAMES_DATABASE="${CARNINE_NAMES_DATABASE:-$(first_file '*_names.db')}"
if [[ -z "$MAP_TILES" || ! -f "$MAP_TILES" ]]; then
  log "WARNING: no map found (put an .mbtiles file into $MAPS_DIR or set CARNINE_MAP_TILES); the map stays empty"
  MAP_TILES=""
fi
if [[ -z "$NAMES_DATABASE" || ! -f "$NAMES_DATABASE" ]]; then
  log "WARNING: no place names index found (*_names.db in $MAPS_DIR); place search stays off"
  NAMES_DATABASE=""
fi
MAP_REGION=""
# The file name says the region (hessen.mbtiles); the package's map.mbtiles
# does not.
if [[ -n "$MAP_TILES" && "$(basename "$MAP_TILES")" != map.mbtiles ]]; then
  MAP_REGION="$(basename "$MAP_TILES" .mbtiles)"
fi

# Music: the user's folder, else one sample song.
MEDIA_DIR="${CARNINE_MEDIA_DIR:-$HOME/Musik}"
if [[ ! -d "$MEDIA_DIR" ]]; then
  MEDIA_DIR="$DEV_DIR/media"
  mkdir -p "$MEDIA_DIR"
  if [[ -z "$(find "$MEDIA_DIR" -type f -print -quit)" ]]; then
    cp "$ROOT_DIR/resources/musik/1-Here We Go Now (Single Edit).mp3" "$MEDIA_DIR/"
  fi
fi

# An own position: the tour of the map package, else the one local_map ships,
# from the revision the frontend resolved (pub writes the hash with or without
# quotes). Without it the map has no position.
REPLAY_FILE="${CARNINE_REPLAY_FILE:-}"
if [[ -z "$REPLAY_FILE" && -f "$MAPS_DIR/GPS-Adnan-Tour.txt" ]]; then
  REPLAY_FILE="$MAPS_DIR/GPS-Adnan-Tour.txt"
fi
if [[ -z "$REPLAY_FILE" ]]; then
  LOCAL_MAP_REF="$(grep -A6 '^  local_map:' "$FRONTEND_STAGING_DIR/pubspec.lock" 2>/dev/null | sed -n 's/^ *resolved-ref: "\{0,1\}\([0-9a-f]*\)"\{0,1\}$/\1/p' || true)"
  REPLAY_FILE="${PUB_CACHE:-$HOME/.pub-cache}/git/flutter_local_map-$LOCAL_MAP_REF/scripts/GpsTest/GPS-Adnan-Tour.txt"
fi
POSITION_LINES='position_source = "none"'
if [[ -f "$REPLAY_FILE" ]]; then
  POSITION_LINES="position_source = \"replay\"
replay_file = \"$REPLAY_FILE\"
replay_loop = true"
else
  log "WARNING: replay tour not found ($REPLAY_FILE); the map has no own position"
fi

SOCKET_PATH="$DEV_DIR/carnine.sock"
{
  cat <<EOF
# Generated by run_linux.sh - edits are overwritten on the next start.
# Own settings go into config.d/*.toml beside this file.
[server]
socket_path = "$SOCKET_PATH"

[media]
database_path = "$DEV_DIR/media.sqlite3"
folders = ["$MEDIA_DIR"]
supported_formats = ["mp3", "flac", "ogg"]
rescan_on_start = true
resume_mode = "restore_paused"
cover_cache_dir = "$DEV_DIR/covers"

[audio]
volume_state_path = "$DEV_DIR/audio-volume"
navigation_interrupt = "pause_music"

[logging]
directory = "$DEV_DIR/logs"
level = "info"

[system]
metrics_interval_seconds = 30
disk_metrics_interval_seconds = 300
disk_paths = []

[voice]
enabled = false

[navigation]
$POSITION_LINES
map_region = "$MAP_REGION"
EOF
  if [[ -n "$NAMES_DATABASE" ]]; then
    echo "names_database = \"$NAMES_DATABASE\""
  fi
  cat <<EOF

# The "Technik" page without hardware: the demo chip keeps what is set.
[[controls]]
id = "interior_light"
name = "Innenlicht"
type = "switch"
chip = "demo"

[[controls]]
id = "work_light"
name = "Arbeitslicht"
type = "switch"
chip = "demo"

[[controls]]
id = "fan"
name = "Lüfter"
type = "slider"
chip = "demo"
EOF
} > "$DEV_DIR/config.toml"

BACKEND_PID=""
cleanup() {
  if [[ -n "$BACKEND_PID" ]]; then
    kill "$BACKEND_PID" 2>/dev/null || true
    wait "$BACKEND_PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT INT TERM

if [[ -S "$SOCKET_PATH" ]] && command -v fuser >/dev/null && fuser "$SOCKET_PATH" >/dev/null 2>&1; then
  log "ERROR: a backend is already running on $SOCKET_PATH"
  exit 1
fi
rm -f "$SOCKET_PATH"

log "Starting backend (log: $DEV_DIR/logs/)..."
# CARNINE_SOCKET_PATH/CARNINE_TCP_ADDRESS from the shell would win over the
# generated config, so both are dropped for this start.
env -u CARNINE_SOCKET_PATH -u CARNINE_TCP_ADDRESS \
  CARNINE_CONFIG="$DEV_DIR/config.toml" \
  "$BACKEND_BIN" > "$DEV_DIR/logs/backend-stdout.log" 2>&1 &
BACKEND_PID=$!
for _ in $(seq 1 100); do
  [[ -S "$SOCKET_PATH" ]] && break
  if ! kill -0 "$BACKEND_PID" 2>/dev/null; then
    log "ERROR: backend exited, see $DEV_DIR/logs/backend-stdout.log"
    exit 1
  fi
  sleep 0.2
done
if [[ ! -S "$SOCKET_PATH" ]]; then
  log "ERROR: backend socket did not appear: $SOCKET_PATH"
  exit 1
fi

frontend_env=(
  CARNINE_SOCKET_PATH="$SOCKET_PATH"
  CARNINE_LOG_PATH="$DEV_DIR/logs/frontend.log"
)
# An empty value would count as set and hide the frontend's own default.
if [[ -n "$MAP_TILES" ]]; then
  frontend_env+=(CARNINE_MAP_TILES="$MAP_TILES")
fi
log "Starting frontend (log: $DEV_DIR/logs/frontend.log)..."
env -u CARNINE_TCP_ADDRESS -u CARNINE_EMBEDDED -u CARNINE_MAP_TILES \
  "${frontend_env[@]}" "$FRONTEND_BUNDLE/carnine_frontend"
