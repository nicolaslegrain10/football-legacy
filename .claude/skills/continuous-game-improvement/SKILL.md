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
Lire aussi : les tickets Linear de l'équipe `FOO`, tous statuts confondus (`mcp__linear__list_issues`, en paginant), docs/project/BACKLOG.md (historique V0.x), docs/quality/*.md (dernières mesures), `event frequency` du balance-report (répétitivité).

## 2. Pour chaque problème réel
| Champ | Contenu |
|---|---|
| Preuve | sortie de commande, test, capture, fichier:ligne |
| Sévérité | P0 bloquant … P4 extension |
| Cause | analyse |
| Correction | proposition minimale |

Le backlog vit dans Linear (voir docs/project/LINEAR_WORKFLOW.md) :
- un ticket ouvert couvre déjà le problème → commentaire signé avec la nouvelle preuve, pas de nouveau ticket ;
- sinon → ticket `Todo` au format de `/audit` (user story, critères Gherkin, preuves, priorité P0→Urgent, P1→High, P2→Medium, P3/P4→Low). Ne pas poser le label `auto-code` : le mainteneur délègue lui-même.

## 3. Corriger (selon priorité et autorisations de CLAUDE.md)
Seulement pour un ticket confié (label `auto-code` ou demande explicite), et en suivant docs/project/LINEAR_WORKFLOW.md : ticket `In Progress`, une branche par ticket (`gitBranchName` Linear), PR `Fixes FOO-n`, ticket `In Review`, jamais de merge ni de `Done` manuel.
Workflow : critères d'acceptation → test qui échoue → correction → tests → revue indépendante (agent `code-reviewer`) → correction → re-tests → documentation → commit conventionnel citant le ticket. Trois boucles de correction au maximum, ensuite label `auto-code:blocked` + commentaire signé avec l'erreur exacte, et demander un arbitrage.

## 4. Rapport
Mettre à jour docs/quality/QUALITY_REPORT.md : ce qui a été trouvé, corrigé, reporté, et les mesures avant/après.
