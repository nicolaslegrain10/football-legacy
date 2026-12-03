# ADR-0003 — Déterminisme

**Statut** : Accepté (2026-12)

## Décision
PRNG xoshiro256** maison (pas de dépendance `rand` dont la sortie peut changer). Les sous-flux sont dérivés de (seed, usage, contexte), par exemple (seed, "match", id du match), ce qui rend chaque sous-système indépendant. Aucune horloge système dans la logique. Les mesures QTE sont des entrées explicites. Chaque `GameState` contient `origin` et `command_log`, ce qui permet de rejouer une partie.

## Conséquences
Tests : même seed et mêmes commandes donnent un état identique ; rejouer le journal de commandes redonne l'état exact (`replay-check`). Le déterminisme est garanti pour une version donnée du moteur et des données.
