#!/usr/bin/env bash
# Football Legacy runs offline: remove android.permission.INTERNET from the
# release variant of the generated Android project. The Tauri template declares
# it in the main manifest (needed only by `tauri android dev`, where the webview
# loads the Vite dev server). A release-only overlay with tools:node="remove"
# drops it from the release APK/AAB and leaves debug untouched.
# Run after `tauri android init`, from the repository root.
set -euo pipefail
dir="apps/desktop/src-tauri/gen/android/app/src/release"
mkdir -p "$dir"
cat > "$dir/AndroidManifest.xml" <<'XML'
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    xmlns:tools="http://schemas.android.com/tools">
    <uses-permission android:name="android.permission.INTERNET" tools:node="remove" />
</manifest>
XML
echo "release manifest overlay written to $dir/AndroidManifest.xml"
