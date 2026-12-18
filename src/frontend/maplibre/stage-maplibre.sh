#!/usr/bin/env bash
set -euo pipefail

# Puts the MapLibre map (package ihs_maplibre_view, pulled in by local_map)
# into an ivi-homescreen bundle: the platform view plugin built against the
# very shell build of that bundle, the MapLibre Native libraries next to it in
# lib/, and the glyphs for the labels in glyphs/. Used by build_pi.sh (arm64)
# and run_wsl.sh (x64).
#
#   stage-maplibre.sh --plugin-src <dir> --arch arm64|x64 --bundle <dir> \
#     --ihs-src <ivi-homescreen> --ihs-build <shell build dir> --work <dir> \
#     --licenses-out <file> [--toolchain <cmake toolchain file>]
#
# The plugin is built from a copy under --work, so the pub cache stays
# untouched; tools/fetch_maplibre.sh of the plugin downloads MapLibre Native
# (pinned, SHA-256 checked) into that copy. Downloads are kept in --work and
# reused. --licenses-out gets the licence texts of everything this adds.

usage() {
  sed -n '9,12p' "$0" >&2
  exit 2
}

PLUGIN_SRC="" ARCH="" BUNDLE="" IHS_SRC="" IHS_BUILD="" WORK="" LICENSES_OUT="" TOOLCHAIN=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --plugin-src) PLUGIN_SRC="$2" ;;
    --arch) ARCH="$2" ;;
    --bundle) BUNDLE="$2" ;;
    --ihs-src) IHS_SRC="$2" ;;
    --ihs-build) IHS_BUILD="$2" ;;
    --work) WORK="$2" ;;
    --licenses-out) LICENSES_OUT="$2" ;;
    --toolchain) TOOLCHAIN="$2" ;;
    *) usage ;;
  esac
  shift 2 || usage
done
for value in "$PLUGIN_SRC" "$ARCH" "$BUNDLE" "$IHS_SRC" "$IHS_BUILD" "$WORK" "$LICENSES_OUT"; do
  [[ -n "$value" ]] || usage
done
case "$ARCH" in
  arm64 | x64) ;;
  *) usage ;;
esac

# Glyphs: only "Open Sans Regular" of openmaptiles/fonts v2.0 (Latin, Greek,
# Cyrillic, 0.4 MB; Noto Sans would be 35 MB for CJK). local_map asks for
# exactly this font stack when it is given its own glyphs. The release has
# all fonts in one archive; its licence text is in the repository only.
FONTS_URL="https://github.com/openmaptiles/fonts/releases/download/v2.0/v2.0.zip"
FONTS_SUM="3a7a6c2dcd940a840aa6ffac8f39758252a667a0b329945b071fb44bf00e7f47"
FONTS_LICENSE_URL="https://raw.githubusercontent.com/openmaptiles/fonts/a4f9e7cf18aa382945c0a912f3022ba94a0b1d52/open-sans/LICENSE.txt"
FONTS_LICENSE_SUM="3ddf9be5c28fe27dad143a5dc76eea25222ad1dd68934a047064e56ed2fa40c5"
FONT_STACK="Open Sans Regular"

fetch() {
  local url="$1" sum="$2" file="$3"
  if [[ ! -f "$file" ]]; then
    curl -fsSL --retry 3 -o "$file.part" "$url"
    mv "$file.part" "$file"
  fi
  if ! echo "$sum  $file" | sha256sum -c --quiet -; then
    rm -f "$file"
    echo "[maplibre] ERROR: checksum mismatch for $url" >&2
    exit 1
  fi
}

mkdir -p "$WORK/download"
PLUGIN_COPY="$WORK/ihs_maplibre_view"
# Where the plugin's tools/fetch_maplibre.sh puts MapLibre Native: up to
# 0.2.1 third_party/maplibre, since 639cf51 (upstream maplibre-native-ffi)
# third_party/maplibre-mln-rs. Both are handled.
MLN_LAYOUTS=(maplibre-mln-rs maplibre)
# The downloaded MapLibre packages survive a fresh copy of the sources.
for layout in "${MLN_LAYOUTS[@]}"; do
  if [[ -d "$PLUGIN_COPY/third_party/$layout/download" ]]; then
    rm -rf "$WORK/download/$layout"
    mv "$PLUGIN_COPY/third_party/$layout/download" "$WORK/download/$layout"
  fi
done
rm -rf "$PLUGIN_COPY"
cp -a "$PLUGIN_SRC/." "$PLUGIN_COPY/"
chmod -R u+w "$PLUGIN_COPY"
for layout in "${MLN_LAYOUTS[@]}"; do
  if [[ -d "$WORK/download/$layout" ]]; then
    mkdir -p "$PLUGIN_COPY/third_party/$layout"
    mv "$WORK/download/$layout" "$PLUGIN_COPY/third_party/$layout/download"
  fi
done

echo "[maplibre] MapLibre Native ($ARCH)..."
sh "$PLUGIN_COPY/tools/fetch_maplibre.sh" "$ARCH"
MLN_DIR=""
for layout in "${MLN_LAYOUTS[@]}"; do
  if [[ -f "$PLUGIN_COPY/third_party/$layout/$ARCH/lib/libmaplibre-native-c.so" ]]; then
    MLN_DIR="$PLUGIN_COPY/third_party/$layout/$ARCH"
    break
  fi
done
if [[ -z "$MLN_DIR" ]]; then
  echo "[maplibre] ERROR: fetch_maplibre.sh left no MapLibre Native for $ARCH under $PLUGIN_COPY/third_party" >&2
  exit 1
fi

echo "[maplibre] Building the plugin..."
cmake_args=(-S "$PLUGIN_COPY/native" -B "$WORK/build" -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=OFF
  -DIHS_SOURCE_DIR="$IHS_SRC" -DIHS_BUILD_DIR="$IHS_BUILD" -DMLN_DIR="$MLN_DIR")
if command -v ninja >/dev/null 2>&1; then
  cmake_args+=(-G Ninja)
fi
if [[ -n "$TOOLCHAIN" ]]; then
  cmake_args+=(-DCMAKE_TOOLCHAIN_FILE="$TOOLCHAIN")
fi
rm -rf "$WORK/build"
cmake "${cmake_args[@]}" > "$WORK/cmake.log" 2>&1 || {
  cat "$WORK/cmake.log" >&2
  exit 1
}
cmake --build "$WORK/build" >> "$WORK/cmake.log" 2>&1 || {
  tail -n 40 "$WORK/cmake.log" >&2
  exit 1
}
# Installs libmaplibre_view.so and the two MapLibre libraries into lib/.
cmake --install "$WORK/build" --prefix "$BUNDLE" >> "$WORK/cmake.log" 2>&1

echo "[maplibre] Glyphs ($FONT_STACK)..."
fetch "$FONTS_URL" "$FONTS_SUM" "$WORK/download/openmaptiles-fonts-v2.0.zip"
fetch "$FONTS_LICENSE_URL" "$FONTS_LICENSE_SUM" "$WORK/download/open-sans-LICENSE.txt"
rm -rf "$BUNDLE/glyphs" "$WORK/fonts"
mkdir -p "$WORK/fonts" "$BUNDLE/glyphs"
unzip -q "$WORK/download/openmaptiles-fonts-v2.0.zip" "$FONT_STACK/*" -d "$WORK/fonts"
mv "$WORK/fonts/$FONT_STACK" "$BUNDLE/glyphs/"
chmod -R a+rX "$BUNDLE/glyphs"

for lib in libmaplibre_view.so libmaplibre-native-ffi-gobject-0.so.0 libmaplibre-native-c.so; do
  if [[ ! -f "$BUNDLE/lib/$lib" ]]; then
    echo "[maplibre] ERROR: $lib did not land in $BUNDLE/lib" >&2
    exit 1
  fi
done
glyph_count="$(find "$BUNDLE/glyphs/$FONT_STACK" -name '*.pbf' | wc -l)"
if [[ "$glyph_count" -ne 256 ]]; then
  echo "[maplibre] ERROR: expected 256 glyph ranges, found $glyph_count" >&2
  exit 1
fi

plugin_version="$(sed -n 's/^version: *//p' "$PLUGIN_SRC/pubspec.yaml")"
{
  echo "MapLibre map in this package"
  echo "============================"
  echo
  echo "ihs_maplibre_view $plugin_version (lib/libmaplibre_view.so), BSD 3-Clause"
  echo "https://github.com/DerKleinePunk/ihs_maplibre_view"
  echo
  cat "$PLUGIN_SRC/LICENSE"
  echo
  echo "MapLibre Native and maplibre-native-ffi (lib/libmaplibre-native-c.so,"
  echo "lib/libmaplibre-native-ffi-gobject-0.so.0) and their dependencies"
  echo "https://github.com/maplibre/maplibre-native-ffi"
  find "$MLN_DIR/share/licenses" -type f | LC_ALL=C sort | while read -r file; do
    echo
    echo "----- ${file#"$MLN_DIR/share/licenses/"} -----"
    cat "$file"
  done
  echo
  echo "Glyphs: $FONT_STACK from openmaptiles/fonts v2.0 (glyphs/), font Open Sans, Apache License 2.0"
  echo "https://github.com/openmaptiles/fonts"
  echo
  cat "$WORK/download/open-sans-LICENSE.txt"
} > "$LICENSES_OUT"
echo "[maplibre] Staged into $BUNDLE (plugin $plugin_version, $glyph_count glyph ranges)"
