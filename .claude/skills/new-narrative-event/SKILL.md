---
name: new-narrative-event
description: Add or modify a Football Legacy narrative event (JSON definition + fr/en texts) and validate it.
---

1. Lire docs/product/NARRATIVE_DESIGN.md (schéma, conditions, effets, rôles de personnages).
2. Ajouter l'événement dans le bon fichier de `game-data/events/` (identifiant unique, `version`, catégorie existante, cooldown et `max_occurrences` adaptés).
3. Ajouter **toutes** les clés `events.<id>.title|text|choices.<c>|outcomes.<c>` dans `fr.json` ET `en.json`, avec les mêmes placeholders.
4. `cargo run -p fl-simulation-cli -- validate-data` puis `cargo test` (le test i18n vérifie la parité des clés).
5. `balance-report` : vérifier la fréquence de l'événement dans `event frequency` (pas plus d'une fois sur deux saisons pour un événement ordinaire).
