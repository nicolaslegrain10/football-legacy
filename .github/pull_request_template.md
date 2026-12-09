<!-- Titre de la PR = titre du ticket Linear. Workflow : docs/project/LINEAR_WORKFLOW.md -->

Fixes FOO-

## Problème

## Solution / plan

## CR des tests

<!-- Recopier la sortie réelle : commande, passés / échoués / ignorés, durée. Une suite non lancée s'écrit « Non lancée : raison ». -->

| Suite | Commande | Résultat | Durée |
|---|---|---|---|
| Rust | `cargo test` | | |
| Front | `pnpm -r typecheck && pnpm -r lint && pnpm -r test` | | |
| E2E | `pnpm e2e` | | |

- [ ] Bug corrigé ⇒ test de non-régression
- [ ] Règle de simulation modifiée ⇒ `balance-report` + analyse d'impact
- [ ] `crates/domain` modifié ⇒ `tools/gen-contracts.sh`
- [ ] Textes affichés dans `game-data/localization/{fr,en}.json`

## Limites
