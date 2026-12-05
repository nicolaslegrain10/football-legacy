#!/usr/bin/env bash
# Acceptance run (FOO-14): replays every automated check on the current commit and
# keeps dated, traceable evidence in target/recette/<date>-<sha>/.
#
#   tools/recette.sh                 # everything (soak: 2000 careers)
#   SOAK_CAREERS=200 tools/recette.sh   # positive integer
#   STEP_TIMEOUT=600 tools/recette.sh    # per-step bound, seconds (default 3600)
#   SKIP_E2E=1 tools/recette.sh      # no browser available
#
# Each step's full log is kept; SUMMARY.md lists command, exit code and duration.
# A failing step does not stop the run; the script exits 1 if any step failed.
set -uo pipefail
cd "$(dirname "$0")/.."
root=$PWD

soak_careers=${SOAK_CAREERS:-2000}
if ! [[ "$soak_careers" =~ ^[1-9][0-9]*$ ]]; then
  echo "SOAK_CAREERS must be a positive integer (got: $soak_careers)" >&2
  exit 2
fi
# Upper bound per step, in seconds (the soak and the E2E are the longest).
step_timeout=${STEP_TIMEOUT:-3600}

sha=$(git rev-parse HEAD)
dirty=$(git status --porcelain | wc -l)
stamp=$(date +%Y%m%dT%H%M%S)
out="target/recette/${stamp}-${sha:0:8}"
mkdir -p "$out/captures"
export RECETTE_OUT="$out"
summary="$out/SUMMARY.md"
failed=0

{
  echo "# Recette — $(date -Iseconds)"
  echo
  echo "- Commit : \`$sha\` ($(git rev-parse --abbrev-ref HEAD))$([ "$dirty" -gt 0 ] && echo " — **arbre modifié : $dirty fichier(s)**")"
  echo "- Machine : $(uname -sr), $(nproc) cœurs"
  echo "- Outils : $(cargo --version), node $(node --version 2>/dev/null || echo absent), pnpm $(pnpm --version 2>/dev/null || echo absent)"
  echo
  echo "| Étape | Commande | Code | Durée | Journal |"
  echo "|---|---|---|---|---|"
} >"$summary"

step() {
  local name=$1
  shift
  local log="$out/$name.log" t0 t1 code
  echo "==> $name: $*"
  t0=$(date +%s)
  timeout "$step_timeout" bash -c "$*" >"$log" 2>&1
  code=$?
  # Logs are versioned: never keep the absolute path of the machine that ran them.
  sed -i "s|$root/||g; s|$root|.|g" "$log"
  t1=$(date +%s)
  [ "$code" -ne 0 ] && failed=1
  echo "| $name | \`$*\` | $code | $((t1 - t0)) s | [$name.log]($name.log) |" >>"$summary"
  echo "    exit $code in $((t1 - t0)) s (log: $log)"
}

step fmt "cargo fmt --all -- --check"
step clippy "cargo clippy --all-targets -- -D warnings"
step cargo-test "cargo test"
step front "pnpm -r typecheck && pnpm -r lint && pnpm -r test"
step prettier "pnpm format:check"
step validate-data "cargo run -q -p fl-simulation-cli -- validate-data"
step replay-check "cargo run -q --release -p fl-simulation-cli -- replay-check --seed 7"
step balance-report "cargo run -q --release -p fl-simulation-cli -- balance-report"
step soak "cargo run -q --release -p fl-simulation-cli -- soak --careers $soak_careers --seed 2026"
step demo-saves 'cargo run -q --release -p fl-simulation-cli -- demo-saves --db "$RECETTE_OUT/demo-saves.sqlite" --seed 7'
step soak-tests "cargo test -q --release -p fl-simulation-cli -- --ignored"
step benchmark "cargo run -q --release -p fl-simulation-cli -- benchmark --careers 200"
if [ -z "${SKIP_E2E:-}" ]; then
  step e2e "pnpm e2e"
  step captures 'RECETTE_DIR="../../$RECETTE_OUT/captures" pnpm --filter @fl/desktop recette:captures'
else
  echo "| e2e, captures | — | non lancées (SKIP_E2E) | — | — |" >>"$summary"
fi

{
  echo
  echo "Résultat : $([ $failed -eq 0 ] && echo 'toutes les étapes ont réussi' || echo '**au moins une étape a échoué**')."
} >>"$summary"
echo "Summary: $summary"
exit $failed
