# Simulation des matchs

Moteur **événementiel et probabiliste** (`crates/simulation/src/match_engine.rs`). Un match U14 = 2 × 35 min = 140 possessions (2 par minute).

```mermaid
flowchart TD
    P[Possession] --> S{Équipe en possession\n(milieu^3 + domicile + style)}
    S --> Q{Temps fort planifié\ndu personnage ?}
    Q -- oui --> I
    Q -- non --> X{Intervention défensive\ndu personnage ?}
    X -- oui --> I[Intervention]
    X -- non --> B[Passes 2-7\nréussite selon passe vs pressing]
    B -- perte 55% des échecs --> E[Fin]
    B --> D{Duel (40%)}
    D -- perdu --> F[Tacle / faute / carton] --> E
    D -- gagné --> T{Dernier tiers ?\n0,7 × ratio attaque/défense}
    T -- non --> E
    T -- oui --> K{Personnage impliqué ?}
    K -- oui --> I
    K -- non --> O[Tir 44% · corner 12% · hors-jeu 5%\nfaute 7% · penalty 0,9%]
    O --> R[Résolution du tir : xG, finition vs gardien,\nbut / contré / arrêt / à côté]
```

Le personnage vit environ **10 QTE par 90 minutes jouées** : les interventions naturelles sont plafonnées par un quota cumulé et complétées par des temps forts planifiés (voir [QTE_DESIGN.md](QTE_DESIGN.md#cadence--10-qte-par-match-complet-foo-5)).

## Forces
Pour chaque ligne (attaque, milieu, défense, passe), moyenne pondérée de la capacité au poste des joueurs sur le terrain, modulée par la forme, le moral, la fatigue en match, la qualité du coach et le nombre de joueurs (cartons rouges).

## Tirs
- xG tiré selon le type d'occasion : grosse occasion (13 %, 0,32-0,58), bonne (32 %, 0,11-0,24), faible (0,02-0,08) ; tête 0,05-0,16 ; coup franc 0,04-0,09 ; penalty 0,76.
- P(but) = xG × finition × (1 − gardien). Sinon contré (22 %), arrêt (50 % du reste) ou à côté.
- Passeur décisif crédité dans 72 % des buts en jeu ouvert ; xA = xG du tir.

## Cohérence
Toutes les statistiques (équipe et individuelles) sont **incrémentées par les événements**. Tests : `proptest` (48 matchs aléatoires), invariants de saison, rapport d'équilibrage (0 incohérence buts/événements sur 3 000 matchs).

## Notes
Note 3-10 dérivée des seules actions enregistrées (buts, passes décisives, tirs cadrés, xG/xA, dribbles, passes, tacles, duels, arrêts, cartons, résultat, buts encaissés pour les défenseurs). Les entrées courtes restent proches de 6.

## Remplacements
Deux fenêtres (~60 %, ~78 %). Sortent les joueurs les plus fatigués ou en difficulté ; une équipe menée fait entrer des attaquants ; le personnage sur le banc a plus de chances si le coach fait confiance aux jeunes.

## Niveaux de simulation
V0.1 : tous les matchs de la ligue (4 clubs) sont simulés en détail, ce qui reste rapide (~0,6 ms par semaine). Les niveaux intermédiaire et agrégé arrivent avec le monde multi-pays (V0.4).
