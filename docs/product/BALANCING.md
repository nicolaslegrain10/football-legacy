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
