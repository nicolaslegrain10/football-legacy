# Modèle de données

## Données de jeu (`game-data/`, JSON, versionnées)
| Dossier | Contenu |
|---|---|
| `countries/` | codes pays + clés de traduction |
| `clubs/` | clubs fictifs : couleurs, réputation, installations, niveau d'effectif, entraîneur |
| `competitions/` | format : tours, semaines, durée des mi-temps, points |
| `names/` | réservoirs de prénoms/noms par nationalité |
| `events/` | événements narratifs |
| `balancing/` | paramètres de simulation |
| `localization/` | textes fr/en (UI + narration) |

L'empreinte FNV-1a de l'ensemble constitue la `data_version` stockée dans chaque sauvegarde.

## État de partie
`GameState` (Rust, `serde`) sérialisé en JSON dans SQLite. Voir [SAVEGAME_FORMAT.md](SAVEGAME_FORMAT.md).

## Échelles
Attributs 1-99 (continus) ; états 0-100 ; relations : affinité −100…100, confiance 0-100 ; notes 3-10.
