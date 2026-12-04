#!/usr/bin/env bash
# Native smoke test of the Tauri shell on Linux (uses Xvfb when no display).
# Starts Vite, launches the debug desktop binary, checks it is alive after 15 s
# and writes a screenshot to target/smoke-native.png.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ "${1:-}" = "--inner" ]; then
  target/debug/fl-desktop >/tmp/fl-desktop.log 2>&1 &
  pid=$!
  sleep 15
  if command -v import >/dev/null; then import -window root target/smoke-native.png || true; fi
  if kill -0 "$pid" 2>/dev/null; then
    echo "SMOKE OK: desktop app alive after 15s"
    kill "$pid"
    exit 0
  fi
  echo "SMOKE FAIL"
  cat /tmp/fl-desktop.log
  exit 1
fi

cargo build -q -p fl-desktop
(cd apps/desktop && pnpm exec vite --port 5173 </dev/null >/tmp/fl-vite.log 2>&1 &)
trap 'pkill -f "vite.js --port 5173" || true' EXIT
sleep 4
if [ -z "${DISPLAY:-}" ]; then
  xvfb-run -a -s "-screen 0 1600x900x24" "$0" --inner
else
  "$0" --inner
fi
