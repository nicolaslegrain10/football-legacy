#!/usr/bin/env bash
# Android emulator smoke test (run inside android-emulator-runner, x86_64).
# Installs the debug APK, goes offline, launches the app and checks that:
#  - the process stays alive,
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
adb shell svc wifi disable || true
adb shell svc data disable || true
adb shell cmd connectivity airplane-mode enable || true
adb logcat -c
adb shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1 >/dev/null 2>&1
sleep 30

pid=$(adb shell pidof "$PKG" | tr -d '\r')
if [ -n "$pid" ]; then note "OK: process alive (pid $pid) after 30 s, offline"; else note "FAIL: process not running"; fail=1; fi

adb logcat -d > "$OUT/logcat.txt"
if grep -E "FATAL EXCEPTION|panicked at|SIGSEGV|SIGABRT|Fatal signal" "$OUT/logcat.txt" | head -20 | tee -a "$OUT/summary.txt" | grep -q .; then
  note "FAIL: crash or panic in logcat"; fail=1
else
  note "OK: no crash or panic in logcat"
fi

db=$(adb shell run-as "$PKG" find . -name saves.sqlite 2>/dev/null | tr -d '\r')
if [ -n "$db" ]; then note "OK: save database created: $db"; else note "FAIL: saves.sqlite not found in the app data dir"; fail=1; fi

adb exec-out screencap -p > "$OUT/screen.png" || true
exit "$fail"
