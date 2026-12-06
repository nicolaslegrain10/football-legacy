# Équilibrage

Toutes les valeurs sont des **hypothèses de game design**, pas des statistiques réelles vérifiées. Elles vivent dans `game-data/balancing/default.json` ; les seuils de contrôle sont dans `crates/simulation-cli/src/main.rs` (`balance-report`).

| Indicateur | Cible (U14, 2×35 min) | Justification |
|---|---|---|
| Buts par match | 2,3 – 3,6 | Le football des jeunes est plus prolifique que le football pro |
| Tirs par équipe | 8 – 15 | |
| xG par équipe | 1,0 – 1,8 | |
| Buts / xG | 0,8 – 1,2 | Cohérence du modèle de tir |
| Précision des passes | 70 – 86 % | |
| Part de possession à domicile | 47 – 56 % | Petit avantage du terrain |
| Taux de nuls | 15 – 32 % | |
| Note moyenne des joueurs | 6,2 – 6,8 | |
| Gain de niveau par saison (personnage) | 1,5 – 6 | Âge 13-15 |
| Événements narratifs par saison | 3 – 9 | |

Commande : `cargo run --release -p fl-simulation-cli -- balance-report --matches 3000 --careers 200`. Code de sortie ≠ 0 si un indicateur sort des cibles (utilisé en CI).

Toute modification d'une règle de simulation doit s'accompagner d'un nouveau rapport et d'une analyse d'impact dans la PR.

## Premier contrat (lot 9)
Mesuré par `balance-report` (attaquant, 6 saisons, pilote automatique qui signe la première offre) :

| Indicateur | Cible | Mesure (2026-12-04) |
|---|---|---|
| Carrières avec un agent à 18 ans | 40 à 100 % | 83 % |
| Carrières avec une offre pro avant 18 ans | 20 à 80 % | 65 % (48 % dès 17 ans) |
| Carrières libérées par un centre | 0 à 25 % | 5 % |
| Premier salaire brut mensuel moyen | 1 200 à 6 000 € | 1 832 € |

Seuil d'un club : niveau de son effectif + 5. Rôle : espoir à partir du seuil, rotation à +4, titulaire à +8.

## Football senior (lot 10)
Mesuré par `balance-report` (attaquant, 8 saisons, pilote automatique qui accepte la première offre) :

| Indicateur | Cible | Mesure (2026-12-04) |
|---|---|---|
| Carrières en seniors à 19 ans | 95 à 100 % | 100 % |
| Carrières dans un club pro (Ligue Pro 1 ou 2) à 20 ans | 15 à 75 % | 70 % |
| Matchs joués par saison senior (sur 10) | 4 à 10 | 4,6 |
| Note moyenne en seniors | 6,0 à 7,4 | 6,76 |
| Buts par match en Ligue Pro 1 | 2,0 à 3,6 | 3,50 |

Indicatifs (le pilote accepte toute offre) : 34 % des carrières connaissent un prêt, 34 % un transfert, 18 % une montée ou une descente du club.

## Renouvellement du monde (lot 11)
Mesuré par `balance-report` (6 carrières de 12 saisons) :

| Indicateur | Cible | Mesure (2026-12-04) |
|---|---|---|
| Joueurs par club senior après 12 saisons | 16,5 à 18,5 | 17,0 |
| Âge moyen des effectifs seniors après 12 saisons | 22 à 28 ans | 25,9 |
| Buts par match à l'étranger (niveau statistique) | 2,2 à 3,4 | 2,83 |

Le renouvellement fait aussi baisser la Ligue Pro 1 de 3,50 à 3,02 buts par match. Une sauvegarde compte environ 650 joueurs après 12 saisons.

## Sélections nationales (lot 12)
Mesuré par `balance-report` (attaquant, 8 saisons) :

| Indicateur | Cible | Mesure (2026-12-04) |
|---|---|---|
| Carrières avec au moins une sélection jeune | 10 à 70 % | 34 % |
| Carrières avec une sélection A avant 20 ans | 0 à 25 % | 0 % |
| Note moyenne en sélection jeune | 5,8 à 7,6 | 7,43 |

Un joueur est convoqué s'il atteint le niveau de la sélection moins 3,5 points. Les sections Matchs et Filière jeunes sont identiques au lot 11 ; un club pro à 20 ans passe de 62 à 72 % (les sélections augmentent l'intérêt des recruteurs), dans la cible mais près de sa borne haute.

## Rival, médias et argent (lot 13)
Mesuré par `balance-report` (attaquant, 8 saisons, pilote automatique qui accepte la première offre) :

| Indicateur | Cible | Mesure (2026-12-04) |
|---|---|---|
| Carrières avec 3 duels ou plus contre le rival | 50 à 100 % | 100 % |
| Saisons où le rival joue dans la même compétition | 80 à 100 % | 100 % |
| Carrières avec un sponsor avant 20 ans | 10 à 80 % | 76 % |
| Gros titres par saison | 0,5 à 5 | 2,3 |
| Économies moyennes à 20 ans | 0 à 400 000 € | environ 18 000 € |

Les centres de formation ne recrutent plus d'adultes : offre pro avant 18 ans 57 % (contre 73 %), club pro à 20 ans 46 % (contre 72 %). Les transferts mesurés au lot 10 étaient surtout des passages par un centre ; un vrai transfert vers un club plus réputé n'arrive pas avant 20 ans avec le pilote automatique.

## Carrières complètes (lot 14)
Mesuré par `balance-report` (20 attaquants jusqu'à la retraite ; le pilote automatique prend sa retraite à 35 ans, ou dès 33 ans sans contrat) :

| Indicateur | Cible | Mesure (2026-12-04) |
|---|---|---|
| Âge de la retraite | 33 à 40 ans | 34,9 |
| Âge d'arrivée au plateau (à 1 point du meilleur niveau) | 23 à 30 ans | 26,2 |
| Évolution du niveau entre 28 et 33 ans | -12 à -1 | -1,7 |
| Buts par match en carrière (attaquant) | 0,2 à 0,9 | 0,50 |

Le déclin reste modeste pour un attaquant, dont le niveau dépend surtout de qualités techniques et mentales ; à reprendre au lot 15 si les retours de jeu le demandent.

## Équilibrage global (lot 15)
- Rapport complet vérifié sur trois graines (42, 7, 99) : tous les indicateurs dans les cibles.
- Seuil d'admission en centre de formation 53 → 54 : taux d'admission après essai 0,67 à 0,70 selon la graine (il atteignait 0,81 avec la graine 7).
- L'arrivée en centre est mesurée au début de la 5ᵉ saison (les invitations s'arrêtent à 16 ans) : 8 à 10 % des carrières.
- Héritage par poste (carrières complètes) : milieu 0,98, défenseur central 0,96, gardien 0,83 fois celui d'un attaquant (cible 0,6 à 1,5), après rééquilibrage des arrêts et des clean sheets.

## Cadence des QTE (FOO-5)
Le personnage vit environ 10 QTE par 90 minutes jouées (voir [QTE_DESIGN.md](QTE_DESIGN.md)). Nouvel indicateur `QTE per 90 min (last match, >=30 min)`, cible 9 à 11 ; « interventions in last match » passe d'une cible 1–6 à 1–14 (les choix sans QTE s'ajoutent aux QTE). Mesures de la PR #14 avant l’essai suivant, graine 42, avant → après (voir les [résultats séparés de l’essai](../quality/CADENCE_EXPERIMENT_2026-12-06.md)) :

| Indicateur | Cible | Avant (`main` 249e89b) | Après (tête) |
|---|---|---|---|
| QTE par 90 min, attaquant | 9 à 11 | 6,5 | 10,7 |
| QTE par 90 min, ailier / milieu / défenseur central / gardien | 9 à 11 | 4,6 / 4,4 / 7,1 / 7,8 | 10,7 / 10,4 / 10,4 / 10,3 |
| Interventions dans le dernier match (attaquant) | 1 à 14 (1 à 6 avant) | 3,26 | 4,54 |
| Buts du personnage par saison (attaquant) | 1 à 6 | 1,220 | 1,250 |
| Note moyenne du personnage (attaquant) | 6,1 à 7,2 | 6,384 | 6,465 |
| Note moyenne ailier / milieu / défenseur central / gardien | 6 à 7,2 | 6,539 / 6,351 / 6,198 / 6,349 | 6,730 / 6,808 / 6,469 / 6,455 |
| Note moyenne en seniors | 6 à 7,4 | 6,939 | 7,066 |
| Taux d'admission en centre après essai | 0,3 à 0,8 | 0,543 | 0,646 |
| Carrières avec un sponsor avant 20 ans | 0,1 à 0,8 | 0,540 | 0,720 |
| Héritage milieu / attaquant | 0,6 à 1,5 | 0,859 | 1,122 |
| Héritage défenseur central / attaquant | 0,6 à 1,5 | 1,060 | 1,092 |
| Héritage gardien / attaquant | 0,6 à 1,5 | 0,717 | 0,687 |

Les lignes « QTE par 90 min » n'existent pas dans le rapport de `main` : leurs valeurs « avant » viennent d'une mesure faite avant la PR avec le même rapport (graine 42), sur l'ancien déclenchement aléatoire. Toutes les autres lignes sont lues dans `BALANCE_REPORT.md` de `main` (249e89b) et de la tête (graine 42, 2000 matchs, 200 carrières).

Analyse d'impact :
- Les matchs sans personnage ne changent pas (flux RNG dédié, empreinte figée par un test) : section Matchs identique.
- Un personnage plus présent (10 QTE au lieu de 4 à 8) gagne en note (+0,08 pour l'attaquant, +0,1 à +0,46 pour les autres postes) et marque un peu plus (1,220 → 1,250 buts par saison). Les temps forts planifiés offensifs partent plus loin du but que les déclencheurs naturels, pour ne pas transformer 10 QTE en 10 tirs.
- Effet principal : l'héritage des milieux et des défenseurs centraux monte par rapport à celui de l'attaquant (Cm/St 0,859 → 1,122 ; Cb/St 1,060 → 1,092), car ces postes gagnaient le plus en présence ; Cm/St reste sous la borne de 1,5 mais est à surveiller. Le gardien baisse légèrement (0,717 → 0,687), proche de la borne basse de 0,6.
- Le taux d'admission en centre monte (0,543 → 0,646) et les sponsors avant 20 ans aussi (0,540 → 0,720, borne haute 0,8) : réglage seuil d'admission en centre 54 → 55 ; l'attention médiatique minimale du premier sponsor reste celle de `main` (35, lot 16), le réglage 33 prévu avant la fusion est abandonné. Graines 42 / 7 / 99 : ALL WITHIN TARGETS (sponsor 0,72 / 0,72 / 0,66).
- Correction de revue : le personnage ne tire plus de penalty sans QTE (un coéquipier le tire quand il n'a plus de crédit) et les choix sans QTE n'usent plus le garde-fou `max_per_match` ; le rapport a été régénéré après ces deux corrections.

## Narration senior et sauvegarde (lot 16)
| Indicateur | Cible | Mesure (graine 42) |
|---|---|---|
| Événements par saison senior | 2 à 8 | 4,6 |
| Part de l'événement le plus fréquent en seniors | 0 à 25 % | 17 % (32 % avant) |
| Taille de sauvegarde à 26 ans | ≤ 2 500 ko | 1 560 ko |
| Carrières avec un sponsor avant 20 ans | 10 à 80 % | 54 % (68 % graine 7, 56 % graine 99) |

## Âge des événements (FOO-33)
Tout événement déclare `age_between` ou `any_age` (vérifié par `validate-data`). Mesure graine 42, carrières complètes :

| Tranche d'âge | Événements par saison |
|---|---|
| 13-15 | 5,7 |
| 16-18 | 5,2 |
| 19-24 | 4,7 |
| 25-29 | 3,8 |
| 30+ | 3,3 |

La cible indicative de 6 à 7 événements par saison chez les adultes n'est pas atteinte : écart documenté, à combler par le ticket « Écrire la narration de la carrière senior ». Contrôle bloquant : 0 événement de jeunesse sur 200 saisons jouées à partir de 30 ans.
