# ADR-0005 — Données embarquées

**Statut** : Accepté (2026-12)

## Décision
Les JSON de `game-data/` sont inclus à la compilation (`include_str!`) et validés au premier accès. `GameData::from_json_files` permet de charger d'autres données (packs).

## Conséquences
Jeu entièrement hors ligne, données toujours cohérentes avec le binaire. Les packs communautaires demandent une couche de chargement depuis disque (US-030).

## Évolution (FOO-20, 2026-12) : données injectées
- `Engine` porte ses données (`Arc<GameData>`) : `Engine::new()` utilise les données embarquées, `Engine::with_data(data)` et `Engine::from_state_with_data` en injectent d'autres. La création du monde (`worldgen::new_career`), les vues des ligues et le catalogue (`get_catalog`) lisent la donnée injectée.
- `GameData::from_dir` charge un dossier décrit par `manifest.json` ; `game-data/manifest.json` liste les mêmes fichiers que l'embarquement (vérifié par un test) et `validate-data --data-dir` le valide.
- `countries/countries.json` est chargé et validé ; il reste hors de l'empreinte `data_version` (aucun effet sur la simulation, et les sauvegardes existantes gardent leur version).
- Transition : les autres modules de simulation lisent encore `GameData::embedded()`, qui reste le repli. Leur migration (propagation de `&GameData`, garde-fou CI interdisant `embedded()` hors `game-api`, CLI et tests, suppression de `academy_u16` et `HOME_COUNTRY` en dur, identifiant de pack dans la sauvegarde) attend le merge des PR qui modifient ces modules.
- Alternative écartée : un singleton remplaçable (`set_data`), état global risqué pour les tests parallèles et le déterminisme.
