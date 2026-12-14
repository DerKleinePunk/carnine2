#!/usr/bin/env bash
set -euo pipefail

# Runs the backend's CAN tests (reverse gear from CAN, #137) against a real
# vcan interface, without root: the script starts itself again in a user and
# network namespace of its own, where it may create vcan0. Nothing changes
# outside that namespace, and the interface is gone when the script ends.
#
#   resources/tools/can/vcan-test.sh            all tests of reverse_gear_can
#   resources/tools/can/vcan-test.sh <filter>   only those matching <filter>
#
# Needs the kernel modules vcan and can_raw (Debian, Raspberry Pi OS and the
# WSL kernel have them). If creating vcan0 fails, load it once:
#   sudo modprobe vcan
#
# With CARNINE_VCAN naming an interface that is already up (the CI sets one up
# with sudo, where user namespaces are restricted), the tests run against it
# directly.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
BACKEND_DIR="$ROOT_DIR/src/backend"

if [[ -n "${CARNINE_VCAN:-}" ]]; then
  cd "$BACKEND_DIR"
  exec cargo test --bin carnine-backend "${1:-reverse_gear_can}" -- --include-ignored
fi

if [[ "${1:-}" != "--in-namespace" ]]; then
  exec unshare --user --map-root-user --net "${BASH_SOURCE[0]}" --in-namespace "$@"
fi
shift
FILTER="${1:-reverse_gear_can}"

if ! ip link add vcan0 type vcan 2>/dev/null; then
  echo "vcan-test: cannot create vcan0; load the module once: sudo modprobe vcan" >&2
  exit 1
fi
ip link set vcan0 up

cd "$BACKEND_DIR"
CARNINE_VCAN=vcan0 cargo test --bin carnine-backend "$FILTER" -- --include-ignored
