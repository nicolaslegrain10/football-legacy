#!/usr/bin/env bash
# Android emulator smoke test (run inside android-emulator-runner, x86_64).
# Installs the debug APK, goes offline (verified), launches the app and checks that:
#  - the process is alive and the UI is rendered (webview window shown, screenshot not blank),
#  - logcat has no crash or Rust panic,
#  - the Rust setup ran (the SQLite save database exists in the app's data dir).
# Writes target/android-smoke/{logcat.txt,screen.png,summary.txt}.
# This is a launch check, NOT the full career -> match -> save -> relaunch path.
set -uo pipefail
APK="${1:?usage: android-smoke.sh <apk>}"
PKG=dev.footballlegacy.app
OUT=target/android-smoke
mkdir -p "$OUT"
fail=0
note() { echo "$*" | tee -a "$OUT/summary.txt"; }

adb install -r "$APK" || { note "FAIL: adb install"; exit 1; }
# Go offline and verify it: no active network is left, or the test is void.
adb shell svc wifi disable
adb shell svc data disable
adb shell cmd connectivity airplane-mode enable
offline=0
for _ in $(seq 1 15); do
  if ! adb shell dumpsys connectivity | grep -q "NetworkAgentInfo.*CONNECTED"; then offline=1; break; fi
  sleep 2
done
if [ "$offline" = 1 ]; then note "OK: device is offline"; else note "FAIL: device still has a network, offline mode not verified"; exit 1; fi

adb logcat -c
adb shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1 >/dev/null 2>&1

# Require the running app to actually be foregrounded. Android versions
# expose the current focus in different dumpsys sections, and the scoped
# "window windows" output alone may omit it.
pid=""
shown=0
for _ in $(seq 1 60); do
  pid=$(adb shell pidof "$PKG" | tr -d '\r')
  if [ -n "$pid" ]; then
    adb shell dumpsys window > "$OUT/window.txt"
    adb shell dumpsys activity activities > "$OUT/activities.txt"
    if awk -v component="$PKG/" '
      /mCurrentFocus=|topResumedActivity=|mResumedActivity[ =:]/ &&
        index($0, " " component) { found=1 }
      END { exit !found }
    ' "$OUT/window.txt" "$OUT/activities.txt"; then
      shown=1
      break
    fi
  fi
  sleep 2
done
if [ -n "$pid" ]; then note "OK: process alive (pid $pid), offline"; else note "FAIL: process not running"; fail=1; fi
if [ "$shown" = 1 ]; then note "OK: app is in the foreground"; else note "FAIL: app never confirmed in the foreground within the launch polling window"; fail=1; fi

# Let the webview paint, then check that the UI is rendered: the screenshot must
# not be a single flat colour (blank page).
sleep 5
adb exec-out screencap -p > "$OUT/screen.png"
if python3 - "$OUT/screen.png" <<'PY'
import sys, zlib
d = open(sys.argv[1], "rb").read()
assert d[:8] == b"\x89PNG\r\n\x1a\n", "not a PNG"
i, idat = 8, b""
while i < len(d):
    n = int.from_bytes(d[i:i+4], "big"); t = d[i+4:i+8]
    if t == b"IHDR": w = int.from_bytes(d[i+8:i+12], "big")
    if t == b"IDAT": idat += d[i+8:i+8+n]
    i += 12 + n
raw = zlib.decompress(idat)
# distinct bytes in the pixel data: a flat screen has very few
sys.exit(0 if len(set(raw[::7])) > 12 else 1)
PY
then note "OK: screenshot is not blank"; else note "FAIL: screenshot is blank, UI not rendered"; fail=1; fi

adb logcat -d > "$OUT/logcat.txt"
if grep -E "FATAL EXCEPTION|panicked at|SIGSEGV|SIGABRT|Fatal signal" "$OUT/logcat.txt" | head -20 | tee -a "$OUT/summary.txt" | grep -q .; then
  note "FAIL: crash or panic in logcat"; fail=1
else
  note "OK: no crash or panic in logcat"
fi

db=$(adb shell run-as "$PKG" find . -name saves.sqlite 2>/dev/null | tr -d '\r')
if [ -n "$db" ]; then note "OK: save database created: $db"; else note "FAIL: saves.sqlite not found in the app data dir"; fail=1; fi

exit "$fail"
