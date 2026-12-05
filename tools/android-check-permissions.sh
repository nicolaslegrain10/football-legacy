#!/usr/bin/env bash
# Fails if the merged release manifest still requests android.permission.INTERNET
# (or if no merged release manifest exists). Run after the release build.
set -euo pipefail
root="apps/desktop/src-tauri/gen/android/app/build/intermediates"
mapfile -t files < <(find "$root" -path '*merged_manifests*' -ipath '*release*' -name AndroidManifest.xml)
[ "${#files[@]}" -gt 0 ] || { echo "no merged release manifest found under $root" >&2; exit 1; }
for f in "${files[@]}"; do
  echo "== $f"
  grep -n 'uses-permission' "$f" || echo "(no permission)"
  if grep -q 'android.permission.INTERNET' "$f"; then
    echo "FAIL: INTERNET is still requested in $f" >&2
    exit 1
  fi
done
echo "OK: release manifest has no INTERNET permission"
