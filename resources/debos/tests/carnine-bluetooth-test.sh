#!/bin/sh
# Tests for carnine-bluetooth.sh on a scratch root file system; no root needed.

set -eu

SCRIPT="$(cd "$(dirname "$0")/.." && pwd)/carnine-bluetooth.sh"
failures=0

check() {
    if [ "$2" != "$3" ]; then
        echo "FAIL: $1: expected '$3', got '$2'"
        failures=$((failures + 1))
    else
        echo "ok: $1"
    fi
}

# A root file system as the recipe has it before the script: bluez's
# main.conf (shortened, same layout as 5.82: keys commented out in
# [General], other sections after it), the packages, the backend unit.
tree() {
    root=$(mktemp -d)
    mkdir -p "$root/etc/bluetooth" "$root/var/lib/dpkg" "$root/boot/firmware" \
        "$root/usr/lib/systemd/system"
    cat > "$root/etc/bluetooth/main.conf" << '__EOF__'
[General]

# Default adapter name
# Defaults to 'BlueZ X.YZ'
#Name = BlueZ

# Default device class. Only the major and minor device class bits are
# considered. Defaults to '0x000000'.
#Class = 0x000100

# How long to stay in discoverable mode before going back to non-discoverable
#DiscoverableTimeout = 0

#AlwaysPairable = false
#PairableTimeout = 0
#ControllerMode = dual
#Privacy = off
#JustWorksRepairing = never
#SecureConnections = on

[BR]
#PageScanType =

[Policy]
# Name = not a General key, must stay
#AutoEnable=true
__EOF__
    for package in bluez bluez-alsa-utils libasound2-plugin-bluez firmware-realtek zlib1g; do
        printf 'Package: %s\nStatus: install ok installed\nVersion: 1\n\n' "$package"
    done > "$root/var/lib/dpkg/status"
    printf '%s\n' '[all]' 'dtparam=i2c_arm=on' > "$root/boot/firmware/config.txt"
    printf '%s\n' '[Unit]' 'After=network.target bluetooth.service' \
        'Wants=network.target bluetooth.service' > "$root/usr/lib/systemd/system/carnine-backend.service"
    echo "$root"
}

result() {
    if sh "$SCRIPT" "$@" > /dev/null 2>&1; then echo passes; else echo stops; fi
}

# General value as the script's check reads it, straight from the file.
value() {
    awk -v key="$2" '
        /^\[/ { in_general = ($0 == "[General]"); next }
        in_general && $0 ~ ("^" key " = ") { sub(/^[^=]*= /, ""); print }
    ' "$1/etc/bluetooth/main.conf" | tr '\n' ' '
}

# apply, then check: everything in place.
root=$(tree)
sh "$SCRIPT" apply "$root"
check "check passes after apply" "$(result check "$root")" passes
check "SecureConnections on, once" "$(value "$root" SecureConnections)" "on "
check "Name carnine" "$(value "$root" Name)" "carnine "
check "class car audio" "$(value "$root" Class)" "0x240420 "
check "not visible on its own" "$(value "$root" DiscoverableTimeout)" "120 "
check "not pairable on its own" "$(value "$root" AlwaysPairable)" "false "
check "JustWorksRepairing never" "$(value "$root" JustWorksRepairing)" "never "
check "other sections untouched" "$(sed -n '/^\[Policy\]/,$p' "$root/etc/bluetooth/main.conf" | tr '\n' '|')" \
    "[Policy]|# Name = not a General key, must stay|#AutoEnable=true|"
check "comments kept" "$(grep -c '^# Default adapter name' "$root/etc/bluetooth/main.conf")" 1
check "aplay masked" "$(readlink "$root/etc/systemd/system/bluealsa-aplay.service")" /dev/null
check "bluealsa only a2dp-sink" "$(grep ^ExecStart= "$root/etc/systemd/system/bluealsa.service.d/carnine.conf" | tr '\n' '|')" \
    "ExecStart=|ExecStart=/usr/bin/bluealsa -S -p a2dp-sink|"
check "bluetoothd without sap" "$(grep ^ExecStart= "$root/etc/systemd/system/bluetooth.service.d/carnine.conf" | tr '\n' '|')" \
    "ExecStart=|ExecStart=/usr/libexec/bluetooth/bluetoothd --noplugin=sap|"
check "unblock unit enabled" "$(readlink "$root/etc/systemd/system/bluetooth.target.wants/carnine-bluetooth-unblock.service")" \
    ../carnine-bluetooth-unblock.service
check "builtin WLAN untouched" "$(grep -c disable-wifi "$root/boot/firmware/config.txt" || true)" 0
check "no wlan.conf without the stick" "$(test -e "$root/etc/carnine/wlan.conf" && echo made || echo none)" none

# Applying twice changes nothing.
before=$(cat "$root/etc/bluetooth/main.conf")
sh "$SCRIPT" apply "$root"
check "apply twice: main.conf the same" "$(cat "$root/etc/bluetooth/main.conf")" "$before"

# A key set already (uncommented, other value) is replaced, not doubled; a
# key the file lacks is added to [General].
root=$(tree)
sed -i 's/^#SecureConnections = on/SecureConnections = only/; /PairableTimeout/d' "$root/etc/bluetooth/main.conf"
printf '%s\n' 'Privacy = off' >> "$root/etc/bluetooth/main.conf"
sh "$SCRIPT" apply "$root"
check "set key replaced" "$(value "$root" SecureConnections)" "on "
check "missing key added" "$(value "$root" PairableTimeout)" "120 "
check "same key in another section untouched" "$(grep -c '^Privacy = off$' "$root/etc/bluetooth/main.conf")" 1
check "check passes" "$(result check "$root")" passes

# A key set twice in [General] ends up once.
root=$(tree)
sed -i 's/^#Privacy = off/Privacy = off\nPrivacy = network/' "$root/etc/bluetooth/main.conf"
sh "$SCRIPT" apply "$root"
check "a doubled key ends up once" "$(value "$root" Privacy)" "device "

check "an extra argument stops" "$(result apply "$(tree)" stick)" stops
check "unknown mode stops" "$(result prepare "$(tree)")" stops
root=$(tree)
rm "$root/etc/bluetooth/main.conf"
check "apply without main.conf stops" "$(result apply "$root")" stops

# check: every part on its own.
broken() { # description, command to break it
    root=$(tree)
    sh "$SCRIPT" apply "$root"
    (cd "$root" && eval "$2")
    check "check stops: $1" "$(result check "$root")" stops
}
broken "SecureConnections only (#327)" "sed -i 's/^SecureConnections = on/SecureConnections = only/' etc/bluetooth/main.conf"
broken "SecureConnections off" "sed -i 's/^SecureConnections = on/SecureConnections = off/' etc/bluetooth/main.conf"
broken "AlwaysPairable true" "sed -i 's/^AlwaysPairable = false/AlwaysPairable = true/' etc/bluetooth/main.conf"
broken "DiscoverableTimeout 0" "sed -i 's/^DiscoverableTimeout = 120/DiscoverableTimeout = 0/' etc/bluetooth/main.conf"
broken "a key only in another section" "sed -i '/^Class = /d' etc/bluetooth/main.conf && echo 'Class = 0x240420' >> etc/bluetooth/main.conf"
broken "main.conf missing" "rm etc/bluetooth/main.conf"
broken "sap plugin back" "sed -i 's/ --noplugin=sap//' etc/systemd/system/bluetooth.service.d/carnine.conf"
broken "bluealsa as source too" "sed -i 's/-p a2dp-sink/-p a2dp-source -p a2dp-sink/' etc/systemd/system/bluealsa.service.d/carnine.conf"
broken "aplay not masked" "rm etc/systemd/system/bluealsa-aplay.service"
broken "unblock unit missing" "rm etc/systemd/system/carnine-bluetooth-unblock.service"
broken "unblock unit not enabled" "rm etc/systemd/system/bluetooth.target.wants/carnine-bluetooth-unblock.service"
broken "bluez-alsa-utils missing" "sed -i 's/^Package: bluez-alsa-utils/Package: other/' var/lib/dpkg/status"
broken "plugin package only configured" "sed -i '/^Package: libasound2-plugin-bluez/{n;s/install ok installed/deinstall ok config-files/}' var/lib/dpkg/status"
broken "firmware-realtek missing" "sed -i 's/^Package: firmware-realtek/Package: other/' var/lib/dpkg/status"
broken "backend unit without Wants" "sed -i 's/^Wants=.*/Wants=network.target/' usr/lib/systemd/system/carnine-backend.service"
broken "backend unit requires bluetooth" "echo 'Requires=bluetooth.service' >> usr/lib/systemd/system/carnine-backend.service"
broken "backend unit missing" "rm usr/lib/systemd/system/carnine-backend.service"
broken "built-in WLAN disabled" "echo dtoverlay=disable-wifi >> boot/firmware/config.txt"
broken "BAND=5 as default" "mkdir -p etc/carnine && echo BAND=5 > etc/carnine/wlan.conf"

root=$(tree)
sh "$SCRIPT" apply "$root"
sed -i 's/^SecureConnections = on/SecureConnections = only/' "$root/etc/bluetooth/main.conf"
message=$(sh "$SCRIPT" check "$root" 2>&1 || true)
case "$message" in
*"main.conf [General] SecureConnections is 'only', not 'on'"*) check "says which key is wrong" ok ok ;;
*) check "says which key is wrong" "$message" "SecureConnections" ;;
esac

if [ "$failures" -ne 0 ]; then
    echo "$failures failure(s)"
    exit 1
fi
echo "all passed"
