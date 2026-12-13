#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TARGET="${1:-pi@carnine-pc}"
BACKEND_PACKAGE="$ROOT_DIR/resources/debos/carnine-backend.deb"
FRONTEND_PACKAGE="$ROOT_DIR/resources/debos/carnine-frontend.deb"
RUNTIME_CONFIG="$ROOT_DIR/resources/config/carnine.toml"
REMOTE_DIR="/tmp/carnine-deploy-$$"

for package in "$BACKEND_PACKAGE" "$FRONTEND_PACKAGE" "$RUNTIME_CONFIG"; do
  [[ -f "$package" ]] || {
    echo "ERROR: Debian package not found: $package" >&2
    echo "Run ./build_pi.sh first." >&2
    exit 1
  }
done

command -v ssh >/dev/null || { echo "ERROR: ssh is required" >&2; exit 1; }
command -v scp >/dev/null || { echo "ERROR: scp is required" >&2; exit 1; }

echo "Backend package version: $(dpkg-deb -f "$BACKEND_PACKAGE" Version)"
echo "Frontend package version: $(dpkg-deb -f "$FRONTEND_PACKAGE" Version)"

echo "Transferring Debian packages to $TARGET..."
ssh "$TARGET" mkdir -p "$REMOTE_DIR"
scp "$BACKEND_PACKAGE" "$FRONTEND_PACKAGE" "$RUNTIME_CONFIG" "$TARGET:$REMOTE_DIR/"

echo "Stopping Carnine services, installing packages and restarting services..."
ssh "$TARGET" bash -s -- "$REMOTE_DIR" <<'REMOTE_SCRIPT'
set -euo pipefail
REMOTE_DIR="$1"

cleanup() {
  rm -rf "$REMOTE_DIR"
}
trap cleanup EXIT

restart_services() {
  sudo systemctl start carnine-backend.service carnine-frontend.service
}
trap restart_services ERR

sudo systemctl stop carnine-frontend.service carnine-backend.service
# The config goes in first: installing the packages already starts the
# backend, and the start at the end does not restart a running service, so a
# config installed afterwards was only read at the next restart.
sudo install -o root -g carnine -m 0660 "$REMOTE_DIR/carnine.toml" /etc/carnine/config.toml
# --force-confnew: git is the source of truth for unit files. Without this,
# dpkg silently keeps a locally-modified conffile (e.g. from live debugging on
# the device) instead of installing the packaged version, which can leave the
# service running with stale/incompatible systemd unit settings.
# apt-get rather than dpkg -i so new runtime dependencies (e.g. seatd for
# ivi-homescreen) are pulled in instead of leaving the packages half-configured.
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y \
  -o Dpkg::Options::=--force-confnew \
  "$REMOTE_DIR/carnine-backend.deb" "$REMOTE_DIR/carnine-frontend.deb"
# /etc/asound.conf is left alone: with the image variant hdmi-ac3 it is the
# image's AC-3 chain (resources/debos/carnine-audio-output.sh, #336).
sudo systemctl daemon-reload
restart_services
trap - ERR

sudo systemctl --no-pager --full status carnine-backend.service carnine-frontend.service
REMOTE_SCRIPT

echo "Deployment completed successfully."