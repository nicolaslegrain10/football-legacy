# Rapport qualité — V0.1 (2026-12-04)

## Tests exécutés (résultats réels)
| Suite | Résultat |
|---|---|
| `cargo test` (unitaires, intégration, proptest) | **110 tests OK** (domain 75 · simulation unit 10 · intégration 16 · persistence 7 · game-api 2) |
| `cargo clippy --all-targets -D warnings`, `cargo fmt --check` | OK |
| Vitest (`packages/qte`, `apps/desktop`) | **12 tests OK** |
| Typecheck TS strict, ESLint, Prettier | OK |
| Playwright E2E (vrai moteur Rust) | **2/2 OK** |
| `validate-data` | OK |
| `replay-check --seed 7` | OK (identique) |
| `balance-report` 3 000 matchs / 200 carrières | ALL WITHIN TARGETS |
| Smoke natif Tauri (Linux, Xvfb) | OK : écran titre affiché via IPC |
| **CI GitHub Actions (PR #1)** | ✅ rust, frontend, e2e, desktop Linux, desktop Windows (y compris `cargo audit`) |

Premier run CI sur `main` : échec sur `cargo fmt --check` (shell Tauri non formaté), corrigé dans la PR #1.

## Anomalies trouvées et corrigées
| Sévérité | Anomalie | Correction | Test de non-régression |
|---|---|---|---|
| Majeure | Notes de match pouvant dépasser 10 (trouvé par proptest) | clamp 3-10 | `ratings_are_clamped` |
| Majeure | Une mesure QTE `NaN`/infinie envoyée par l'UI empoisonnait les résultats et pouvait rendre une sauvegarde illisible | rejet des mesures non finies | `qte_quality_is_monotonic_and_bounded` |
| Majeure | Résultat affiché d'une action (« À côté ») différent de la statistique enregistrée (tir cadré arrêté) quand l'exécution était très mauvaise | le résultat affiché suit toujours l'événement enregistré | `qte_outcomes_are_nuanced` |
| Mineure | Champs texte de création sans longueur maximale | limite à 40 caractères | `invalid_career_input_rejected` |
| Mineure | Flux E2E : l'UI entrait directement dans une partie déjà en mémoire | l'écran titre s'affiche toujours et propose « Continuer » | E2E |
| Mineure | Minute affichée au tableau de score ≠ minute de l'intervention | affichage aligné | visuel |

## Revue de code
La revue indépendante par un agent dédié a été **interrompue avant son rapport** ; ses conclusions ne sont donc pas disponibles. Une auto-revue ciblée a été faite (non-déterminisme : aucun `HashMap`, horloge ni RNG global dans le moteur ; indexations sur identifiants internes uniquement ; entrées IPC validées). Une revue indépendante complète reste à faire avant V0.2.

## Dette et points d'attention
- Couverture non mesurée (`cargo llvm-cov` à ajouter en CI).
- Avertissement CI : actions GitHub en Node 20 dépréciées (montée de version des actions à faire).
- Bundle JS de 1,7 Mo (Phaser) : US-024.
