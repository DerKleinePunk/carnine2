#!/usr/bin/env bash
# Smoke test for run_linux.sh: builds, starts and stops CarNine the way a user
# does on a Debian 13 desktop. CI runs it in debian:trixie under Xvfb; it also
# runs on a real desktop. It needs everything `run_linux.sh --check` asks for
# and a graphical session (DISPLAY).
#
#   resources/tools/run-linux/run-linux-smoke.sh
#
# Checks, in this order:
#   1. ./run_linux.sh builds and starts: the frontend shows its first frame,
#      the backend's start scan imports the music (#286).
#   2. A second start is refused while the first one runs.
#   3. Ctrl+C (SIGINT to the process group, as a terminal sends it) stops
#      script, backend and frontend.
#   4. ./run_linux.sh --no-build starts again; closing the frontend stops all.
#
# Settings: RUN_LINUX_SMOKE_BUILD_SECONDS (default 3600) for the build and
# first start, RUN_LINUX_SMOKE_OUT for the copies of the logs (default
# build/linux-dev/smoke). CARNINE_* settings of run_linux.sh pass through.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
DEV_DIR="$ROOT_DIR/build/linux-dev"
LOG_DIR="$DEV_DIR/logs"
OUT_DIR="${RUN_LINUX_SMOKE_OUT:-$DEV_DIR/smoke}"
BUILD_SECONDS="${RUN_LINUX_SMOKE_BUILD_SECONDS:-3600}"
BACKEND_BIN="${CARGO_TARGET_DIR:-$ROOT_DIR/src/backend/target}/release/carnine-backend"
FRONTEND_BIN="$DEV_DIR/frontend/build/linux/x64/release/bundle/carnine_frontend"

mkdir -p "$OUT_DIR"
failures=0
RUN_PID=""

say() { echo "[smoke] $*"; }
fail() {
  say "FAIL: $*"
  failures=$((failures + 1))
}

# PIDs of what run_linux.sh starts, matched by the full binary path.
running() {
  pgrep -f -- "$BACKEND_BIN" || true
  pgrep -f -- "$FRONTEND_BIN" || true
}

# Waits up to $1 seconds for the command in the remaining arguments.
wait_for() {
  local seconds="$1"
  shift
  local end=$((SECONDS + seconds))
  while ((SECONDS < end)); do
    "$@" && return 0
    sleep 1
  done
  return 1
}

nothing_running() { [[ -z "$(running)" ]]; }
run_alive() { kill -0 "$RUN_PID" 2>/dev/null; }
run_gone() { ! run_alive; }

# Starts run_linux.sh in its own session, so that it has its own process
# group to send Ctrl+C to. A job started with & from a script ignores SIGINT,
# and so would everything it starts; env gives it back the default a
# terminal gives (without it the frontend outlived Ctrl+C in this test).
start_run() {
  local log="$1"
  shift
  setsid env --default-signal=INT "$ROOT_DIR/run_linux.sh" "$@" > "$log" 2>&1 &
  RUN_PID=$!
}

# The frontend log says when the first frame is on screen; it is removed
# before every start, so the line belongs to this start.
first_frame() {
  grep -q "UI ready: first frame on screen" "$LOG_DIR/frontend.log" 2>/dev/null
}
started_or_gone() { first_frame || ! run_alive; }

save_logs() {
  cp "$LOG_DIR"/*.log "$OUT_DIR/" 2>/dev/null || true
}

cleanup() {
  local pid
  for pid in $(running); do
    kill "$pid" 2>/dev/null || true
  done
}
trap cleanup EXIT

if [[ -n "$(running)" ]]; then
  say "CarNine is already running; stop it first"
  exit 1
fi
rm -f "$LOG_DIR/frontend.log"

say "1. build and start (up to $BUILD_SECONDS s)"
start_run "$OUT_DIR/run1.log"
wait_for "$BUILD_SECONDS" started_or_gone || true
if ! first_frame; then
  tail -n 40 "$OUT_DIR/run1.log" || true
  save_logs
  fail "no first frame from the frontend"
  exit 1
fi
say "$(grep -h "UI ready" "$LOG_DIR/frontend.log" | tail -n 1)"
if wait_for 60 grep -q "media scan at start finished" "$LOG_DIR/backend.log"; then
  scan="$(grep -h "media scan at start finished" "$LOG_DIR/backend.log" | tail -n 1)"
  say "$scan"
  # The sample song (or the user's music) must have come in (#286).
  if [[ "$scan" =~ imported[^0-9]*([0-9]+) ]] && ((BASH_REMATCH[1] > 0)); then
    :
  else
    fail "the start scan imported nothing"
  fi
else
  fail "no start scan in the backend log (#286)"
fi
sleep 5
run_alive || fail "run_linux.sh ended on its own"

say "2. a second start is refused"
if "$ROOT_DIR/run_linux.sh" --no-build > "$OUT_DIR/run-second.log" 2>&1; then
  fail "a second start was not refused"
elif ! grep -q "already running" "$OUT_DIR/run-second.log"; then
  cat "$OUT_DIR/run-second.log"
  fail "the second start failed for another reason"
fi

say "3. Ctrl+C"
save_logs
pgid="$(ps -o pgid= -p "$RUN_PID" | tr -d ' ')"
kill -INT -- "-$pgid"
if ! wait_for 30 nothing_running || ! wait_for 10 run_gone; then
  pgrep -af -- "carnine|run_linux" || true
  fail "something kept running after Ctrl+C"
  cleanup
fi

say "4. --no-build, then close the frontend"
rm -f "$LOG_DIR/frontend.log"
start_run "$OUT_DIR/run2.log" --no-build
if wait_for 120 started_or_gone && first_frame; then
  save_logs
  frontend="$(pgrep -f -- "$FRONTEND_BIN" | head -n 1)"
  kill -TERM "$frontend"
  if ! wait_for 30 nothing_running || ! wait_for 10 run_gone; then
    fail "something kept running after the frontend closed"
  fi
else
  tail -n 40 "$OUT_DIR/run2.log" || true
  fail "--no-build did not start the frontend"
fi
save_logs

if ((failures > 0)); then
  say "$failures check(s) failed; logs in $OUT_DIR"
  exit 1
fi
say "all checks passed; logs in $OUT_DIR"
