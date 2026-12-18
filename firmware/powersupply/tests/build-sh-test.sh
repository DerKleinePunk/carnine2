#!/bin/sh
# Tests for build.sh on the container path (#373), with stand-ins for the
# container tool, apt-get, make and chown; neither avr-gcc nor a container
# runtime needed. PATH holds only the stand-ins and the few tools build.sh
# uses, so an installed avr-gcc does not take the direct path.

set -eu

SCRIPT="$(cd "$(dirname "$0")/.." && pwd)/build.sh"
failures=0

setup() {
    tree=$(mktemp -d)
    bin="$tree/bin"
    mkdir -p "$bin"
    for tool in bash sh dirname id cat; do
        ln -s "$(command -v "$tool")" "$bin/$tool"
    done
    # The container tool: takes -v SRC:DST, -w, -e, --rm and the image, then
    # runs the command in SRC with the exported variables.
    cat > "$bin/fake-container" <<'EOF'
#!/bin/sh
[ "$1" = run ] && shift
src=.
while [ "$#" -gt 0 ]; do
    case "$1" in
        --rm) shift ;;
        -v) src="${2%%:*}"; shift 2 ;;
        -w) shift 2 ;;
        -e) export "$2"; shift 2 ;;
        *) shift; break ;;
    esac
done
cd "$src" && exec "$@"
EOF
    printf '#!/bin/sh\nexit 0\n' > "$bin/apt-get"
    # make logs each argument on a line of its own and ends with FAKE_MAKE.
    # shellcheck disable=SC2016 # for the stand-in, not for this script
    printf '#!/bin/sh\nfor arg; do echo "make [$arg]"; done >> "%s/log"\nexit "${FAKE_MAKE:-0}"\n' "$tree" > "$bin/make"
    printf '#!/bin/sh\necho "chown $*" >> "%s/log"\n' "$tree" > "$bin/chown"
    chmod +x "$bin/fake-container" "$bin/apt-get" "$bin/make" "$bin/chown"
    : > "$tree/log"
}

fail() {
    echo "FAIL: $1"
    sed 's/^/    /' "$tree/log"
    failures=$((failures + 1))
}

# A failing make fails the build, and build/ still goes back to the user.
setup
status=0
PATH="$bin" CONTAINER_TOOL=fake-container FAKE_MAKE=2 "$SCRIPT" > /dev/null 2>&1 || status=$?
[ "$status" -eq 2 ] || fail "make failed with 2, build.sh ended with $status"
grep -q '^chown -R [0-9]*:[0-9]* build$' "$tree/log" || fail "no chown after a failing make"
rm -rf "$tree"

# A good make succeeds; each argument reaches it unchanged, spaces included.
setup
status=0
PATH="$bin" CONTAINER_TOOL=fake-container "$SCRIPT" BOARD=motherboard 'A B' > /dev/null 2>&1 || status=$?
[ "$status" -eq 0 ] || fail "make succeeded, build.sh ended with $status"
grep -qx 'make \[BOARD=motherboard\]' "$tree/log" || fail "BOARD=motherboard did not reach make"
grep -qx 'make \[A B\]' "$tree/log" || fail "'A B' did not reach make as one argument"
grep -q '^chown -R [0-9]*:[0-9]* build$' "$tree/log" || fail "no chown after a good make"
rm -rf "$tree"

if [ "$failures" -gt 0 ]; then
    echo "$failures test(s) failed"
    exit 1
fi
echo "build.sh tests passed"
