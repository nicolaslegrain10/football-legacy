# ADR-0002 — Découpage en crates

**Statut** : Accepté (2026-12)

## Décision
Cinq crates (domain, simulation, persistence, game-api, simulation-cli) + le shell Tauri. Les « engines » (Player, Match, Narrative…) sont des modules de `fl-simulation`. Le crate `game-api` a été ajouté pour partager la couche applicative entre Tauri et le pont HTTP.

## Conséquences
Évite la multiplication prématurée de crates. Un module pourra devenir un crate si sa taille ou son temps de compilation le justifie.
