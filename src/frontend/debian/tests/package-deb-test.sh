#!/bin/sh
# Tests package-deb.sh with a stand-in bundle: the start order and the boot
# logo handover in the finished .deb.
#
#   sh src/frontend/debian/tests/package-deb-test.sh
# The checks are evaluated later, so their variables stay in single quotes.
# shellcheck disable=SC2016,SC2034
set -eu

script="$(cd "$(dirname "$0")/../.." && pwd)/package-deb.sh"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failures=0

check() {
  if eval "$2"; then
    echo "ok   $1"
  else
    echo "FAIL $1"
    failures=$((failures + 1))
  fi
}

mkdir -p "$work/bundle/lib"
printf '#!/bin/sh\n' > "$work/bundle/homescreen"
chmod 0755 "$work/bundle/homescreen"
echo licences > "$work/licenses.txt"
bash "$script" "$work/bundle" "$work/out.deb" 1.0 "$work/licenses.txt" > /dev/null
dpkg-deb -x "$work/out.deb" "$work/root"
unit="$work/root/lib/systemd/system/carnine-frontend.service"
dropin="$work/root/lib/systemd/system/plymouth-quit.service.d/carnine-frontend.conf"

check "the unit is in the package" '[ -f "$unit" ]'
check "the frontend does not wait for the backend" \
  '! grep -E "^After=.*carnine-backend\.service" "$unit" > /dev/null'
check "the backend is still pulled in" 'grep -E "^Wants=.*carnine-backend\.service" "$unit" > /dev/null'
check "the frontend makes Plymouth let go of the display" \
  'grep -Fx "ExecStartPre=-+/usr/bin/plymouth deactivate" "$unit" > /dev/null'
check "the plymouth-quit drop-in comes along" '[ -f "$dropin" ]'
check "plymouth-quit waits for the frontend" 'grep -Fx "After=carnine-frontend.service" "$dropin" > /dev/null'
check "plymouth-quit keeps the logo up" \
  'grep -Fx "ExecStart=-/usr/bin/plymouth quit --retain-splash" "$dropin" > /dev/null'
check "the stock quit command is cleared first" \
  '[ "$(grep -c "^ExecStart=" "$dropin")" = 2 ] && [ "$(grep -m1 "^ExecStart=" "$dropin")" = "ExecStart=" ]'
check "the drop-in is world-readable" '[ "$(stat -c %a "$dropin")" = 644 ]'

check "without MapLibre there are no MapLibre licences" \
  '[ ! -e "$work/root/usr/share/doc/carnine-frontend/maplibre-licenses.txt" ]'

# With the MapLibre map: its licences go along, world-readable.
echo maplibre > "$work/maplibre-licenses.txt"
bash "$script" "$work/bundle" "$work/out2.deb" 1.0 "$work/licenses.txt" "$work/maplibre-licenses.txt" > /dev/null
dpkg-deb -x "$work/out2.deb" "$work/root2"
ml="$work/root2/usr/share/doc/carnine-frontend/maplibre-licenses.txt"
check "the MapLibre licences come along" '[ "$(cat "$ml")" = maplibre ]'
check "the MapLibre licences are world-readable" '[ "$(stat -c %a "$ml")" = 644 ]'
check "glib is a dependency (MapLibre's GObject layer)" \
  'dpkg-deb -f "$work/out2.deb" Depends | grep -q "libglib2.0-0t64"'

# The start script hands the glyphs to the frontend when the bundle has them.
# It is run against a stand-in bundle whose homescreen prints the variable.
wrapper="$work/root/usr/bin/carnine-frontend"
fake="$work/fake-bundle"
mkdir -p "$fake/lib"
printf '#!/bin/sh\necho "glyphs=${CARNINE_MAP_GLYPHS:-}"\n' > "$fake/homescreen"
chmod 0755 "$fake/homescreen"
sed "s|^BUNDLE_DIR=.*|BUNDLE_DIR=$fake|" "$wrapper" > "$work/wrapper"
check "no glyphs in the bundle, no glyph path" \
  '[ "$(env -u CARNINE_MAP_GLYPHS sh "$work/wrapper")" = "glyphs=" ]'
mkdir -p "$fake/glyphs"
check "glyphs in the bundle are handed over" \
  '[ "$(env -u CARNINE_MAP_GLYPHS sh "$work/wrapper")" = "glyphs=file://$fake/glyphs/{fontstack}/{range}.pbf" ]'
check "a drop-in keeps its own glyph path" \
  '[ "$(CARNINE_MAP_GLYPHS=file:///x sh "$work/wrapper")" = "glyphs=file:///x" ]'

# build_pi.sh and run_wsl.sh run the staging script directly; on a checkout
# from a Windows drive git does not record the mode by itself.
stage="$(dirname "$script")/maplibre/stage-maplibre.sh"
check "the MapLibre staging script is executable" '[ -x "$stage" ]'

if [ "$failures" -ne 0 ]; then
  echo "$failures check(s) failed"
  exit 1
fi
echo "all checks passed"
