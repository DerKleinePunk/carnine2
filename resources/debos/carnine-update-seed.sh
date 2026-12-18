#!/bin/sh
# Puts the signed release of the image's own version into the update cache
# (#148), so a device can go back to it from its first start ("Going back" in
# docs/07): /var/cache/carnine/update/X.Y.Z/ with SHA256SUMS, its signature
# and every file the list names, owned by carnine like a download.
#
# The release folder is what release_publish.sh put on GitHub plus the
# signature release_sign.sh added (gh release download vX.Y.Z). It must be the
# very release the image is built from: its version is the installed
# carnine-backend's (without "+git…"), and every package it carries that the
# recipe also installs must be the same file. Anything else stops the build.
# Only the listed files are copied, nothing else from the folder.
#
# This script checks list and packages; the signature is checked after it in
# the image by the backend itself (carnine-backend update-verify X.Y.Z), with
# the keys of the image's backend package. Nothing of the arm64 tree runs here.
#
# Usage: carnine-update-seed.sh ROOTDIR RECIPEDIR [RELEASE]
#   RELEASE: the release folder, relative to RECIPEDIR or absolute; empty
#   (no -t update_release:…) leaves the cache empty.
# Tests: tests/carnine-update-seed-test.sh

set -eu

rootdir="${1:?usage: carnine-update-seed.sh ROOTDIR RECIPEDIR [RELEASE]}"
recipedir="${2:?usage: carnine-update-seed.sh ROOTDIR RECIPEDIR [RELEASE]}"
release="${3:-}"

fail() {
    echo "ERROR: update cache: $*" >&2
    exit 1
}

if [ -z "$release" ]; then
    echo "update cache: no signed release given (-t update_release:<folder>), the cache stays empty"
    exit 0
fi
case "$release" in
/*) source="$release" ;;
*) source="$recipedir/$release" ;;
esac
[ -d "$source" ] || fail "release folder $source not found"
[ -f "$source/SHA256SUMS" ] || fail "$source has no SHA256SUMS"
[ -f "$source/SHA256SUMS.minisig" ] || fail "$source has no SHA256SUMS.minisig (not signed yet?)"

# The version the signature names: "trusted comment: carnine2 X.Y.Z".
comment=$(sed -n 's/^trusted comment: //p' "$source/SHA256SUMS.minisig")
version=${comment#carnine2 }
if [ "$comment" = "$version" ] || ! printf '%s\n' "$version" | grep -Eqx '[0-9]+\.[0-9]+\.[0-9]+'; then
    fail "the signature names '$comment', not 'carnine2 X.Y.Z'"
fi

# The version of an installed package, from the image's dpkg status.
installed() {
    awk -v package="$1" '
        /^Package: / { in_package = ($2 == package) }
        /^$/ { in_package = 0 }
        in_package && /^Version: / { print $2; exit }
    ' "$rootdir/var/lib/dpkg/status"
}
[ -f "$rootdir/var/lib/dpkg/status" ] || fail "no dpkg status in $rootdir"
backend=$(installed carnine-backend)
[ -n "$backend" ] || fail "carnine-backend is not installed in the image"
[ "${backend%%+*}" = "$version" ] ||
    fail "the release is $version, the image's backend is $backend"

# The list: plain names only, every file there and matching.
names=$(awk '{ print $2 }' "$source/SHA256SUMS")
[ -n "$names" ] || fail "SHA256SUMS lists nothing"
for name in $names; do
    case "$name" in
    */* | .* | *[!A-Za-z0-9._+-]*) fail "SHA256SUMS names '$name', not a plain file name" ;;
    esac
    [ -f "$source/$name" ] || fail "$name is listed but not in $source"
done
(cd "$source" && sha256sum --quiet -c SHA256SUMS) >&2 || fail "a file does not match SHA256SUMS"

# Backend and frontend always travel; every package also in the recipe must be
# the file the image installed.
for name in carnine-backend.deb carnine-frontend.deb; do
    printf '%s\n' "$names" | grep -qx "$name" || fail "the release carries no $name"
done
for name in $names; do
    case "$name" in
    *.deb)
        if [ -f "$recipedir/$name" ] && ! cmp -s "$recipedir/$name" "$source/$name"; then
            fail "$name of the release is not the one the image installed ($recipedir/$name)"
        fi
        ;;
    esac
done

# carnine as the image knows it, not as the build host does.
uid=$(awk -F: '$1 == "carnine" { print $3 }' "$rootdir/etc/passwd")
gid=$(awk -F: '$1 == "carnine" { print $3 }' "$rootdir/etc/group")
[ -n "$uid" ] && [ -n "$gid" ] || fail "no user or group carnine in the image"

# Below /var/cache/carnine as systemd's CacheDirectory= makes it (0750).
cache="$rootdir/var/cache/carnine"
target="$cache/update/$version"
[ ! -e "$target" ] || fail "$target exists already"
install -d -m 0750 -o "$uid" -g "$gid" "$cache" "$cache/update" "$target"
for name in SHA256SUMS SHA256SUMS.minisig $names; do
    install -m 0640 -o "$uid" -g "$gid" "$source/$name" "$target/$name"
done
echo "update cache: release $version ($(printf '%s ' $names)) in /var/cache/carnine/update/$version"
