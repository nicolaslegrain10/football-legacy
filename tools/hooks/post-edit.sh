#!/usr/bin/env bash
# Claude Code PostToolUse hook: format the edited file and flag contract drift.
# Reads the hook JSON on stdin. Never blocks the agent (always exits 0).
input=$(cat)
file=$(printf '%s' "$input" | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("tool_input",{}).get("file_path",""))' 2>/dev/null)
[ -z "$file" ] && exit 0
case "$file" in
  *.rs) rustfmt --edition 2021 "$file" 2>/dev/null ;;
  *.ts|*.tsx|*.css) npx --no-install prettier --write "$file" >/dev/null 2>&1 ;;
esac
case "$file" in
  */crates/domain/*) echo "note: domain types changed — run tools/gen-contracts.sh" >&2 ;;
  */game-data/*.json) echo "note: game data changed — run: cargo run -q -p fl-simulation-cli -- validate-data" >&2 ;;
esac
exit 0
