---
name: continuous-game-improvement
description: Audit Football Legacy for real problems (bugs, regressions, tech debt, performance, simulation coherence, balance, narrative repetition, accessibility, UX, coverage, docs, dependencies, security) and fix the justified ones through the standard workflow.
---

# Amélioration continue

Ne jamais inventer d'anomalie pour « avoir quelque chose à faire ». Si rien n'est justifié, écrire un rapport disant qu'aucune action n'est nécessaire.

## 1. Collecter les preuves (exécuter, ne pas supposer)
```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -q --release -p fl-simulation-cli -- validate-data
cargo run -q --release -p fl-simulation-cli -- balance-report --matches 3000 --careers 200
cargo run -q --release -p fl-simulation-cli -- replay-check --seed 7
cargo run -q --release -p fl-simulation-cli -- benchmark --careers 200
pnpm -r typecheck && pnpm -r lint && pnpm -r test
pnpm e2e
cargo audit || true   # si installé
```
Lire aussi : docs/project/BACKLOG.md (anomalies ouvertes), docs/quality/*.md (dernières mesures), `event frequency` du balance-report (répétitivité).

## 2. Pour chaque problème réel
| Champ | Contenu |
|---|---|
| Preuve | sortie de commande, test, capture, fichier:ligne |
| Sévérité | P0 bloquant … P4 extension |
| Cause | analyse |
| Correction | proposition minimale |

Créer ou mettre à jour la User Story correspondante dans docs/project/BACKLOG.md (pas de doublon).

## 3. Corriger (selon priorité et autorisations de CLAUDE.md)
Workflow : critères d'acceptation → test qui échoue → correction → tests → revue indépendante (agent `code-reviewer`) → correction → re-tests → documentation → commit conventionnel. Trois boucles de correction au maximum, ensuite documenter le blocage et demander un arbitrage.

## 4. Rapport
Mettre à jour docs/quality/QUALITY_REPORT.md : ce qui a été trouvé, corrigé, reporté, et les mesures avant/après.
