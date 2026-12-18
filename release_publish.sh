#!/bin/bash
# Puts the packages of a release on GitHub as a DRAFT release (#148). Devices
# never see a draft; the release becomes visible only after Michael signed it
# with release_sign.sh and it was published.
#
#   ./release_publish.sh X.Y.Z <package-dir> [--with-valhalla] [--with-voice] [--notes FILE]
#
# <package-dir> is what build_pi.sh made for the release (e.g. the share's
# anhaenge/pakete-vX.Y.Z). Backend and frontend always go in; Valhalla and the
# voice (130 MB) only when they changed, since every device downloads what the
# release carries. The SBOMs of the chosen packages go along. The tag vX.Y.Z
# must exist on GitHub already (it is set on Michael's word).
#
# Tools can be replaced for the tests: CARNINE_GH, CARNINE_GIT, CARNINE_DPKG_DEB.

set -euo pipefail

GH="${CARNINE_GH:-gh}"
GIT="${CARNINE_GIT:-git}"
DPKG_DEB="${CARNINE_DPKG_DEB:-dpkg-deb}"

usage() {
    echo "usage: $0 X.Y.Z <package-dir> [--with-valhalla] [--with-voice] [--notes FILE]" >&2
    exit 2
}

[ $# -ge 2 ] || usage
version="$1"
package_dir="$2"
shift 2
packages=(carnine-backend carnine-frontend)
notes_file=""
while [ $# -gt 0 ]; do
    case "$1" in
        --with-valhalla) packages+=(carnine-valhalla) ;;
        --with-voice) packages+=(carnine-voice) ;;
        --notes) [ $# -ge 2 ] || usage; notes_file="$2"; shift ;;
        *) usage ;;
    esac
    shift
done

if ! [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "error: $version is not X.Y.Z" >&2
    exit 2
fi
tag="v$version"

if [ -z "$("$GIT" ls-remote --tags origin "refs/tags/$tag")" ]; then
    echo "error: tag $tag is not on GitHub; set it first (on Michael's word)" >&2
    exit 1
fi

staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT

for package in "${packages[@]}"; do
    deb="$package_dir/$package.deb"
    if [ ! -f "$deb" ]; then
        echo "error: $deb is missing" >&2
        exit 1
    fi
    # The backend and frontend packages carry the release version
    # (0.25.0+git…); Valhalla and the voice have their own.
    case "$package" in
        carnine-backend|carnine-frontend)
            package_version=$("$DPKG_DEB" -f "$deb" Version)
            case "$package_version" in
                "$version"|"$version"+*) ;;
                *)
                    echo "error: $deb is version $package_version, not $version" >&2
                    exit 1
                    ;;
            esac
            ;;
    esac
    cp "$deb" "$staging/"
    for sbom in "$package_dir/$package".cdx.json "$package_dir/$package".spdx.json; do
        if [ -f "$sbom" ]; then cp "$sbom" "$staging/"; fi
    done
done

(cd "$staging" && sha256sum -- * > SHA256SUMS)

if [ -z "$notes_file" ]; then
    notes_file="$staging/.notes"
    printf 'CarNine %s\n' "$version" > "$notes_file"
fi

echo "Release $tag (draft) with:"
sed 's/^/  /' "$staging/SHA256SUMS"
du -ch "$staging"/*.deb | tail -n 1 | sed 's/^/  packages: /'

"$GH" release create "$tag" --draft --verify-tag --title "CarNine $version" \
    --notes-file "$notes_file" "$staging"/*

echo
echo "Draft created. Next (Michael): ./release_sign.sh $version"
echo "Then publish: gh release edit $tag --draft=false (Michael or on his word)"
