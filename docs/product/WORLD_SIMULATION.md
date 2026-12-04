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

## Niveaux de simulation (lot 11)
| Niveau | Matchs concernés | Moteur |
|---|---|---|
| Détaillé | Le match du personnage | Moteur de match complet, interventions et QTE |
| Standard | Les autres matchs du pays du personnage | Moteur de match complet, sans intervention |
| Statistique | Les championnats étrangers | Score tiré d'une loi de Poisson selon la force des deux compositions (avantage du terrain compris) ; buteurs et passeurs tirés selon le poste et le niveau |

Le pays de référence est celui du club du personnage : s'il signe à l'étranger, son nouveau pays passe au niveau standard et la France au niveau statistique. Toutes les statistiques des joueurs viennent des événements simulés à leur niveau.

## Renouvellement des effectifs (lot 11)
En début de saison : déclin physique dès 31 ans, retraite possible de 33 ans (15 %) à 37 ans (certaine), puis chaque club senior complète son effectif (17 joueurs selon le gabarit) avec des jeunes de 17-18 ans issus de son centre. Les retraités que le personnage n'a pas côtoyés sont retirés de la sauvegarde.

## Données
Toutes les entités sont **fictives**. Les fichiers JSON sont validés au chargement (`football-legacy-sim validate-data`) et embarqués dans le binaire (offline). Le format est prévu pour des packs communautaires : voir [MODDING_GUIDE.md](../user/MODDING_GUIDE.md).
