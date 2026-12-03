# ADR-0006 — Contrats typés générés

**Statut** : Accepté (2026-12)

## Décision
Les types Rust des contrats dérivent `ts_rs::TS` ; `cargo test -p fl-domain` génère les `.ts`. Pas de `u64` dans les contrats (sinon bigint en TS).

## Conséquences
Une seule définition, pas de duplication. Contrôle CI : les fichiers générés doivent être à jour.
