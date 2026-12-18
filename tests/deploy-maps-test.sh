#!/bin/sh
# Tests for deploy_maps.sh with stand-ins for ssh and rsync, which log what
# they would do; no device needed.

set -eu

SCRIPT="$(cd "$(dirname "$0")/.." && pwd)/deploy_maps.sh"
failures=0

# Source folders for Hessen and DACH with small files and their SHA256SUMS.
setup() {
    tree=$(mktemp -d)
    maps="$tree/carnine-maps"
    mkdir -p "$maps/germany" "$maps/dach"
    for file in hessen.mbtiles GPS-Adnan-Tour.txt valhalla_tiles.tar germany/hessen_names.db \
        germany_names.db dach/dach.mbtiles dach/dach_names.db dach/valhalla_tiles.tar; do
        printf '%s\n' "$file" > "$maps/$file"
    done
    (cd "$maps" && sha256sum hessen.mbtiles GPS-Adnan-Tour.txt valhalla_tiles.tar germany_names.db > SHA256SUMS)
    (cd "$maps/germany" && sha256sum hessen_names.db > SHA256SUMS)
    (cd "$maps/dach" && sha256sum dach.mbtiles dach_names.db valhalla_tiles.tar > SHA256SUMS)
    # The fake ssh answers the space query with FAKE_FREE and FAKE_OLD (4)
    # old sizes of 0, and logs every other command with what it gets on stdin.
    cat > "$tree/fake-ssh" <<EOF
#!/bin/sh
case "\$2" in
    "sudo df"*) echo "\${FAKE_FREE:-100000000}"; i=0; while [ "\$i" -lt "\${FAKE_OLD:-4}" ]; do echo 0; i=\$((i + 1)); done; exit 0 ;;
esac
echo "ssh \$*" >> "$tree/ssh.log"
if [ "\$2" = bash ]; then
    # The device script runs here, with a stand-in for sudo.
    shift 2
    tee -a "$tree/ssh.log" | PATH="$tree/device-bin:\$PATH" bash "\$@"
fi
EOF
    # $5 and $last belong to the generated script, not to this one. The copy
    # of the file named in FAKE_RSYNC_FAIL breaks off like a dropped link.
    # shellcheck disable=SC2016
    printf '#!/bin/sh\nfor last; do :; done\necho "rsync $(basename "$5") $last" >> "%s/rsync.log"\necho "$*" >> "%s/rsync-args.log"\n[ "$(basename "$5")" != "${FAKE_RSYNC_FAIL:-}" ] || exit 12\n' "$tree" "$tree" > "$tree/fake-rsync"
    # sudo on the device: logs the command; grep, sed and test work on the
    # drop-in under $tree/etc; the command named in FAKE_SUDO_FAIL fails.
    mkdir -p "$tree/device-bin" "$tree/etc/carnine/config.d"
    printf '[navigation]\nmap_region = "DACH"\n' > "$tree/etc/carnine/config.d/10-navigation.toml"
    cat > "$tree/device-bin/sudo" <<EOF
#!/bin/bash
echo "sudo \$*" >> "$tree/sudo.log"
[ "\$1" != "\${FAKE_SUDO_FAIL:-}" ] || exit 1
case "\$1" in
    grep|sed|test) args=(); for arg; do args+=("\${arg//\/etc\/carnine/$tree/etc/carnine}"); done; exec "\${args[@]}" ;;
    systemctl) [ "\$2" != --no-pager ] || echo active ;;
esac
exit 0
EOF
    chmod +x "$tree/fake-ssh" "$tree/fake-rsync" "$tree/device-bin/sudo"
    : > "$tree/ssh.log"
    : > "$tree/rsync.log"
    : > "$tree/rsync-args.log"
    : > "$tree/sudo.log"
}

run() {
    status=0
    CARNINE_MAPS_DIR="$maps" CARNINE_SSH="$tree/fake-ssh" CARNINE_RSYNC="$tree/fake-rsync" \
        bash "$SCRIPT" "$@" > "$tree/out.log" 2>&1 || status=$?
}

check() {
    if [ "$2" != "$3" ]; then
        echo "FAIL: $1: expected '$3', got '$2'"
        sed 's/^/    | /' "$tree/out.log"
        failures=$((failures + 1))
    else
        echo "ok: $1"
    fi
}

# Hessen is the default, with the names database that belongs to its tiles.
setup
run pi@device
check "Hessen deploys" "$status" "0"
check "Hessen copies" "$(cat "$tree/rsync.log")" "$(printf '%s\n' \
    "rsync hessen.mbtiles pi@device:/var/lib/carnine/maps/map.mbtiles" \
    "rsync hessen_names.db pi@device:/var/lib/carnine/maps/germany_names.db" \
    "rsync GPS-Adnan-Tour.txt pi@device:/var/lib/carnine/maps/GPS-Adnan-Tour.txt" \
    "rsync valhalla_tiles.tar pi@device:/var/lib/valhalla/valhalla_tiles.tar")"
check "Hessen sets map_region" "$(grep -c '^ssh pi@device bash -s -- 1 Hessen$' "$tree/ssh.log")" "1"
check "Hessen: map_region set in the drop-in" "$(grep -c '^map_region = "Hessen"$' "$tree/etc/carnine/config.d/10-navigation.toml")" "1"
# The services run on during the copy and are stopped only for the moment
# the old -wal/-shm go, after the last copy (#374).
check "services restarted once, after the copy" "$(grep -E 'systemctl (stop|restart|start)|rm -f' "$tree/sudo.log")" "$(printf '%s\n' \
    "sudo systemctl stop carnine-frontend.service carnine-backend.service" \
    "sudo rm -f /var/lib/carnine/maps/germany_names.db-wal /var/lib/carnine/maps/germany_names.db-shm" \
    "sudo systemctl restart valhalla.service carnine-backend.service carnine-frontend.service")"
check "an interrupted copy stays out of the way" "$(grep -c -- '--partial-dir=.rsync-partial' "$tree/rsync-args.log")" "4"
check "no copy under the destination name" "$(grep -c -- '--partial ' "$tree/rsync-args.log")" "0"
check "Hessen checksums checked" "$(grep -c 'checking' "$tree/out.log")" "4"
rm -rf "$tree"

# --dach takes everything but the tour from the DACH folder.
setup
run pi@device --dach
check "DACH deploys" "$status" "0"
check "DACH copies" "$(cat "$tree/rsync.log")" "$(printf '%s\n' \
    "rsync dach.mbtiles pi@device:/var/lib/carnine/maps/map.mbtiles" \
    "rsync dach_names.db pi@device:/var/lib/carnine/maps/germany_names.db" \
    "rsync GPS-Adnan-Tour.txt pi@device:/var/lib/carnine/maps/GPS-Adnan-Tour.txt" \
    "rsync valhalla_tiles.tar pi@device:/var/lib/valhalla/valhalla_tiles.tar")"
check "DACH routing tiles from the DACH folder" "$(grep -c 'dach/valhalla_tiles.tar, checking' "$tree/out.log")" "1"
check "DACH sets map_region" "$(grep -c '^ssh pi@device bash -s -- 1 DACH$' "$tree/ssh.log")" "1"
rm -rf "$tree"

# Contour lines next to the DACH map go beside map.mbtiles, owned by carnine.
setup
printf 'contours\n' > "$maps/dach/contours.mbtiles"
FAKE_OLD=5 run pi@device --dach
check "DACH with contour lines deploys" "$status" "0"
check "contour lines copied last" "$(tail -n 1 "$tree/rsync.log")" \
    "rsync contours.mbtiles pi@device:/var/lib/carnine/maps/contours.mbtiles"
check "contour lines get carnine's rights" "$(grep -c 'chown carnine:carnine /var/lib/carnine/maps/contours.mbtiles' "$tree/ssh.log")" "1"
rm -rf "$tree"

# A file that does not match its SHA256SUMS stops everything before the device.
setup
printf 'changed\n' >> "$maps/dach/dach.mbtiles"
run pi@device --dach
check "bad checksum fails" "$status" "1"
check "bad checksum: nothing copied" "$(cat "$tree/rsync.log")" ""
check "bad checksum: device untouched" "$(cat "$tree/ssh.log")" ""
rm -rf "$tree"

# Too little room on the device: no service is stopped, nothing copied.
setup
FAKE_FREE=10 run pi@device
check "too little room fails" "$status" "1"
check "too little room: message" "$(grep -c 'GB free' "$tree/out.log")" "1"
check "too little room: services untouched" "$(cat "$tree/ssh.log")" ""
check "too little room: nothing copied" "$(cat "$tree/rsync.log")" ""
rm -rf "$tree"

# A missing file is named.
setup
rm "$maps/dach/dach_names.db"
run pi@device --dach
check "missing file fails" "$(grep -c 'not found: .*dach_names.db' "$tree/out.log")" "1"
rm -rf "$tree"

# --no-restart leaves the services alone.
setup
run pi@device --no-restart
check "--no-restart deploys" "$status" "0"
check "--no-restart: no stop" "$(grep -c 'systemctl' "$tree/sudo.log")" "0"
check "--no-restart passed on" "$(grep -c '^ssh pi@device bash -s -- 0 Hessen$' "$tree/ssh.log")" "1"
rm -rf "$tree"

# A link that drops during the copy leaves the services running (#374).
setup
FAKE_RSYNC_FAIL=GPS-Adnan-Tour.txt run pi@device
check "dropped link fails" "$status" "12"
check "dropped link: services never stopped" "$(cat "$tree/ssh.log" "$tree/sudo.log" | grep -c 'systemctl')" "0"
check "dropped link: says how to go on" "$(grep -c 'Run it again' "$tree/out.log")" "1"
rm -rf "$tree"

# A drop-in without a map_region line: said, nothing stopped (#374).
setup
printf '[navigation]\n' > "$tree/etc/carnine/config.d/10-navigation.toml"
run pi@device
check "no map_region line fails" "$status" "1"
check "no map_region line: message" "$(grep -c 'no map_region line' "$tree/out.log")" "1"
check "no map_region line: services untouched" "$(grep -c 'systemctl' "$tree/sudo.log")" "0"
rm -rf "$tree"

# A missing drop-in: said, nothing stopped (#374).
setup
rm "$tree/etc/carnine/config.d/10-navigation.toml"
run pi@device
check "missing drop-in fails" "$status" "1"
check "missing drop-in: message" "$(grep -c '10-navigation.toml is missing' "$tree/out.log")" "1"
check "missing drop-in: services untouched" "$(grep -c 'systemctl' "$tree/sudo.log")" "0"
rm -rf "$tree"

# A failure while the services are stopped starts them again.
setup
FAKE_SUDO_FAIL='rm' run pi@device
check "failure while stopped fails" "$status" "1"
check "failure while stopped: services started again" "$(tail -n 1 "$tree/sudo.log")" \
    "sudo systemctl start valhalla.service carnine-backend.service carnine-frontend.service"
rm -rf "$tree"

if [ "$failures" -ne 0 ]; then
    echo "$failures failure(s)"
    exit 1
fi
echo "all deploy_maps tests passed"
