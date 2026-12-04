# Recette — Football Legacy

Ce document décrit comment vérifier la version, ce qui a été réellement mesuré et ce qui reste à rejouer. Il ne contient que des résultats produits par une commande, avec leur date et leur commit.

## 1. Rejouer la recette automatisée

```bash
tools/recette.sh                    # tout, dont le soak de 2 000 carrières
SOAK_CAREERS=200 tools/recette.sh   # plus rapide
SKIP_E2E=1 tools/recette.sh         # sans navigateur
```

Le script écrit dans `target/recette/<date>-<sha>/` :

- `SUMMARY.md` : commit exact, machine, versions des outils, puis une ligne par étape (commande, code de sortie, durée, journal) ;
- un journal complet par étape (`cargo-test.log`, `soak.log`, `e2e.log`…) ;
- `demo-saves.sqlite` : les sauvegardes de démonstration ;
- `captures/` : une capture d'écran par écran principal (Playwright, config `apps/desktop/playwright.recette.config.ts`, hors `pnpm e2e`).

Une étape en échec n'arrête pas le script ; il se termine en code 1. Si l'arbre de travail n'est pas propre, `SUMMARY.md` le signale : les preuves ne valent alors pas pour le commit.

Commandes ajoutées à `football-legacy-sim` :

| Commande | Rôle |
|---|---|
| `soak --careers N --seed S [--threads T]` | N carrières complètes (13 ans → retraite) en autopilote, postes en rotation. Résultats par poste, note moyenne par âge, performances, échecs. Code 1 si une carrière échoue (erreur moteur, panique, saison incomplète, pas de retraite en 30 saisons). Tout est reproductible sauf les temps, quel que soit le nombre de threads (testé). |
| `demo-saves --db FICHIER --seed S` | Sauvegardes SQLite `demo-13`, `demo-18`, `demo-26`, `demo-34` (attaquant, graine fixe), relues et vérifiées (`integrity_check`). |

## 2. Recette humaine

Préparer : `pnpm install`, puis `pnpm bridge` et `pnpm dev`, ou l'application desktop. Pour les sauvegardes de démonstration :

```bash
cargo run --release -p fl-simulation-cli -- demo-saves --db apps/desktop/target/dev-saves.sqlite --seed 7
```

`pnpm bridge` lit `target/dev-saves.sqlite` dans `apps/desktop` : les quatre emplacements `demo-*` apparaissent alors dans l'écran « Sauvegardes ».

| # | Scénario | Résultat attendu | OK / KO, remarque |
|---|---|---|---|
| H1 | Nouvelle carrière (nom, poste, graine) | événement d'arrivée, puis hub de la semaine | |
| H2 | Une semaine : thème + intensité d'entraînement | rapport chiffré, évolution visible dans « Joueur » | |
| H3 | Événement narratif : choisir une option | conséquence affichée, entrée au journal | |
| H4 | Match complet avec interventions | QTE jouables au clavier, à la souris et à la manette ; résultat affiché = statistique enregistrée | |
| H5 | QTE automatiques (paramètres) | match sans intervention, score cohérent | |
| H6 | Sauvegarder, quitter, recharger | même état, même semaine | |
| H7 | Charger `demo-18` | premier contrat / entrée chez les seniors, écran « Contrat » lisible | |
| H8 | Charger `demo-26` | carrière senior : divisions, transferts, sélections, médias | |
| H9 | Charger `demo-34` | bilan de fin de carrière, retraite possible, biographie et Hall of Fame | |
| H10 | Avance rapide jusqu'au prochain match / fin de saison | s'arrête sur les événements | |
| H11 | Accessibilité : contraste élevé, texte 130 %, sans animation | lisible, rien de tronqué | |
| H12 | Anglais | aucun texte français résiduel | |
| H13 | Hors ligne | aucune requête réseau externe | |
| H14 | « Donne envie de jouer un match de plus » | appréciation libre du testeur | |

Noter pour chaque scénario la date, le commit (`git rev-parse HEAD`), la machine et l'écran concerné.

## 3. Résultats mesurés — 2026-12-04, commit `01abd8af`

Exécution : `tools/recette.sh` lancé le 2026-12-04 à 22:10:09 (+01:00) sur la branche `nicolaslegrain10/foo-14-qa-consolider-la-recette-et-les`, commit `01abd8afc146e6bec565de94676258126c12cd66` (= `main` `249e89bc` + l'outillage de ce ticket, sans changement du moteur ni de l'UI), arbre propre. Linux, 16 cœurs, cargo 1.100.1, node 26.8.1, pnpm 10.28.0. Journaux bruts : [recette/2026-12-04-01abd8af/](recette/2026-12-04-01abd8af/SUMMARY.md). Les 14 captures d'écran sont restées dans `target/recette/20261204T221009-01abd8af/captures/` (non versionnées) : `tools/recette.sh` les reproduit.

| Étape | Résultat | Durée |
|---|---|---|
| `cargo fmt --check`, `cargo clippy -D warnings` | OK | 2 s |
| `cargo test` | **218 passés** · 0 échec · 0 ignoré (domain 110, game-api 3, persistence 9, simulation 10 + 83 en intégration, simulation-cli 3) | 94 s |
| Front (typecheck, lint, Vitest) | OK · **33 passés** (qte 6, desktop 27) | 5 s |
| Prettier | OK | 1 s |
| `validate-data` | OK — 38 clubs, 51 événements, 4 agents, 3 viviers de noms | 0 s |
| `replay-check --seed 7` | OK — 27 commandes rejouées à l'identique (152 876 octets) | 0 s |
| `balance-report` (graine 42) | **ALL WITHIN TARGETS** (68 métriques) | 96 s |
| `soak --careers 2000 --seed 2026` | **2 000 carrières complètes, 0 échec** | 248 s |
| `demo-saves --seed 7` | OK — `demo-13`, `demo-18`, `demo-26`, `demo-34` écrites et relues | 1 s |
| `benchmark --careers 200` | 5,0 ms par saison jeune, 0,45 ms par semaine | 1 s |
| `pnpm e2e` | **9 passés · 1 échec** : `a11y.spec.ts` « main screens have no WCAG 2.1 AA violations » (contraste 4,08 sur `.min`, voir §5) | 24 s |
| Captures Playwright | 14 écrans capturés | 6 s |

### Carrières complètes par poste (soak, graine 2026, 250 carrières par poste)

| Poste | Retraités | Échecs | Âge de retraite (min–max) | Saisons | Matchs | Buts | Passes déc. | Buts/match | Héritage | Note max | Âge du pic |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Gk | 250 | 0 | 34,7 (33–35) | 22,7 | 119 | 2 | 4 | 0,02 | 255 | 60,9 | 32,5 |
| Cb | 250 | 0 | 34,5 (33–35) | 22,5 | 184 | 9 | 18 | 0,05 | 384 | 58,9 | 30,0 |
| Fb | 250 | 0 | 33,9 (33–35) | 21,9 | 184 | 8 | 19 | 0,04 | 328 | 57,0 | 29,0 |
| Dm | 250 | 0 | 34,3 (33–35) | 22,3 | 177 | 10 | 19 | 0,05 | 328 | 57,9 | 29,7 |
| Cm | 250 | 0 | 34,3 (33–35) | 22,3 | 180 | 12 | 33 | 0,07 | 321 | 58,0 | 29,4 |
| Am | 250 | 0 | 34,7 (33–35) | 22,7 | 157 | 27 | 34 | 0,17 | 190 | 60,9 | 30,3 |
| W | 250 | 0 | 34,7 (33–35) | 22,7 | 193 | 74 | 50 | 0,38 | 336 | 61,3 | 29,0 |
| St | 250 | 0 | 34,8 (33–35) | 22,8 | 179 | 94 | 39 | 0,52 | 359 | 61,8 | 29,6 |

### Trajectoire : note générale moyenne en fin de saison

| Poste | 14 | 16 | 18 | 20 | 23 | 26 | 30 | 34 |
|---|---|---|---|---|---|---|---|---|
| Gk | 50,1 | 53,0 | 55,4 | 57,3 | 59,1 | 60,2 | 60,8 | 61,3 |
| Cb | 44,0 | 48,1 | 51,7 | 54,6 | 56,8 | 58,2 | 58,9 | 57,9 |
| Fb | 42,0 | 46,2 | 49,7 | 52,5 | 54,9 | 56,3 | 56,8 | 54,6 |
| Dm | 43,0 | 47,2 | 50,6 | 53,3 | 55,7 | 57,2 | 57,9 | 57,9 |
| Cm | 43,1 | 47,3 | 50,7 | 53,5 | 55,8 | 57,3 | 58,0 | 57,4 |
| Am | 46,4 | 50,6 | 53,9 | 56,5 | 58,7 | 60,1 | 60,9 | 60,6 |
| W | 45,2 | 49,9 | 53,7 | 56,8 | 59,1 | 60,5 | 61,1 | 56,5 |
| St | 45,0 | 49,9 | 53,9 | 56,8 | 59,4 | 60,9 | 61,7 | 59,1 |

### Performances (soak, 16 threads)

44 977 saisons simulées en 247 s. Temps CPU : 87,3 ms par saison, 1,96 s par carrière complète. Taille de la sauvegarde JSON à la retraite : médiane 1 628 ko, p95 1 747 ko, max 1 828 ko.

## 4. Matrice exigences / code / tests / preuves (état de `main`)

| Exigence (lot) | Code | Tests automatisés | Preuve du 2026-12-04 |
|---|---|---|---|
| Création de carrière, monde déterministe (V0.1) | `simulation/worldgen.rs`, `game.rs` | `same_seed_same_commands_same_world`, `invalid_career_input_rejected`, E2E `create a career…` | cargo-test, e2e |
| Déterminisme et rejeu | `simulation/rng.rs`, `game.rs::replay` | `replay_from_command_log_is_identical`, `*_replays_identically` (pyramide, sélections, carrière complète), `soak_results_do_not_depend_on_thread_count` | replay-check, cargo-test |
| Entraînement hebdomadaire | `training.rs` | `training_focus_has_observable_effect`, `weekly_progress_is_recorded_for_charts` | cargo-test |
| Narration et chaînes (lots 4, 16) | `narrative.rs`, `game-data/events` | `narrative_choice_has_consequences`, `follow_up_events_chain_with_same_character`, `events_written_for_teenagers_never_reach_adults` | cargo-test, balance-report (narration senior) |
| Match, statistiques cohérentes | `match_engine.rs`, `quick_match.rs` | `match_statistics_are_coherent`, proptest, `ratings_are_clamped`, `a_statistical_match_is_consistent_with_its_goal_events` | cargo-test, balance-report |
| Interventions et QTE (V0.1, lot 5) | `intervention.rs`, `defending.rs`, `packages/qte` | `intervention_flow_choose_qte_resolve`, `qte_quality_is_monotonic_and_bounded`, `qte_outcomes_are_nuanced`, `defenders_and_keepers_get_coherent_interventions`, Vitest qte, E2E QTE clavier et gardien | cargo-test, front, e2e |
| Concurrence, temps de jeu (lot 1) | `career.rs` | `form_and_coach_trust_decide_the_starting_place`, `a_substitute_can_finish_without_intervening` | cargo-test |
| Avance rapide (lot 2) | `game.rs` | `advance_until_*`, E2E `fast-forward…` | cargo-test, e2e |
| Tous les postes (lot 5) | `defending.rs`, `autoplay.rs` | `a_benched_outfield_character_never_goes_in_goal`, balance-report « Legacy by position », **soak 8 postes** | balance-report, soak |
| Centres de formation (lot 6) | `career.rs` | `joining_an_academy_*`, `academy_trial_depends_on_the_player` | cargo-test |
| Contrats, agent (lot 9) | `employment.rs` | `tests/employment.rs` (17), E2E premier contrat | cargo-test, e2e |
| Divisions, prêts, transferts (lot 10) | `pyramid.rs` | `tests/pyramid.rs` (10), E2E pyramide | cargo-test, e2e |
| Monde multi-pays (lot 11) | `quick_match.rs`, `worldgen.rs` | `tests/world.rs` (6) | cargo-test, balance-report |
| Sélections (lot 12) | `international.rs` | `tests/international.rs` (7) | cargo-test |
| Rival, médias, sponsors, vie (lot 13) | `life.rs` | `tests/life.rs` (9) | cargo-test |
| Vieillissement, retraite, Hall of Fame (lot 14) | `lifecycle.rs`, `legacy.rs` | `tests/legacy.rs` (6), E2E Hall of Fame, **soak : 2 000/2 000 retraites** | cargo-test, soak, e2e |
| Accessibilité (lot 15) | `apps/desktop/src` | `a11y.spec.ts` (2), E2E mode accessibilité, remappage | e2e : **1 échec** (§5) |
| Sauvegardes, intégrité, compatibilité | `crates/persistence` | 9 tests persistence, `saves_from_before_lot_*_still_load`, E2E sauvegarde/import, `demo_saves_are_written_and_reloadable` | cargo-test, demo-saves, e2e |
| Textes fr/en | `game-data/localization` | parité des clés et placeholders (Vitest) | front |
| Desktop Tauri | `apps/desktop/src-tauri` | smoke natif, builds Linux/Windows | CI uniquement (non relancé localement) |

## 5. Écarts constatés

1. **CI `main` rouge.** Run 47367378312 (commit `249e89bc`, 2026-12-04 15:40 UTC) : rust, frontend, coverage, native-smoke et desktop (Linux, Windows) verts ; **e2e en échec** sur `tests/a11y.spec.ts:20` : contraste 4,08 (au lieu de 4,5) pour la minute du fil de match (`li:nth-child(1) > .min`, `#70867c` sur `#0f2620`). Reproduit localement ci-dessus. Non corrigé ici : la correction est dans la PR #14 (FOO-5).
2. **Héritage du meneur (Am) bas** : 190 contre 359 pour l'attaquant (ratio 0,53). `balance-report` ne contrôle que Cm, Cb et Gk (cible 0,6–1,5) : Am, W, Fb et Dm ne sont pas sous contrôle. À traiter dans un ticket d'équilibrage.
3. **Gardien sans déclin** : sa note moyenne monte encore entre 30 et 34 ans (60,8 → 61,3), pic moyen à 32,5 ans. Plausible pour un gardien, mais à valider en design.
4. **Déclin marqué de l'ailier** : −4,6 points entre 30 et 34 ans, contre −0,3 pour le Dm.
5. **Âge de retraite** : toujours entre 33 et 35 ans, car l'autopilote prend sa retraite à 35 ans (ou dès 33 ans sans contrat). Ce chiffre mesure la règle de l'autopilote, pas un choix de joueur.
6. **Taille des sauvegardes** : ~1,6 Mo en fin de carrière (US-046 reporté).
7. **Revue indépendante** : toujours non réalisée sur l'ensemble du code. Ce ticket n'a fait qu'une auto-revue de son propre outillage.
8. **Non mesuré** : FPS des QTE, latence IPC Tauri, mémoire de l'application desktop, smoke natif local (fait en CI seulement), Android.

## 6. À rejouer après les merges

La « version intégrée » visée par FOO-14 inclut des PR encore ouvertes et non mergées au 2026-12-04 : #14 (FOO-5, cadence des QTE), #15 (FOO-6), #16 (FOO-7), #17 (FOO-8), #18 (FOO-12, Android), #19 (FOO-13, tactile). Aucun des résultats ci-dessus ne les couvre. Après leur merge :

1. `tools/recette.sh` sur le commit de `main` obtenu, puis versionner `SUMMARY.md` et les journaux dans `docs/quality/recette/<date>-<sha>/`.
2. Vérifier que `a11y.spec.ts` passe (corrigé par #14) et que la CI `main` est entièrement verte.
3. Comparer le soak (même graine 2026) aux tableaux du §3 : les QTE contextualisés (#15–#17) et la cadence (#14) peuvent changer les statistiques de match, donc buts, héritage et trajectoires.
4. Ajouter à la recette humaine : 10 QTE par match complet (#14), QTE de frappe, penalty, tête, dribble, passe, contrôle, défense et gardien (#15–#17), APK/AAB et QTE tactiles sur appareil Android (#18, #19). Ces derniers demandent un SDK Android et un appareil, absents de la machine de recette.
