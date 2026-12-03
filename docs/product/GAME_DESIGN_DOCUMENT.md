# Game Design Document (V0.1)

Ce document décrit ce qui est **implémenté**. Les hypothèses chiffrées sont dans `game-data/balancing/default.json` et [BALANCING.md](BALANCING.md).

## Boucle de carrière
Voir [GAMEPLAY_LOOPS.md](GAMEPLAY_LOOPS.md).

## Création du personnage
Prénom, nom, nationalité (10 pays fictivement neutres), ville, poste et poste secondaire, pied, numéro, archétype (13), contexte familial (4), club de cœur, ambition (4), difficulté, seed.
- L'archétype applique des bonus initiaux et des affinités de progression : ce n'est **pas** une classe.
- Le contexte familial fixe la scolarité et la relation familiale initiales (et quelques traits).
- Le joueur rejoint **US Bellerive**, le club le plus modeste : l'ascension commence en bas.

## Systèmes
| Système | Implémentation | Fichiers |
|---|---|---|
| Attributs | 41 attributs (technique, physique, mental, gardien), échelle continue 1–99 | `crates/domain/src/attributes.rs` |
| États | fatigue, forme, moral, motivation, confiance, confiance du coach, cohésion, réputation, blessure | `player.rs` |
| Progression | [PLAYER_PROGRESSION.md](PLAYER_PROGRESSION.md) | `training.rs` |
| Match | [MATCH_SIMULATION.md](MATCH_SIMULATION.md) | `match_engine.rs` |
| QTE | [QTE_DESIGN.md](QTE_DESIGN.md) | `intervention.rs`, `packages/qte` |
| Narration | [NARRATIVE_DESIGN.md](NARRATIVE_DESIGN.md) | `narrative.rs`, `game-data/events` |
| Monde | [WORLD_SIMULATION.md](WORLD_SIMULATION.md) | `worldgen.rs`, `calendar.rs` |
| Sauvegardes | [SAVEGAME_FORMAT.md](../architecture/SAVEGAME_FORMAT.md) | `crates/persistence` |

## Sélection par le coach
L'entraîneur choisit son XI poste par poste selon : capacité au poste (avec pénalité hors poste), forme, confiance du coach (pondérée par sa confiance envers les jeunes), fatigue, professionnalisme et un peu de bruit de rotation. La note générale ne suffit pas. Les remplaçants entrent à ~60 % et ~78 % du match ; une équipe menée privilégie les attaquants.

## Objectifs du coach
Matchs joués (2/3 des rencontres), buts (attaquants/ailiers), note moyenne ≥ 6,6, moyenne scolaire ≥ 50. Ils guident sans bloquer.

## Fin de saison
Classement, champion, meilleur buteur, meilleur joueur, bilan du coach (5 niveaux), intérêt des recruteurs (seuil d'intérêt cumulé). L'intérêt déclenche l'événement « essai en centre de formation » la saison suivante (accroche de V0.2).

## Difficulté
Narratif → Expert : agit sur les fenêtres QTE (×2 à ×0,7), l'affichage des pertinences estimées (Narratif, Accessible). **Les règles du football ne changent pas.**
