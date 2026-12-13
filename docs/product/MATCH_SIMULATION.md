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

## État tactique commun (FOO-9)

Chaque intervention du personnage part d'un seul `TacticalState` (`crates/simulation/src/tactical_state.rs`) : camp en possession, zone du ballon (4 zones), pression et côté du presseur, appels des coéquipiers, hauteur de la ligne adverse, couverture, occupation de la surface, espace, angle de tir, vitesse du vis-à-vis, gardien avancé. Pas de moteur physique : des zones et des niveaux entre 0 et 1.

- Il est tiré dans son propre flux `Rng::stream(cadence_seed, "tactical", [match, phase, intervention])` : le flux du match n'est pas consommé et le rejeu reste identique.
- Un tag s'affiche quand son niveau dépasse 0,5. Chaque fait est tiré avec la fréquence du tag avant l'état commun (par exemple `OpenSpace` 70 % en contre-attaque, `DefenderClosing` 55 % dans la surface) ; le gardien avancé n'existe que dans les trois situations où il s'affichait. Les faits ne dépendent ni de la force des unités ni les uns des autres (limite assumée : un état lié à la force des unités ou à une pression corrélée à l'espace a été essayé, ses effets sur les métriques de carrière n'ont pas pu être distingués du bruit, voir la PR). Test : `tag_frequencies_stay_those_of_the_independent_draws` (±5 points).
- `build` en tire les `ContextTag` spatiaux. La mise en scène des QTE (`gesture_cue`, `defensive_qte::stage`) lit **ces mêmes tags** (ceux de `view.tags`, après les filtres de `build` : pied faible, situation) et le côté du presseur de l'état pour le défenseur du dribble, la pression du contrôle et l'attaquant du tacle. `resolve` lit `xg_multiplier` : gardien avancé x1,5, plus l'angle et la pression de quelques points autour de 1, mesurés par rapport à leur moyenne tirée pour la situation (`angle_typical`, `pressure_typical`) : la moyenne du multiplicateur est celle de l'ancien facteur fixe, à 1 point près (test sur 20 000 états).
- Les tags de contexte de match (fatigue, fin de match, score, pied faible, enjeu) restent calculés par `build` à partir du match.
- Compatibilité : l'état est sauvegardé avec l'intervention en attente. Une sauvegarde antérieure, sans état, le reconstruit depuis les tags que le joueur a vus (`PendingIntervention::state`).
- Limites : l'état est dérivé à l'ouverture de l'intervention, pas encore du déroulé des passes de `simulate_possession` ; les statistiques d'équipe et les tirs naturels des PNJ ne le lisent pas.

## Notes
Note 3-10 dérivée des seules actions enregistrées (buts, passes décisives, tirs cadrés, xG/xA, dribbles, passes, tacles, duels, arrêts, cartons, résultat, buts encaissés pour les défenseurs). Les entrées courtes restent proches de 6.

## Remplacements
Deux fenêtres (~60 %, ~78 %). Sortent les joueurs les plus fatigués ou en difficulté ; une équipe menée fait entrer des attaquants ; le personnage sur le banc a plus de chances si le coach fait confiance aux jeunes.

## Déroulé à l'écran (FOO-49)
Le moteur simule toujours jusqu'à la prochaine intervention en une commande. L'UI ne fait que rejouer les événements ajoutés à `feed` depuis la vue précédente (dans l'ordre), avec une horloge minute par minute et un score qui suit les buts rejoués : aucune règle métier côté TypeScript, aucun effet sur l'équilibrage ni sur le déterminisme. Durée maximale pour 20 minutes de jeu : lente 8 s, normale 4 s, rapide 1,5 s (proportionnelle aux minutes écoulées, pauses de but de 600 ms comprises, sans pause en rapide). Le réglage est `Settings.replay_speed` (`serde(default)` : normale), « Réduire les animations » supprime le déroulé, « Passer » / Échap l'interrompt. Les statistiques en direct lisent `home_stats` / `away_stats` telles que fournies ; seule la possession est présentée en pourcentage des possessions des deux équipes.

## Niveaux de simulation
V0.1 : tous les matchs de la ligue (4 clubs) sont simulés en détail, ce qui reste rapide (~0,6 ms par semaine). Les niveaux intermédiaire et agrégé arrivent avec le monde multi-pays (V0.4).
