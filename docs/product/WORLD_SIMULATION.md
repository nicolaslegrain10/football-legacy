# Monde footballistique

## V0.1
- **Ligue régionale U14** fictive, 4 clubs (`game-data/clubs/regional_u14.json`), aller-retour, 2 semaines de repos entre les phases.
- Effectifs générés de façon déterministe : 16 joueurs par club (2 G, 3 DC, 3 DL, 1 MDC, 3 MC, 1 MOC, 2 AIL, 2 BU), niveau selon le club, potentiel caché, personnalité.
- Chaque entraîneur a une philosophie, une formation (4-4-2, 4-3-3, 4-2-3-1), une qualité et une confiance envers les jeunes.
- Tous les joueurs progressent chaque semaine (simulation agrégée), récupèrent, changent de forme ; tous vieillissent d'un an par saison.

## Évolutions prévues
| Version | Ajout |
|---|---|
| V0.2 | catégories d'âge, centres de formation, détection, sélections jeunes |
| V0.3 | championnats pros, divisions, promotions/relégations, contrats, transferts |
| V0.4 | plusieurs pays, 3 niveaux de simulation (détaillé / intermédiaire / agrégé), génération et retraite des joueurs, historique |

## Données
Toutes les entités sont **fictives**. Les fichiers JSON sont validés au chargement (`football-legacy-sim validate-data`) et embarqués dans le binaire (offline). Le format est prévu pour des packs communautaires : voir [MODDING_GUIDE.md](../user/MODDING_GUIDE.md).
