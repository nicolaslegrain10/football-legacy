#!/usr/bin/env bash
# Native smoke test of the Tauri shell on Linux (uses Xvfb when no display).
# Starts Vite, launches the debug desktop binary, checks it is alive after 15 s
# and writes a screenshot to target/smoke-native.png.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -q -p fl-desktop
(cd apps/desktop && pnpm exec vite --port 5173 >/tmp/fl-vite.log 2>&1 &)
sleep 3
run() {
  target/debug/fl-desktop >/tmp/fl-desktop.log 2>&1 &
  pid=$!
  sleep 15
  command -v import >/dev/null && import -window root target/smoke-native.png || true
  if kill -0 "$pid" 2>/dev/null; then echo "SMOKE OK: desktop app alive after 15s"; kill "$pid"; else echo "SMOKE FAIL"; cat /tmp/fl-desktop.log; exit 1; fi
}
export -f run
if [ -z "${DISPLAY:-}" ]; then xvfb-run -a -s "-screen 0 1600x900x24" bash -c run; else run; fi
