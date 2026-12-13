#!/usr/bin/env bash
# Android emulator smoke test (run inside android-emulator-runner, x86_64).
# Installs the debug APK, goes offline (verified), launches the app and checks that:
#  - the process is alive and the UI is rendered (webview window shown, screenshot not blank),
#  - logcat has no crash or Rust panic,
#  - the Rust setup ran (the SQLite save database exists in the app's data dir).
# Writes target/android-smoke/{logcat.txt,screen.png,summary.txt}.
# It also checks the Back button relay and visibilitychange on Home (FOO-13).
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

# --- Mobile life cycle (FOO-13) -------------------------------------------------
# The app logs one console line per event (apps/desktop/src/engine/lifecycle.ts);
# the WebView console is relayed to logcat. The lines below must match.
BACKGROUND_MARK="[fl-lifecycle] background"
BACK_MARK="[fl-lifecycle] back handled"
ui_has() { adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1; adb shell cat /sdcard/ui.xml > "$OUT/ui.xml" 2>/dev/null; grep -qE "$1" "$OUT/ui.xml"; }
# Prints what the UI tree shows (visible in the CI log) to diagnose a failed step.
ui_texts() {
  echo "--- $1 ---"
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1
  adb shell cat /sdcard/ui.xml 2>/dev/null | grep -o 'text="[^"]\+"\|content-desc="[^"]\+"' | head -40
}
# Opens the control whose text or content-desc matches the pattern. WebView nodes may
# report empty bounds (a tap would land on 0,0), so a node with a real area is tapped;
# otherwise the control is reached with the keyboard (Tab until focused, then Enter).
# The dump can fail right after a screen change (null root node): retry a few times.
find_node() { # $1 pattern, $2 mode (tap|focus): prints "x y" or "focus"
  python3 -I - "$1" "$OUT/ui.xml" "$2" <<'PY'
import re, sys
pat, path, mode = sys.argv[1], sys.argv[2], sys.argv[3]
xml = open(path, encoding="utf-8", errors="replace").read()
for m in re.finditer(r'<node [^>]*>', xml):
    node = m.group(0)
    texts = re.findall(r'(?:text|content-desc)="([^"]*)"', node)
    if not any(re.search(pat, t) for t in texts):
        continue
    if mode == "focus":
        if 'focused="true"' in node:
            print("focus")
            break
        continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', node)
    if b:
        x1, y1, x2, y2 = map(int, b.groups())
        if x2 > x1 and y2 > y1:
            print((x1 + x2) // 2, (y1 + y2) // 2)
            break
PY
}
dump_ui() { adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1; adb shell cat /sdcard/ui.xml > "$OUT/ui.xml" 2>/dev/null; }
tap_text() {
  for _ in 1 2 3; do
    dump_ui
    xy=$(find_node "$1" tap)
    if [ -n "$xy" ]; then echo "tap '$1' at $xy"; adb shell input tap $xy; return 0; fi
    sleep 1
  done
  echo "no node with a real area for '$1'; using the keyboard"
  for _ in $(seq 1 10); do
    adb shell input keyevent KEYCODE_TAB
    sleep 1
    dump_ui
    if [ "$(find_node "$1" focus)" = focus ]; then adb shell input keyevent KEYCODE_ENTER; return 0; fi
  done
  ui_texts "UI tree when '$1' was not found"
  return 1
}
wait_for() { for _ in $(seq 1 "$2"); do ui_has "$1" && return 0; sleep 2; done; return 1; }
# Waits (bounded) for a line to show up in logcat. $1 fixed string, $2 tries, $3 file to keep.
wait_log() {
  for _ in $(seq 1 "$2"); do
    adb logcat -d > "${3:-$OUT/logcat-wait.txt}"
    grep -qF "$1" "${3:-$OUT/logcat-wait.txt}" && return 0
    sleep 1
  done
  return 1
}
# Title-screen and Settings-screen texts (fr/en, game-data/localization: title.new, settings.high_contrast).
TITLE_RE="Nouvelle carrière|New career"
SETTINGS_RE="Contraste élevé|High contrast"

# Back button: a sub-screen (Settings) consumes it and returns to the title screen;
# the app must stay alive. Before that, the title screen has no handler by design.
if tap_text "Paramètres|Settings" && wait_for "$SETTINGS_RE" 10; then
  # Keep the evidence of the Back press (the log is cleared before the Home step):
  # a failure here used to leave no trace of why the app process went away.
  adb logcat -c
  pid_settings=$(adb shell pidof "$PKG" | tr -d '\r')
  adb shell input keyevent KEYCODE_BACK
  if wait_for "$TITLE_RE" 10 && ! ui_has "$SETTINGS_RE" && [ -n "$(adb shell pidof "$PKG" | tr -d '\r')" ]; then
    note "OK: Back from a sub-screen returned to the title screen, app still alive"
    if wait_log "$BACK_MARK" 10; then
      note "OK: the history guard relayed Back to the app handler"
    else
      note "FAIL: the back handler left no trace in logcat"; fail=1
    fi
  else
    note "FAIL: Back from a sub-screen did not return to the title screen (pid before Back: ${pid_settings:-none}, now: $(adb shell pidof "$PKG" | tr -d '\r'))"; fail=1
    adb logcat -d > "$OUT/logcat-back.txt"
    echo "--- logcat after the failed Back (process, activity and console lines) ---"
    grep -E "footballlegacy|am_proc_died|am_finish|am_kill|Force finishing|Process .* has died|chromium|fl-lifecycle|FATAL|ANR" "$OUT/logcat-back.txt" | head -60
    ui_texts "UI tree after the failed Back"
  fi
else
  ui_texts "UI tree after tapping Settings"
  note "FAIL: could not open the Settings screen to test the Back button"; fail=1
fi

# Background: Home (onPause/onStop) must reach the page as visibilitychange.
pid_before=$(adb shell pidof "$PKG" | tr -d '\r')
adb logcat -c
adb shell input keyevent KEYCODE_HOME
if wait_log "$BACKGROUND_MARK" 15 "$OUT/logcat-home.txt"; then
  note "OK: visibilitychange reached the page when the app went to the background"
else
  note "FAIL: no visibilitychange seen after Home (onPause did not reach the WebView page)"; fail=1
fi
# Resume: the app comes back with its UI.
adb shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1 >/dev/null 2>&1
pid_after=$(adb shell pidof "$PKG" | tr -d '\r')
if [ -z "$pid_before" ] || [ "$pid_before" != "$pid_after" ]; then
  # monkey would silently restart a dead process: that is a cold start, not a resume.
  note "FAIL: not a resume, the process changed or died while in the background (before: ${pid_before:-none}, after: ${pid_after:-none})"; fail=1
elif wait_for "$TITLE_RE" 15; then
  note "OK: app resumed from the background with the same process (pid $pid_after) and its UI"
else
  note "FAIL: app did not show its UI after the background"; fail=1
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
