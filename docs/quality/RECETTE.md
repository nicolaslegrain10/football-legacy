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
| `soak --careers N --seed S [--threads T]` | N carrières complètes (13 ans → retraite) en autopilote, postes en rotation. Résultats par poste, note moyenne par âge, performances, échecs. Code 1 si une carrière échoue (erreur moteur, refus d'une offre, panique, saison incomplète, pas de retraite en 30 saisons), avec la graine et l'index de la carrière dans le message ; code 2 si N = 0. Tout est reproductible sauf les temps, quel que soit le nombre de threads (testé). |
| `demo-saves --db FICHIER --seed S` | Sauvegardes SQLite `demo-13`, `demo-18`, `demo-26`, `demo-34` (attaquant, graine fixe), tirées d'**une seule** carrière sans retraite avant l'âge visé ; l'âge exact est exigé (erreur sinon), l'état relu est comparé en entier, `integrity_check` vérifié. Libellé neutre, sans texte localisé : `demo-26 · 26 · seed 7`. |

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

## 3. Résultats mesurés — 2026-12-12, commit `4cd24187`

Exécution : `tools/recette.sh` (avec `SKIP_E2E=1`) lancé le 2026-12-12 à 18:10:04 (+01:00) sur `main` `4cd2418732ed2af7c1a3507406b842b141707808`, qui contient #14 à #19 (cadence, QTE contextualisés, Android, tactile), #20 à #31 et #33 (#32 a été fermée sans merge), arbre propre. Linux, 16 cœurs, cargo 1.100.1, node 26.8.1, pnpm 10.28.0. Journaux bruts : [recette/2026-12-12-4cd24187/](recette/2026-12-12-4cd24187/SUMMARY.md) (chemins de la machine retirés). **`pnpm e2e` et les captures n'ont pas été rejoués** : la commande de sérialisation des ports (`flock` sur le verrou partagé) a été refusée à l'exécution dans l'environnement de cette session ; ils restent à rejouer (§6).

| Étape | Résultat | Durée |
|---|---|---|
| `cargo fmt --check`, `cargo clippy -D warnings` | OK | 22 s |
| `cargo test` | **356 passés** · 0 échec · 2 ignorés (les 2 carrières entières, rejouées ci-dessous) | 103 s |
| `cargo test --release -p fl-simulation-cli -- --ignored` | **2 passés** · 0 échec | 12 s |
| Front (typecheck, lint, Vitest) | OK · **224 passés** (qte 137, desktop 87) | 7 s |
| Prettier | OK | 2 s |
| `validate-data` | OK — 38 clubs, 7 compétitions, 51 événements, 4 agents, 3 viviers de noms, 10 pays | 4 s |
| `replay-check --seed 7` | OK — 27 commandes rejouées à l'identique (154 063 octets) | 18 s |
| `balance-report` (graine 42) | **ALL WITHIN TARGETS** (75 métriques) | 128 s |
| `soak --careers 2000 --seed 2026` | **2 000 carrières complètes, 0 échec** | 367 s |
| `demo-saves --seed 7` | OK — `demo-13`, `demo-18`, `demo-26`, `demo-34` écrites et relues | 2 s |
| `benchmark --careers 200` | 6,0 ms par saison jeune, 0,55 ms par semaine | 1 s |
| `pnpm e2e`, captures Playwright | **Non lancés** (voir ci-dessus) | — |

### Carrières complètes par poste (soak, graine 2026, 250 carrières par poste)

| Poste | Retraités | Échecs | Âge de retraite (min–max) | Saisons | Matchs | Buts | Passes déc. | Buts/match | Héritage | Note max | Début du plateau |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Gk | 250 | 0 | 34,8 (33–35) | 22,8 | 121 | 2 | 7 | 0,02 | 284 | 61,0 | 25,2 |
| Cb | 250 | 0 | 34,8 (33–35) | 22,8 | 183 | 43 | 26 | 0,23 | 458 | 59,8 | 25,8 |
| Fb | 250 | 0 | 34,5 (33–35) | 22,5 | 190 | 43 | 46 | 0,23 | 475 | 58,3 | 25,6 |
| Dm | 250 | 0 | 34,6 (33–35) | 22,6 | 176 | 29 | 31 | 0,16 | 370 | 58,8 | 25,7 |
| Cm | 250 | 0 | 34,7 (33–35) | 22,7 | 175 | 32 | 55 | 0,18 | 408 | 59,0 | 25,7 |
| Am | 250 | 0 | 34,8 (33–35) | 22,8 | 156 | 29 | 40 | 0,18 | 220 | 61,3 | 25,8 |
| W | 250 | 0 | 34,8 (33–35) | 22,8 | 193 | 71 | 57 | 0,37 | 369 | 61,6 | 25,7 |
| St | 250 | 0 | 34,9 (33–35) | 22,9 | 182 | 80 | 45 | 0,44 | 346 | 61,7 | 25,8 |

### Trajectoire : note générale moyenne en fin de saison (effectif entre parenthèses à 34 ans)

| Poste | 14 | 16 | 18 | 20 | 23 | 26 | 30 | 34 |
|---|---|---|---|---|---|---|---|---|
| Gk | 50,1 | 53,0 | 55,5 | 57,4 | 59,2 | 60,3 | 60,9 | 61,3 (226) |
| Cb | 44,1 | 48,4 | 52,2 | 55,2 | 57,6 | 59,0 | 59,8 | 58,2 (229) |
| Fb | 42,2 | 46,7 | 50,4 | 53,5 | 56,0 | 57,5 | 58,1 | 54,5 (195) |
| Dm | 43,2 | 47,5 | 51,0 | 53,9 | 56,5 | 58,0 | 58,8 | 58,1 (208) |
| Cm | 43,3 | 47,7 | 51,2 | 54,2 | 56,7 | 58,2 | 59,0 | 57,6 (214) |
| Am | 46,5 | 50,9 | 54,2 | 56,8 | 59,1 | 60,5 | 61,3 | 60,8 (228) |
| W | 45,3 | 50,0 | 53,9 | 57,0 | 59,3 | 60,8 | 61,4 | 56,6 (234) |
| St | 45,1 | 49,9 | 53,8 | 56,8 | 59,4 | 60,9 | 61,7 | 58,8 (239) |

Jusqu'à 30 ans l'effectif est de 250 par poste ; à 34 ans seuls les survivants entrent dans la moyenne : ne pas lire la différence 30 → 34 ans comme un déclin sans tenir compte de l'effectif.

### Performances (soak, 16 threads)

45 440 saisons simulées en 366,9 s d'horloge : 128,7 ms par saison et 2 925 ms par carrière, mesurés dans chaque thread, donc gonflés par la contention (pas du temps CPU). Taille de la sauvegarde JSON à la retraite : médiane 1 651 ko, p95 1 750 ko, max 1 830 ko. La machine pouvait être partagée avec d'autres compilations pendant cette exécution : les durées sont indicatives.

### Comparaison avec la recette du 2026-12-04 (avant #14 à #19)

- Tous les contrôles exécutés passent ; le rejeu est identique et aucune carrière n'échoue.
- La durée des carrières est stable (retraite à 33–35 ans, ~22,7 saisons). Le soak met 367 s contre 247 s pour 1 % de saisons en plus ; machine possiblement chargée, donc aucune régression de performance n'est établie sans mesure à machine au repos.
- Les buts des défenseurs ont changé avec les QTE contextualisés (#15 à #17) : voir l'écart 8 du §5.

## 3 bis. Historique — 2026-12-04, commit `01abd8af` (avant #14 à #19)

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
| `soak --careers 2000 --seed 2026` | **2 000 carrières complètes, 0 échec** | 248 s dans le [récapitulatif](recette/2026-12-04-01abd8af/SUMMARY.md), dont 247,0 s mesurées par le [soak](recette/2026-12-04-01abd8af/soak.log) |
| `demo-saves --seed 7` | OK — `demo-13`, `demo-18`, `demo-26`, `demo-34` écrites et relues | 1 s |
| `benchmark --careers 200` | 5,0 ms par saison jeune, 0,45 ms par semaine | 1 s |
| `pnpm e2e` | **9 passés · 1 échec** : `a11y.spec.ts` « main screens have no WCAG 2.1 AA violations » (contraste 4,08 sur `.min`, échec intermittent, voir §5) | 24 s |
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

« Âge du pic » est l’âge de la note maximale dans ce journal historique. Ce n’est pas le « début du plateau » calculé par l’outillage ultérieur.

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

Les moyennes à 34 ans ne portent que sur les carrières encore présentes à cet âge ; le journal historique ne ventile pas leurs effectifs. Elles ne sont donc pas directement comparables à celles de 30 ans.

### Performances (soak, 16 threads)

44 977 saisons simulées en 247,0 s d'horloge (248 s pour l'étape complète dans le récapitulatif). Taille de la sauvegarde JSON à la retraite : médiane 1 628 ko, p95 1 747 ko, max 1 828 ko. Ces durées caractérisent cette exécution sur cette machine, et non le temps CPU du moteur.

## 4. Matrice exigences / code / tests / preuves (état de `main` au `4cd24187`)

**Non couvert par cette matrice** : #34 (FOO-9, état tactique unifié, QTE et résolution des actions, `e165a9c`), mergée sur `main` après cette recette. Elle modifie `intervention.rs` et `defensive_qte.rs`, ajoute `tactical_state.rs` et change la résolution des actions (`career.spec.ts` passe de 4-2 à 2-1, la borne de silence de `cadence.rs` de 25 à 27 min). Aucune preuve ci-dessous ne la concerne ; les mesures du §3 et l'écart 8 du §5 datent d'avant #34.

| Exigence (lot) | Code | Tests automatisés | Preuve (2026-12-12, hors E2E non rejoué) |
|---|---|---|---|
| Création de carrière, monde déterministe (V0.1) | `simulation/worldgen.rs`, `game.rs` | `same_seed_same_commands_same_world`, `invalid_career_input_rejected`, E2E `create a career…` | cargo-test, e2e |
| Déterminisme et rejeu | `simulation/rng.rs`, `game.rs::replay` | `replay_from_command_log_is_identical`, `*_replays_identically` (pyramide, sélections), `a_full_career_has_a_coherent_biography_and_replays` (carrière complète), `truncated_soak_covers_every_position_whatever_the_thread_count` et `full_careers_retire_and_are_reproducible_across_thread_counts` (soak) | replay-check, cargo-test |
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
| Accessibilité (lot 15) | `apps/desktop/src` | `a11y.spec.ts` (2), E2E mode accessibilité, remappage | e2e : **1 échec intermittent** (§5) |
| Sauvegardes, intégrité, compatibilité | `crates/persistence` | 9 tests persistence, `saves_from_before_lot_*_still_load`, E2E sauvegarde/import, `demo_saves_hit_the_exact_ages_with_a_neutral_label`, `demo_saves_reach_the_exact_ages_for_seeds_7_and_4` | cargo-test, demo-saves, e2e |
| Textes fr/en | `game-data/localization` | parité des clés et placeholders (Vitest) | front |
| Cadence des interventions : 10 QTE par match complet (#14) | `intervention.rs` | `tests/cadence.rs` (11) | cargo-test |
| QTE contextualisés : frappe, penalty, tête, dribble, passe, contrôle, défense, gardien (#15 à #17) | `intervention.rs`, `defending.rs` | `tests/field_qte.rs` (20), `tests/gesture_qte.rs` (13), `tests/defensive_qte.rs` (19), Vitest qte (137) | cargo-test, front |
| Moteur transactionnel, données injectées, sauvegardes validées (#21 à #23) | `game-api`, `persistence` | `tests/data_injection.rs` (10), `game-api/tests/resilience.rs` (3), `tests/continuous.rs` (6) | cargo-test |
| Android : APK/AAB, QTE tactiles, cycle de vie (#18, #19) | `apps/desktop/src-tauri`, `apps/desktop/src` | scripts `tools/android-*.sh`, Vitest desktop (87) | **Non rejoué** : pas de SDK ni d'appareil Android sur la machine de recette |
| Desktop Tauri | `apps/desktop/src-tauri` | smoke natif, builds Linux/Windows | CI uniquement (non relancé localement) |

## 5. Écarts constatés

1. **Échec e2e intermittent.** Run 47367378312 (commit `249e89bc`, 2026-12-04 15:40 UTC) : rust, frontend, coverage, native-smoke et desktop (Linux, Windows) verts ; **e2e en échec** sur `tests/a11y.spec.ts:20` : contraste 4,08 (au lieu de 4,5) pour la minute du fil de match (`li:nth-child(1) > .min`, `#70867c` sur `#0f2620`). Reproduit localement ci-dessus. Mais le même test **passe** sur la PR #20 (run 47427532098, après relance), dont l'UI est identique à `main` : l'échec est intermittent, pas déterministe. Non corrigé ici ; ne pas présenter la CI de `main` comme durablement rouge.
2. **Héritage du meneur (Am) bas** : 190 contre 359 pour l'attaquant (ratio 0,53) le 2026-12-04 ; 220 contre 346 le 2026-12-12 (ratio 0,64), toujours le plus bas des huit postes. `balance-report` ne contrôle que Cm, Cb et Gk (cible 0,6–1,5) : Am, W, Fb et Dm ne sont pas sous contrôle. À traiter dans un ticket d'équilibrage.
3. **Gardien : déclin non établi** (chiffres du 2026-12-04, §3 bis ; le 2026-12-12 : 60,9 à 30 ans, 61,3 à 34 ans avec 226 survivants sur 250). La note moyenne passe de 60,8 à 61,3 entre 30 et 34 ans, mais les joueurs déjà retraités sont absents de la seconde moyenne (biais du survivant, §3) : on ne peut pas attribuer cette variation au vieillissement. À mesurer sur une cohorte fixe avant toute conclusion de design.
4. **Déclin marqué de l’ailier** : −4,6 points entre 30 et 34 ans le 2026-12-04, −4,8 le 2026-12-12 (61,4 → 56,6, 234 survivants), contre −0,7 pour le Dm ; mesure soumise au biais du survivant (§3).
5. **Âge de retraite** : toujours entre 33 et 35 ans, car l'autopilote prend sa retraite à 35 ans (ou dès 33 ans sans contrat). Ce chiffre mesure la règle de l'autopilote, pas un choix de joueur.
6. **Taille des sauvegardes** : ~1,6 Mo en fin de carrière (US-046 reporté).
7. **Revue indépendante** : toujours non réalisée sur l'ensemble du code (FOO-43). La recette du 2026-12-12 n'est qu'une exécution des suites existantes.
8. **Buts des défenseurs (nouveau, 2026-12-12)** : avec les QTE contextualisés, un défenseur central marque 0,23 but par match (43 buts en 183 matchs, contre 9 en 184 le 2026-12-04) et un latéral autant, plus qu'un milieu défensif (0,16) ou relayeur (0,18). `balance-report` reste dans les cibles car il ne contrôle pas ce ratio. Ce niveau paraît élevé pour le football réel : à faire examiner par `football-sim-expert` et à traiter dans un ticket d'équilibrage ; non corrigé ici (toute règle de simulation modifiée exige un nouveau `balance-report`).
9. **Non rejoué le 2026-12-12** : `pnpm e2e` et les captures (verrou de ports refusé dans cette session), CI GitHub de `main`, Android (SDK et appareil absents).
10. **Non mesuré** : FPS des QTE, latence IPC Tauri, mémoire de l'application desktop, smoke natif local (fait en CI seulement), Android.

## 6. Reste à rejouer

Les PR #14 à #19 sont sur `main` au 2026-12-12 ; la recette automatisée du §3 les couvre (état `4cd24187`), sauf ce qui suit. #34 (FOO-9, `e165a9c`) a été mergée ensuite et n'est pas couverte.

1. Rejouer `soak` et `balance-report` après #34 (FOO-9), écart 8 compris, et mettre à jour §3 à §5.
2. `pnpm e2e` (en vérifiant que `a11y.spec.ts` est stable : plusieurs relances) et les captures : `tools/recette.sh` sans `SKIP_E2E`, ou `pnpm e2e` sous un verrou quand les ports sont partagés. Versionner les journaux dans `docs/quality/recette/<date>-<sha>/`.
3. Constater la CI `main` entièrement verte sur GitHub : non vérifié ici.
4. Recette humaine H1 à H14 (FOO-44), à étendre avec : 10 QTE par match complet (#14), QTE de frappe, penalty, tête, dribble, passe, contrôle, défense et gardien (#15 à #17), APK/AAB et QTE tactiles sur appareil Android (#18, #19). Ces derniers demandent un SDK Android et un appareil, absents de la machine de recette.
5. Revue indépendante complète du code (FOO-43).
6. Équilibrage des buts des défenseurs (écart 8).

Suivi : FOO-42 (rejeu de la recette intégrée : couvert par le §3 hors E2E, captures et CI), FOO-43 (revue indépendante), FOO-44 (scénarios humains H1 à H14).
