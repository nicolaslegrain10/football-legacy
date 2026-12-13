#!/usr/bin/env bash
# E2E isolées par worktree : ports libres, artefacts Rust du worktree, journal complet
# en fichier et résumé court en sortie. Les serveurs sont toujours lancés depuis ce
# worktree (pas de réutilisation), donc ils servent le code de HEAD.
#
#   tools/e2e.sh                         # toute la suite
#   tools/e2e.sh tests/career.spec.ts    # cas ciblés (arguments passés à Playwright)
#
# Variables : FL_E2E_BRIDGE_PORT / FL_E2E_VITE_PORT (sinon ports libres tirés par l'OS),
# FL_E2E_SHARED_TARGET=1 pour garder un CARGO_TARGET_DIR externe (déconseillé).
set -euo pipefail

root=$(git rev-parse --show-toplevel)
cd "$root"

free_port() { python3 -I -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])'; }
export FL_E2E_BRIDGE_PORT=${FL_E2E_BRIDGE_PORT:-$(free_port)}
export FL_E2E_VITE_PORT=${FL_E2E_VITE_PORT:-$(free_port)}
if [ "$FL_E2E_BRIDGE_PORT" = "$FL_E2E_VITE_PORT" ]; then
  echo "e2e: ports identiques ($FL_E2E_BRIDGE_PORT), relancer" >&2
  exit 2
fi

# Artefacts Rust propres au worktree : un CARGO_TARGET_DIR partagé laisse un autre
# worktree écraser le binaire du pont entre sa compilation et son lancement.
if [ -n "${CARGO_TARGET_DIR:-}" ] && [ "${FL_E2E_SHARED_TARGET:-0}" != "1" ]; then
  case "$(realpath -m "$CARGO_TARGET_DIR")" in
    "$root"/*) ;;
    *) echo "e2e: CARGO_TARGET_DIR=$CARGO_TARGET_DIR est hors du worktree ; utilisation de $root/target"
       export CARGO_TARGET_DIR="$root/target" ;;
  esac
fi

sha=$(git rev-parse --short HEAD)
dirty=$(git status --porcelain --untracked-files=no | wc -l)
logdir="$root/target/e2e-logs"
mkdir -p "$logdir"
log="$logdir/$(date +%Y%m%d-%H%M%S)-$sha.log"
echo "e2e: HEAD $sha ($dirty fichier(s) suivi(s) modifié(s)), pont :$FL_E2E_BRIDGE_PORT, vite :$FL_E2E_VITE_PORT"
echo "e2e: journal complet $log"

start=$(date +%s)
set +e
{
  echo "HEAD $(git rev-parse HEAD) dirty=$dirty bridge=$FL_E2E_BRIDGE_PORT vite=$FL_E2E_VITE_PORT"
  pnpm --filter @fl/desktop exec playwright test "$@"
} >"$log" 2>&1
code=$?
set -e
dur=$(( $(date +%s) - start ))

# Résumé : compteurs Playwright, puis les erreurs utiles (40 lignes au plus).
grep -E '^\s+[0-9]+ (passed|failed|flaky|skipped|did not run)' "$log" || true
if [ "$code" -ne 0 ]; then
  grep -nE '✘|Error:|already used|Timed out|expect\(' "$log" | head -40 || true
fi
echo "e2e: code $code en ${dur} s"
exit "$code"
