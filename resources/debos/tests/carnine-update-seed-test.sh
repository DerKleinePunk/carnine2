#!/bin/sh
# Tests for carnine-update-seed.sh on a scratch root file system; runs under
# fakeroot (the script hands the files to carnine). The signature itself is
# not checked here: that is carnine-backend update-verify, tested in the
# backend (update::install).

set -eu

SCRIPT="$(cd "$(dirname "$0")/.." && pwd)/carnine-update-seed.sh"
command -v fakeroot > /dev/null || {
    echo "SKIP: fakeroot is not installed"
    exit 0
}
failures=0

check() {
    if [ "$2" != "$3" ]; then
        echo "FAIL: $1: expected '$3', got '$2'"
        failures=$((failures + 1))
    else
        echo "ok: $1"
    fi
}

# A recipe folder with the packages the image installs, a release folder made
# from the same packages, signed for $1, and a root file system whose backend
# has version $2.
setup() {
    work=$(mktemp -d)
    recipe="$work/recipe"
    root="$work/root"
    mkdir -p "$recipe/release" "$root/var/lib/dpkg" "$root/etc"
    printf 'backend\n' > "$recipe/carnine-backend.deb"
    printf 'frontend\n' > "$recipe/carnine-frontend.deb"
    printf 'valhalla\n' > "$recipe/carnine-valhalla.deb"
    cp "$recipe/carnine-backend.deb" "$recipe/carnine-frontend.deb" "$recipe/release/"
    printf 'sbom\n' > "$recipe/release/carnine-backend.cdx.json"
    (cd "$recipe/release" && sha256sum carnine-backend.deb carnine-frontend.deb carnine-backend.cdx.json > SHA256SUMS)
    printf 'untrusted comment: signature from minisign secret key\nRWQ=\ntrusted comment: %s\nxx==\n' \
        "$1" > "$recipe/release/SHA256SUMS.minisig"
    printf 'not for the image\n' > "$recipe/release/carnine-haupt.key"
    printf 'Package: carnine-backend\nStatus: install ok installed\nVersion: %s\n\nPackage: zlib1g\nVersion: 1:1.3\n' \
        "$2" > "$root/var/lib/dpkg/status"
    printf 'root:x:0:0::/root:/bin/sh\ncarnine:x:996:993::/nonexistent:/usr/sbin/nologin\n' > "$root/etc/passwd"
    printf 'root:x:0:\ncarnine:x:993:\n' > "$root/etc/group"
}

# The error message of a run that has to stop.
says() {
    message=$(fakeroot sh "$SCRIPT" "$@" 2>&1 || true)
    case "$message" in
    *"$expected"*) check "says: $expected" ok ok ;;
    *) check "says: $expected" "$message" "$expected" ;;
    esac
}

result() {
    if fakeroot sh "$SCRIPT" "$@" > /dev/null 2>&1; then echo passes; else echo stops; fi
}

# Without a release the cache stays empty.
setup "carnine2 0.25.0" 0.25.0+git20261218090000.abcdef012345
check "no release: passes" "$(result "$root" "$recipe" "")" passes
check "no release: no cache" "$(test -e "$root/var/cache/carnine" && echo made || echo none)" none

# The release of the image's version goes in, with owner and modes.
setup "carnine2 0.25.0" 0.25.0+git20261218090000.abcdef012345
target="$root/var/cache/carnine/update/0.25.0"
listing=$(fakeroot sh -c "sh '$SCRIPT' '$root' '$recipe' release > /dev/null && cd '$root/var/cache/carnine' && stat -c '%n %u:%g %a' . update update/0.25.0 update/0.25.0/*")
check "seeds the release" "$(ls "$target" | tr '\n' ' ')" \
    "SHA256SUMS SHA256SUMS.minisig carnine-backend.cdx.json carnine-backend.deb carnine-frontend.deb "
check "only listed files, no stray key" "$(test -e "$target/carnine-haupt.key" && echo copied || echo left)" left
check "owner and modes like a download" "$(printf '%s\n' "$listing" | awk '{ print $2, $3 }' | sort -u | tr '\n' ';')" \
    "996:993 640;996:993 750;"
check "the copies match" "$(cd "$target" && sha256sum --quiet -c SHA256SUMS && echo same)" same

# An absolute release path works too.
setup "carnine2 0.25.0" 0.25.0
check "absolute release path" "$(result "$root" "$recipe" "$recipe/release")" passes

# Seeding twice is a mistake in the recipe.
fakeroot sh "$SCRIPT" "$root" "$recipe" release > /dev/null 2>&1 || true
check "an existing release folder stops the build" "$(result "$root" "$recipe" release)" stops

setup "carnine2 0.24.0" 0.25.0+git20261218090000.abcdef012345
check "release of another version stops" "$(result "$root" "$recipe" release)" stops
message=$(fakeroot sh "$SCRIPT" "$root" "$recipe" release 2>&1 || true)
case "$message" in
*"the release is 0.24.0, the image's backend is 0.25.0+git"*) check "says which versions differ" ok ok ;;
*) check "says which versions differ" "$message" "versions" ;;
esac
check "nothing seeded after a stop" "$(test -e "$root/var/cache/carnine" && echo made || echo none)" none

for comment in "carnine2 0.25" "carnine2 0.25.0 extra" "0.25.0" ""; do
    setup "$comment" 0.25.0
    check "signature comment '$comment' stops" "$(result "$root" "$recipe" release)" stops
done

setup "carnine2 0.25.0" 0.25.0
rm "$recipe/release/SHA256SUMS.minisig"
check "an unsigned release stops" "$(result "$root" "$recipe" release)" stops
expected="has no SHA256SUMS.minisig" says "$root" "$recipe" release

# Only a plain X.Y.Z counts, even when the backend has the same odd version.
setup "carnine2 0.25" 0.25
check "a release '0.25' stops" "$(result "$root" "$recipe" release)" stops
expected="not 'carnine2 X.Y.Z'" says "$root" "$recipe" release

setup "carnine2 0.25.0" 0.25.0
check "a missing release folder stops" "$(result "$root" "$recipe" nowhere)" stops

setup "carnine2 0.25.0" 0.25.0
printf 'changed\n' > "$recipe/release/carnine-backend.cdx.json"
check "a file not matching the list stops" "$(result "$root" "$recipe" release)" stops

setup "carnine2 0.25.0" 0.25.0
rm "$recipe/release/carnine-frontend.deb"
check "a listed file missing stops" "$(result "$root" "$recipe" release)" stops
expected="carnine-frontend.deb is listed but not in" says "$root" "$recipe" release

# A release built from other packages than the image (same version, other
# build) must not be offered as "going back" to what is installed.
setup "carnine2 0.25.0" 0.25.0
printf 'frontend, another build\n' > "$recipe/carnine-frontend.deb"
check "another frontend build than the image's stops" "$(result "$root" "$recipe" release)" stops

# A package of the release the recipe also installs must be the same file.
setup "carnine2 0.25.0" 0.25.0
printf 'valhalla, older\n' > "$recipe/release/carnine-valhalla.deb"
(cd "$recipe/release" && sha256sum carnine-*.deb > SHA256SUMS)
check "a different valhalla than the image's stops" "$(result "$root" "$recipe" release)" stops
cp "$recipe/carnine-valhalla.deb" "$recipe/release/"
(cd "$recipe/release" && sha256sum carnine-*.deb > SHA256SUMS)
check "the same valhalla passes" "$(result "$root" "$recipe" release)" passes

setup "carnine2 0.25.0" 0.25.0
(cd "$recipe/release" && sha256sum carnine-backend.deb carnine-backend.cdx.json > SHA256SUMS)
check "a release without the frontend stops" "$(result "$root" "$recipe" release)" stops

for bad in "../carnine-backend.deb" "sub/x.deb" ".hidden" "a b"; do
    setup "carnine2 0.25.0" 0.25.0
    printf '%s  %s\n' "$(sha256sum < "$recipe/carnine-backend.deb" | cut -d' ' -f1)" "$bad" >> "$recipe/release/SHA256SUMS"
    check "list entry '$bad' stops" "$(result "$root" "$recipe" release)" stops
done

setup "carnine2 0.25.0" 0.25.0
printf 'Package: zlib1g\nVersion: 1:1.3\n' > "$root/var/lib/dpkg/status"
check "no backend in the image stops" "$(result "$root" "$recipe" release)" stops
expected="carnine-backend is not installed in the image" says "$root" "$recipe" release

setup "carnine2 0.25.0" 0.25.0
printf 'root:x:0:0::/root:/bin/sh\n' > "$root/etc/passwd"
check "no carnine user in the image stops" "$(result "$root" "$recipe" release)" stops
expected="no user or group carnine in the image" says "$root" "$recipe" release
check "nothing seeded without the user" "$(test -e "$root/var/cache/carnine" && echo made || echo none)" none

if [ "$failures" -ne 0 ]; then
    echo "$failures failure(s)"
    exit 1
fi
echo "all passed"
