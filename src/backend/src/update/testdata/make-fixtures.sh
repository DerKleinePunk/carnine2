#!/bin/sh
# Regenerates the OTA test fixtures (#148): three throw-away minisign key
# pairs without a password, a fake release 0.25.0 and its signatures. The
# secret test keys are deleted again; only public keys and signatures are
# kept. These keys exist for the tests only and sign nothing real.
set -eu
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

for key in main emergency foreign; do
    rm -f "$key-test.pub"
    minisign -G -W -f -p "$key-test.pub" -s "$work/$key.key" >/dev/null
done

rm -rf release-0.25.0
mkdir release-0.25.0
cd release-0.25.0
printf 'fake backend package 0.25.0\n' > carnine-backend.deb
printf 'fake frontend package 0.25.0\n' > carnine-frontend.deb
printf 'sbom, listed but not installed\n' > carnine-backend.cdx.json
sha256sum carnine-backend.deb carnine-frontend.deb carnine-backend.cdx.json > SHA256SUMS

sign() { # key, trusted comment, output
    minisign -S -s "$work/$1.key" -m SHA256SUMS -x "$3" -t "$2" -c "test signature" >/dev/null
}
sign main "carnine2 0.25.0" SHA256SUMS.minisig
sign emergency "carnine2 0.25.0" SHA256SUMS.emergency.minisig
sign foreign "carnine2 0.25.0" SHA256SUMS.foreign.minisig
sign main "carnine2 0.24.0" SHA256SUMS.wrong-version.minisig
sign main "carnine2 0.25.0 extra" SHA256SUMS.loose-comment.minisig
