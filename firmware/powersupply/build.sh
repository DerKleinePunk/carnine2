#!/usr/bin/env bash
set -euo pipefail

# Builds the power supply firmware into build/ (RaspberryPower.bin for the
# Windows flashing tool, .hex for avrdude). Uses the installed avr-gcc, or a
# Debian container with gcc-avr when there is none:
#
#   ./build.sh            # build
#   ./build.sh clean      # remove build/
#   ./build.sh test       # host tests (tests/firmware_test.c), needs only cc
#
# CONTAINER_TOOL picks the container runtime (default: podman, then docker).
# With podman-remote the directory must be visible to the podman machine,
# which for this repository under /mnt/wsl it is.

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
IMAGE="docker.io/library/debian:trixie-slim"

if [[ "${1:-}" == "test" ]]; then
  exec make -C "$DIR" test
fi

if command -v avr-gcc >/dev/null 2>&1; then
  exec make -C "$DIR" "$@"
fi

tool="${CONTAINER_TOOL:-}"
if [[ -z "$tool" ]]; then
  for candidate in podman podman-remote-static-linux_amd64 docker; do
    if command -v "$candidate" >/dev/null 2>&1; then
      tool="$candidate"
      break
    fi
  done
fi
if [[ -z "$tool" ]]; then
  echo "ERROR: neither avr-gcc nor a container runtime found." >&2
  echo "Install: sudo apt install gcc-avr avr-libc binutils-avr make" >&2
  exit 1
fi

echo "avr-gcc not installed, building in $IMAGE with $tool"
# The arguments go to make as they are; make's exit status is the script's,
# and build/ goes back to the user either way (#373).
# shellcheck disable=SC2016 # expanded in the container, not here
"$tool" run --rm -v "$DIR:/src" -w /src -e "OWNER=$(id -u):$(id -g)" "$IMAGE" sh -c '
  set -e
  apt-get update -qq >/dev/null
  apt-get install -y -qq --no-install-recommends gcc-avr avr-libc binutils-avr make >/dev/null
  status=0
  make "$@" || status=$?
  chown -R "$OWNER" build 2>/dev/null || true
  exit "$status"
' sh "$@"
