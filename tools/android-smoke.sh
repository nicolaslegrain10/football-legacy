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

# The UI must show the home screen. Poll (bounded) the accessibility tree for the
# title-screen button text (fr/en, from game-data/localization: title.new).
# If the webview does not expose its text, fall back to the pixels of the app
# area only (status and navigation bars excluded): a blank page has one colour.
ui_ok=0
for _ in $(seq 1 30); do
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1
  adb shell cat /sdcard/ui.xml > "$OUT/ui.xml" 2>/dev/null
  if grep -qE "Nouvelle carrière|New career" "$OUT/ui.xml"; then ui_ok=1; break; fi
  sleep 2
done
adb exec-out screencap -p > "$OUT/screen.png"
if [ "$ui_ok" = 1 ]; then
  note "OK: home screen text found in the UI tree"
elif python3 -I "$(dirname "$0")/png-content-check.py" "$OUT/screen.png"; then
  note "OK: app area of the screenshot has content (UI text not exposed in the UI tree)"
else
  note "FAIL: home screen not rendered (no title-screen text, app area of the screenshot is flat)"; fail=1
fi

adb logcat -d > "$OUT/logcat.txt"
if grep -E "FATAL EXCEPTION|panicked at|SIGSEGV|SIGABRT|Fatal signal" "$OUT/logcat.txt" | head -20 | tee -a "$OUT/summary.txt" | grep -q .; then
  note "FAIL: crash or panic in logcat"; fail=1
else
  note "OK: no crash or panic in logcat"
fi

db=$(adb shell run-as "$PKG" find . -name saves.sqlite 2>/dev/null | tr -d '\r')
if [ -n "$db" ]; then note "OK: save database created: $db"; else note "FAIL: saves.sqlite not found in the app data dir"; fail=1; fi

exit "$fail"
