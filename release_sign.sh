#!/bin/bash
# Signs a draft release (#148): downloads its SHA256SUMS, signs it with
# minisign (asks for the key's password), checks the signature against the
# public key in the repository and attaches SHA256SUMS.minisig to the draft.
# Run by Michael, who holds the secret keys. Never writes a key or a password
# anywhere.
#
#   ./release_sign.sh X.Y.Z                 main key ~/.minisign/carnine-haupt.key
#   ./release_sign.sh X.Y.Z --emergency KEY emergency key (stick), only when the
#                                           main key is lost or leaked
#
# The trusted comment "carnine2 X.Y.Z" is signed with the list; a device
# accepts the release only when it names the release's own version.
#
# Tools can be replaced for the tests: CARNINE_GH, CARNINE_MINISIGN.

set -euo pipefail

GH="${CARNINE_GH:-gh}"
MINISIGN="${CARNINE_MINISIGN:-minisign}"
KEYS="$(cd "$(dirname "$0")" && pwd)/src/backend/debian/update-keys"

usage() {
    echo "usage: $0 X.Y.Z [--emergency SECRET-KEY]" >&2
    exit 2
}

[ $# -ge 1 ] || usage
version="$1"
shift
secret_key="${HOME}/.minisign/carnine-haupt.key"
public_key="$KEYS/carnine-main.pub"
if [ $# -gt 0 ]; then
    if [ "$1" != "--emergency" ] || [ $# -ne 2 ]; then usage; fi
    secret_key="$2"
    public_key="$KEYS/carnine-emergency.pub"
fi

if ! [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "error: $version is not X.Y.Z" >&2
    exit 2
fi
tag="v$version"

if [ ! -f "$secret_key" ]; then
    echo "error: secret key $secret_key not found" >&2
    exit 1
fi

if [ "$("$GH" release view "$tag" --json isDraft --jq .isDraft)" != "true" ]; then
    echo "error: $tag is not a draft release; only drafts are signed" >&2
    exit 1
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"$GH" release download "$tag" --pattern SHA256SUMS --dir "$work"

echo "Signing the list of $tag:"
sed 's/^/  /' "$work/SHA256SUMS"
"$MINISIGN" -S -s "$secret_key" -m "$work/SHA256SUMS" -x "$work/SHA256SUMS.minisig" \
    -t "carnine2 $version" -c "CarNine $version"
"$MINISIGN" -V -p "$public_key" -m "$work/SHA256SUMS" -x "$work/SHA256SUMS.minisig"

"$GH" release upload "$tag" "$work/SHA256SUMS.minisig" --clobber

echo
echo "Signed with $(basename "$public_key" .pub); $tag is still a draft."
echo "Publish: gh release edit $tag --draft=false"
