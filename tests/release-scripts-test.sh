#!/bin/sh
# Tests for release_publish.sh and release_sign.sh (#148) with stand-ins for
# gh, git, dpkg-deb and minisign, which log what they would do; no GitHub
# and no key needed.

set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
failures=0

setup() {
    tree=$(mktemp -d)
    packages="$tree/pakete"
    mkdir -p "$packages"
    for name in carnine-backend carnine-frontend carnine-valhalla carnine-voice; do
        printf '%s\n' "$name" > "$packages/$name.deb"
        printf '{}\n' > "$packages/$name.cdx.json"
    done
    printf 'report\n' > "$packages/carnine-backend.grype.txt"
    # gh: logs its arguments; "release create" keeps a copy of the files,
    # "release view" answers FAKE_DRAFT, "release download" writes a list.
    cat > "$tree/fake-gh" <<EOF
#!/bin/sh
echo "gh \$*" >> "$tree/gh.log"
case "\$1 \$2" in
    "release create")
        mkdir -p "$tree/uploaded"
        for argument; do [ -f "\$argument" ] && cp "\$argument" "$tree/uploaded/"; done
        ;;
    "release view") echo "\${FAKE_DRAFT:-true}" ;;
    "release download")
        for last; do :; done
        echo "aaaa  carnine-backend.deb" > "\$last/SHA256SUMS"
        ;;
esac
EOF
    cat > "$tree/fake-git" <<EOF
#!/bin/sh
if [ -n "\${FAKE_TAG-yes}" ]; then echo "abc123	\$4"; fi
EOF
    cat > "$tree/fake-dpkg-deb" <<EOF
#!/bin/sh
echo "\${FAKE_DEB_VERSION:-0.25.0+git20261201.abcdef}"
EOF
    # minisign: -S writes the signature file, -V fails with FAKE_BAD_SIGNATURE.
    cat > "$tree/fake-minisign" <<EOF
#!/bin/sh
echo "minisign \$*" >> "$tree/minisign.log"
case "\$1" in
    -S) while [ \$# -gt 0 ]; do [ "\$1" = -x ] && echo sig > "\$2"; shift; done ;;
    -V) [ -z "\${FAKE_BAD_SIGNATURE:-}" ] || exit 1 ;;
esac
EOF
    chmod +x "$tree"/fake-*
    : > "$tree/gh.log"
    : > "$tree/minisign.log"
    mkdir -p "$tree/home/.minisign"
    echo secret > "$tree/home/.minisign/carnine-haupt.key"
}

run() {
    status=0
    script="$1"
    shift
    HOME="$tree/home" CARNINE_GH="$tree/fake-gh" CARNINE_GIT="$tree/fake-git" \
        CARNINE_DPKG_DEB="$tree/fake-dpkg-deb" CARNINE_MINISIGN="$tree/fake-minisign" \
        bash "$ROOT/$script" "$@" > "$tree/out.log" 2>&1 || status=$?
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

contains() {
    case "$2" in
        *"$3"*) check "$1" yes yes ;;
        *) check "$1" "$2" "...$3..." ;;
    esac
}

# Backend and frontend with their SBOMs, as a draft on the existing tag.
setup
run release_publish.sh 0.25.0 "$packages"
check "publish succeeds" "$status" "0"
check "publish uploads backend, frontend, SBOMs and the list" \
    "$(cd "$tree/uploaded" && printf '%s ' *)" \
    "SHA256SUMS carnine-backend.cdx.json carnine-backend.deb carnine-frontend.cdx.json carnine-frontend.deb "
contains "publish makes a draft on the tag" "$(cat "$tree/gh.log")" \
    "release create v0.25.0 --draft --verify-tag --title CarNine 0.25.0"
check "the list matches the files" \
    "$(cd "$tree/uploaded" && sha256sum -c SHA256SUMS > /dev/null 2>&1 && echo good)" "good"

# Valhalla and the voice only on request.
setup
run release_publish.sh 0.25.0 "$packages" --with-voice
check "the voice goes in on request" "$(grep -c deb "$tree/uploaded/SHA256SUMS")" "3"

# Refusals: no tag, a package of another version, a missing package.
setup
FAKE_TAG="" run release_publish.sh 0.25.0 "$packages"
check "without the tag nothing is published" "$status:$(cat "$tree/gh.log")" "1:"
setup
FAKE_DEB_VERSION=0.24.0+git1 run release_publish.sh 0.25.0 "$packages"
check "a package of another version is refused" "$status:$(cat "$tree/gh.log")" "1:"
setup
rm "$packages/carnine-frontend.deb"
run release_publish.sh 0.25.0 "$packages"
check "a missing package is refused" "$status" "1"
setup
run release_publish.sh 0.25 "$packages"
check "a version that is not X.Y.Z is refused" "$status" "2"

# Signing: the draft's list, trusted comment with the version, checked
# against the main key in the repository, attached to the draft.
setup
run release_sign.sh 0.25.0
check "sign succeeds" "$status" "0"
contains "the trusted comment names the release" "$(cat "$tree/minisign.log")" "-t carnine2 0.25.0"
contains "it is checked with the main key" "$(cat "$tree/minisign.log")" "update-keys/carnine-main.pub"
contains "the signature goes to the draft" "$(cat "$tree/gh.log")" \
    "SHA256SUMS.minisig --clobber"

setup
echo secret > "$tree/stick.key"
run release_sign.sh 0.25.0 --emergency "$tree/stick.key"
check "emergency signing succeeds" "$status" "0"
contains "it is checked with the emergency key" "$(cat "$tree/minisign.log")" \
    "update-keys/carnine-emergency.pub"

setup
FAKE_DRAFT=false run release_sign.sh 0.25.0
check "a published release is not signed again" "$status:$(cat "$tree/minisign.log")" "1:"
setup
FAKE_BAD_SIGNATURE=1 run release_sign.sh 0.25.0
check "a signature that does not check is not uploaded" \
    "$status:$(grep -c upload "$tree/gh.log" || true)" "1:0"
setup
rm "$tree/home/.minisign/carnine-haupt.key"
run release_sign.sh 0.25.0
check "without the key nothing happens" "$status:$(cat "$tree/gh.log")" "1:"

if [ "$failures" -gt 0 ]; then
    echo "$failures test(s) failed"
    exit 1
fi
echo "all release script tests passed"
