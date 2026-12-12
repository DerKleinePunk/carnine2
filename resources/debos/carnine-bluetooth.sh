#!/bin/sh
# Bluetooth for music from the phone (#225, A2DP sink + AVRCP) in the image's
# root file system, and the check of it at the end of the build.
# Plan: flutter_local_map docs/plan-musik-vom-handy.md, "Was ins Image muss".
#
#   apply ROOT  sets it up
#   check ROOT  stops the build when a part is missing or changed
#
# What it sets:
# - /etc/bluetooth/main.conf [General]: dual mode, Secure Connections on
#   (not "only": with "only" the kernel refuses the LE keys a phone sends
#   over BR/EDR after the classic pairing (CTKD, no SC bit there, which is
#   allowed), and a new phone hangs at "pairing", #327), no Just Works
#   re-pairing, private address, never pairable or visible on
#   its own (the backend opens a pairing window), visible for at most 120 s,
#   name "carnine", class 0x240420 (audio/video, car audio). bluez 5.82 reads
#   no drop-in folder, so the keys are set in the file itself.
# - bluetoothd without the SIM Access plugin (sap), which bluez offers as
#   shipped; a paired phone may only send A2DP sound and speak AVRCP.
# - bluealsa only as A2DP sink (Debian starts it as source and sink).
# - bluealsa-aplay masked: it would open the sound card, which belongs to the
#   backend (no dmix on vc4-hdmi); the backend reads the bluealsa PCM itself.
# - carnine-bluetooth-unblock.service: unblocks Bluetooth (rfkill) before
#   bluetoothd starts, after systemd-rfkill restored the saved state. WLAN is
#   left as it is; carnine-wlan unblocks it when it sets up a network.
# - The WLAN stick (RTL8822BU, firmware-realtek) is only installed. The
#   built-in WLAN stays on and carnine-wlan's band stays "any": switching to
#   the stick (dtoverlay=disable-wifi, BAND=5) is a description for the
#   user, not an image default (Michael 2026-12-04). The check stops an image
#   that has either set.
#
# Runs on the build host on ROOT; nothing of the arm64 tree is executed.
# Tests: tests/carnine-bluetooth-test.sh

set -eu

usage() {
    echo "usage: carnine-bluetooth.sh apply|check ROOT" >&2
    exit 2
}

[ $# -eq 2 ] || usage
mode=$1
root=$2

MAIN_CONF="$root/etc/bluetooth/main.conf"
BLUETOOTHD_DROPIN="$root/etc/systemd/system/bluetooth.service.d/carnine.conf"
BLUEALSA_DROPIN="$root/etc/systemd/system/bluealsa.service.d/carnine.conf"
APLAY_MASK="$root/etc/systemd/system/bluealsa-aplay.service"
UNBLOCK_UNIT="$root/etc/systemd/system/carnine-bluetooth-unblock.service"
UNBLOCK_WANTS="$root/etc/systemd/system/bluetooth.target.wants/carnine-bluetooth-unblock.service"
CONFIG_TXT="$root/boot/firmware/config.txt"
WLAN_CONF="$root/etc/carnine/wlan.conf"
DISABLE_WIFI="dtoverlay=disable-wifi"

# [General] keys, "key value" per line.
GENERAL='ControllerMode dual
SecureConnections on
JustWorksRepairing never
Privacy device
AlwaysPairable false
DiscoverableTimeout 120
PairableTimeout 120
Name carnine
Class 0x240420'

BLUETOOTHD_EXEC="ExecStart=/usr/libexec/bluetooth/bluetoothd --noplugin=sap"
BLUEALSA_EXEC="ExecStart=/usr/bin/bluealsa -S -p a2dp-sink"
PACKAGES="bluez bluez-alsa-utils libasound2-plugin-bluez firmware-realtek"

fail() {
    echo "ERROR: bluetooth: $*" >&2
    exit 1
}

# Sets KEY = VALUE in [General]: replaces the first line of the key there,
# commented out or not, drops further ones, and adds it right below the
# section header when the file has none.
set_general() {
    awk -v key="$1" -v value="$2" '
        function is_key(line) {
            return line ~ ("^[[:space:]]*#?[[:space:]]*" key "[[:space:]]*=")
        }
        /^[[:space:]]*\[/ {
            if (in_general && !done) { print key " = " value; done = 1 }
            in_general = ($0 ~ /^[[:space:]]*\[General\]/)
            print
            next
        }
        in_general && is_key($0) {
            if (!done) { print key " = " value; done = 1 }
            next
        }
        { print }
        END { if (in_general && !done) print key " = " value }
    ' "$MAIN_CONF" > "$MAIN_CONF.new"
    mv "$MAIN_CONF.new" "$MAIN_CONF"
}

# The value of KEY in [General], empty when it is not set there.
general_value() {
    awk -v key="$1" '
        /^[[:space:]]*\[/ { in_general = ($0 ~ /^[[:space:]]*\[General\]/); next }
        in_general && $0 ~ ("^[[:space:]]*" key "[[:space:]]*=") {
            sub(/^[^=]*=[[:space:]]*/, ""); sub(/[[:space:]]+$/, ""); print; exit
        }
    ' "$MAIN_CONF"
}

installed() {
    awk -v package="$1" '
        /^Package: / { in_package = ($2 == package) }
        /^$/ { in_package = 0 }
        in_package && /^Status: install ok installed/ { found = 1 }
        END { exit !found }
    ' "$root/var/lib/dpkg/status"
}

apply() {
    [ -f "$MAIN_CONF" ] || fail "$MAIN_CONF missing (bluez not installed?)"
    grep -q '^[[:space:]]*\[General\]' "$MAIN_CONF" || fail "$MAIN_CONF has no [General] section"
    printf '%s\n' "$GENERAL" | while read -r key value; do
        set_general "$key" "$value"
    done

    mkdir -p "$(dirname "$BLUETOOTHD_DROPIN")" "$(dirname "$BLUEALSA_DROPIN")" "$(dirname "$UNBLOCK_WANTS")"
    printf '%s\n' '# CarNine (#225): without the SIM Access plugin.' \
        '[Service]' 'ExecStart=' "$BLUETOOTHD_EXEC" > "$BLUETOOTHD_DROPIN"
    printf '%s\n' '# CarNine (#225): only A2DP sink; the backend reads the PCM.' \
        '[Service]' 'ExecStart=' "$BLUEALSA_EXEC" > "$BLUEALSA_DROPIN"
    ln -sfn /dev/null "$APLAY_MASK"

    cat > "$UNBLOCK_UNIT" << '__EOF__'
# CarNine (#225): Bluetooth unblocked before bluetoothd, WLAN left alone.
[Unit]
Description=Unblock Bluetooth for CarNine
After=systemd-rfkill.service
Before=bluetooth.service

[Service]
Type=oneshot
ExecStart=/usr/sbin/rfkill unblock bluetooth

[Install]
WantedBy=bluetooth.target
__EOF__
    ln -sfn ../carnine-bluetooth-unblock.service "$UNBLOCK_WANTS"

}

check() {
    errors=0
    problem() {
        echo "ERROR: bluetooth: $*" >&2
        errors=$((errors + 1))
    }
    [ -f "$root/var/lib/dpkg/status" ] || fail "no dpkg status in $root"
    for package in $PACKAGES; do
        installed "$package" || problem "package $package is not installed"
    done
    if [ -f "$MAIN_CONF" ]; then
        printf '%s\n' "$GENERAL" | {
            bad=0
            while read -r key value; do
                got=$(general_value "$key")
                if [ "$got" != "$value" ]; then
                    echo "ERROR: bluetooth: main.conf [General] $key is '$got', not '$value'" >&2
                    bad=1
                fi
            done
            exit "$bad"
        } || errors=$((errors + 1))
    else
        problem "$MAIN_CONF missing"
    fi
    grep -qx "$BLUETOOTHD_EXEC" "$BLUETOOTHD_DROPIN" 2> /dev/null ||
        problem "bluetoothd drop-in without '--noplugin=sap'"
    grep -qx "$BLUEALSA_EXEC" "$BLUEALSA_DROPIN" 2> /dev/null ||
        problem "bluealsa drop-in not 'a2dp-sink' only"
    [ "$(readlink "$APLAY_MASK" 2> /dev/null)" = /dev/null ] ||
        problem "bluealsa-aplay.service is not masked"
    grep -q '^ExecStart=/usr/sbin/rfkill unblock bluetooth$' "$UNBLOCK_UNIT" 2> /dev/null ||
        problem "carnine-bluetooth-unblock.service missing"
    [ -L "$UNBLOCK_WANTS" ] || problem "carnine-bluetooth-unblock.service is not enabled"
    backend_unit="$root/usr/lib/systemd/system/carnine-backend.service"
    if [ -f "$backend_unit" ]; then
        grep -q '^Wants=.*bluetooth\.service' "$backend_unit" ||
            problem "carnine-backend.service does not want bluetooth.service"
        grep -q '^Requires=.*bluetooth' "$backend_unit" &&
            problem "carnine-backend.service requires bluetooth (must run without it)"
    else
        problem "carnine-backend.service missing"
    fi
    # The built-in WLAN stays as it is (see above).
    if [ -f "$CONFIG_TXT" ] && grep -qx "$DISABLE_WIFI" "$CONFIG_TXT"; then
        problem "config.txt has $DISABLE_WIFI; the stick is not an image default"
    fi
    band=$(sed -n 's/^BAND=//p' "$WLAN_CONF" 2> /dev/null | tail -n 1)
    [ -z "$band" ] || problem "$WLAN_CONF sets BAND=$band; the stick is not an image default"
    [ "$errors" -eq 0 ] || exit 1
    echo "bluetooth: A2DP sink set up, built-in WLAN unchanged"
}

case "$mode" in
apply) apply ;;
check) check ;;
*) usage ;;
esac
