# Rapport qualité

## FOO-14 — recette de la version intégrée (2026-12-12, commit `4cd24187`)
Recette rejouée par `tools/recette.sh` (`SKIP_E2E=1`) sur `main` `4cd2418732ed2af7c1a3507406b842b141707808`, qui contient les PR #14 à #19. Détail, matrice exigences/code/tests et écarts : [RECETTE.md](RECETTE.md) ; journaux bruts : [recette/2026-12-12-4cd24187/](recette/2026-12-12-4cd24187/SUMMARY.md).

| Suite | Résultat |
|---|---|
| fmt, clippy, Prettier | OK |
| `cargo test` | 356 passés · 0 échec · 2 ignorés |
| `cargo test --release -p fl-simulation-cli -- --ignored` | 2 passés |
| Vitest | 224 passés (qte 137, desktop 87) |
| `validate-data`, `replay-check --seed 7` | OK |
| `balance-report` | ALL WITHIN TARGETS (75 métriques) |
| `soak --careers 2000` | 2 000 carrières complètes sur les 8 postes, 0 échec |
| `demo-saves` | 4 sauvegardes écrites et relues |
| `pnpm e2e`, captures | **Non lancés** (verrou de ports refusé dans cette session) |

Écart nouveau : les défenseurs marquent 0,23 but par match au `4cd24187` (RECETTE.md §5, écart 8 ; mesure antérieure à #34 / FOO-9, non rejouée depuis). Non vérifié : CI GitHub de `main`, Android, revue indépendante (FOO-43), recette humaine (FOO-44).

Historique de la recette du 2026-12-04 (commit `01abd8af`, avant #14 à #19) : [recette/2026-12-04-01abd8af/](recette/2026-12-04-01abd8af/SUMMARY.md), 218 tests Rust et 33 tests Vitest passés.

## Lot 16 — audit d'amélioration continue (2026-12-04)
Mesures relancées : fmt, clippy, 215 tests Rust, Vitest (33), 10 scénarios E2E (dont 2 d'accessibilité), validate-data, replay-check, `balance-report` sur les graines 42, 7 et 99, benchmark (7,9 ms par saison jeune), diagnostic d'une carrière de 13 à 36 ans (80-130 ms par saison senior, sauvegarde de 1,5 à 1,8 Mo). `cargo audit` n'est pas installé localement : il tourne en CI.

| Problème | Sévérité | Avant | Après |
|---|---|---|---|
| Événements d'adolescents déclenchés chez les adultes (US-041) | P2 | 4 événements sans limite d'âge | limites d'âge + règle de validation + test |
| Événement « fatigue » répétitif en seniors (US-042) | P2 | 32 % des événements seniors | événement le plus fréquent : 17 % |
| Peu de contenu adulte (US-043) | P2 | 23 événements distincts | 25 dans le rapport, 5 événements seniors ajoutés |
| Clubs jeunes conservés (US-044) | P3 | 48 clubs à 19 ans | clubs jeunes retirés ; sauvegarde à 26 ans : 1,56 Mo |
| Sponsors hors cible avec la graine 7 (US-045) | P3 | 0,82 | 0,54 à 0,68 selon la graine |

Reportés : US-046 (taille de sauvegarde), US-047 (sélections issues du monde simulé), US-048 (noms des sélections traduits).
La revue indépendante par agent n'a pas été relancée (elle avait été interrompue à la demande de l'utilisateur) ; auto-revue des changements faite.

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
