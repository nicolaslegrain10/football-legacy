# ADR-0005 — Données embarquées

**Statut** : Accepté (2026-12)

## Décision
Les JSON de `game-data/` sont inclus à la compilation (`include_str!`) et validés au premier accès. `GameData::from_json_files` permet de charger d'autres données (packs).

## Conséquences
Jeu entièrement hors ligne, données toujours cohérentes avec le binaire. Les packs communautaires demandent une couche de chargement depuis disque (US-030).
