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
| Gros titres par saison | 0,5 à 8 (5 avant FOO-10) | 2,3 |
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
Le personnage vit environ 10 QTE par 90 minutes jouées (voir [QTE_DESIGN.md](QTE_DESIGN.md)). Nouvel indicateur `QTE per 90 min (last match, >=30 min)`, cible 9 à 11 ; « interventions in last match » passe d'une cible 1–6 à 1–14 (les choix sans QTE s'ajoutent aux QTE). Trace des variantes essayées : [CADENCE_EXPERIMENT_2026-12-06.md](../quality/CADENCE_EXPERIMENT_2026-12-06.md).

Mesures de la tête (`balance-report --seed 42 --matches 2000 --careers 200`, rapport complet dans [BALANCE_REPORT.md](../quality/BALANCE_REPORT.md)), avant (`main` a79b2d3) → après (tête fusionnée avec `main` a79b2d3) :

| Indicateur | Cible | Avant (`main`) | Après (tête) |
|---|---|---|---|
| QTE par 90 min, attaquant | 9 à 11 | 6,5 | 10,6 |
| QTE par 90 min, ailier / milieu / défenseur central / gardien | 9 à 11 | 4,6 / 4,4 / 7,1 / 7,8 | 10,6 / 10,3 / 10,4 / 10,3 |
| Interventions dans le dernier match (attaquant) | 1 à 14 (1 à 6 avant) | 3,255 | 4,385 |
| Buts du personnage par saison (attaquant) | 1 à 6 | 1,220 | 1,125 |
| Note moyenne du personnage (attaquant) | 6,1 à 7,2 | 6,384 | 6,434 |
| Note moyenne ailier / milieu / défenseur central / gardien | 6 à 7,2 | 6,539 / 6,351 / 6,198 / 6,349 | 6,701 / 6,712 / 6,412 / 6,372 |
| Note moyenne en seniors | 6 à 7,4 | 6,939 | 6,819 |
| Taux d'admission en centre après essai | 0,3 à 0,8 | 0,543 | 0,460 |
| Carrières avec un sponsor avant 20 ans | 0,1 à 0,8 | 0,540 | 0,540 |
| Héritage milieu / attaquant | 0,6 à 1,5 | 0,859 | 1,281 |
| Héritage défenseur central / attaquant | 0,6 à 1,5 | 1,060 | 1,279 |
| Héritage gardien / attaquant | 0,6 à 1,5 | 0,717 | 0,780 |

Autres graines (tête, mêmes paramètres) : buts du personnage 1,140 (graine 7) et 1,215 (graine 99) ; admission en centre 0,519 et 0,583 ; sponsor avant 20 ans 0,600 et 0,500 ; héritage Cm / Cb / Gk sur attaquant 1,090 / 1,200 / 0,707 (graine 7) et 1,230 / 1,298 / 0,858 (graine 99). ALL WITHIN TARGETS sur les trois graines.

Les lignes « QTE par 90 min » n'existent pas dans le rapport de `main` : leurs valeurs « avant » viennent d'une mesure faite avant la PR avec le même rapport (graine 42), sur l'ancien déclenchement aléatoire. Toutes les autres lignes « avant » ont été remesurées sur `main` a79b2d3 (même commande, graine 42) ; elles sont identiques à celles de `main` 249e89b.

Analyse d'impact :
- Les matchs sans personnage ne changent pas (flux RNG dédié, empreinte figée par un test) : section Matchs identique (2,967 buts par match).
- Un personnage plus présent (10 QTE au lieu de 4 à 8) gagne en note (+0,05 pour l'attaquant, +0,17 à +0,36 pour les autres postes). Sa production de buts **baisse** : 1,220 → 1,125 (graines 7 et 99 : 1,140 et 1,215). Les temps forts planifiés partent plus loin du but que les déclencheurs naturels, un tir naturel n'est joué par le personnage que s'il a du crédit de QTE (sinon un coéquipier tire), et le résultat dépend de son geste. **Marge faible** : 1,125 pour une borne basse de 1,0 sur la graine 42 ; à surveiller si les réglages de tir ou de cadence bougent.
- L'héritage des milieux et des défenseurs centraux monte par rapport à celui de l'attaquant (Cm/St 0,859 → 1,281 ; Cb/St 1,060 → 1,279), car ces postes gagnent le plus en présence ; les deux restent sous la borne de 1,5 (graine 99 : 1,230 et 1,298), avec une marge d'environ 0,2. Le gardien monte légèrement (0,717 → 0,780) et s'éloigne de la borne basse de 0,6.
- Le taux d'admission en centre baisse (0,543 → 0,460, graines 7 et 99 : 0,519 et 0,583) et reste dans la cible 0,3 à 0,8 ; la cause n'a pas été isolée. Les sponsors avant 20 ans restent à 0,540 ; l'attention médiatique minimale du premier sponsor est celle de `main` (35, lot 16).
- Corrections de revue : le personnage ne tire plus de penalty ni de tir de jeu sans QTE (un coéquipier tire quand il n'a plus de crédit), les choix sans QTE n'usent plus le garde-fou `max_per_match`, et les échéances planifiées sont déplacées à 50-75 % de la fenêtre pour laisser la priorité aux occasions naturelles.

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

## Saisons de 34 journées (FOO-10)
Les divisions seniors comptent 18 clubs (34 journées, 37 semaines) au lieu de 6 (10 journées, 13 semaines). Pour que ce qu'une saison rapporte ne dépende pas de sa longueur, les taux sont multipliés par :

- `calendar::season_pace` (13 / semaines de la saison) pour ce qui est hebdomadaire : gain d'entraînement, croissance des PNJ, blessures d'entraînement, probabilité d'événement narratif, mode de vie ; les délais en semaines des événements (cooldowns, suites) sont allongés d'autant ;
- `calendar::match_pace` (10 / journées de la saison) pour ce qui est par match : expérience de match, confiance de l'entraîneur, intérêt des recruteurs, comptes du score d'héritage ;
- `calendar::reputation_pace` : `match_pace` réduit de 25 % pour la réputation locale (calibré : sans cela, la réputation et les sponsors arrivaient trop tôt, 86 % de carrières sponsorisées avant 20 ans contre 56 % avant).

Cibles modifiées dans `balance-report` : nouvelle section « Senior international window » (au moins 50 % de sélectionnés parmi des carrières d'étoile) ; héritage par poste sur 8 carrières par poste (`careers/25`, 200 carrières par défaut ; 4 auparavant, soit `careers/50`) et 4 en CI ; apparitions par saison senior 4-10 → 14-34 ; taille de sauvegarde à 26 ans 2 500 → 5 000 ko (90 clubs seniors au lieu de 30, 3 620 ko ; limite d'import 16 Mo).

Mesure (graine par défaut, avant → après) : sponsors avant 20 ans 56 % → 68 % ; événements par saison senior 4,5 → 5,4 ; héritage attaquant 345 → 367 ; note moyenne senior 6,94 → 7,16 ; buts par match en première division 3,02 → 3,19 ; effectifs par club 17,0 → 17,0.

### Analyse d'impact des dérives par rapport à `main` (FOO-10, revue 2)
Mesure : `balance-report` graine par défaut, `main` (eb83729) et tête, avec les mêmes lignes de mesure ajoutées aux deux (par tranche d'âge : buts, xG, minutes, titularisations, note, niveau du personnage). ALL WITHIN TARGETS sur la tête. Deux corrections de la revue changent ces chiffres : la fenêtre internationale réservée dans les calendriers seniors, et le rythme d'expérience pris sur la compétition du match.

| Indicateur | `main` | Tête | Lecture |
|---|---|---|---|
| Gros titres par saison | 2,13 | 4,61 | voir 1 |
| Buts par apparition, carrière complète d'attaquant | 0,414 | 0,526 | voir 2 |
| dont saisons jeunes / seniors | 0,325 / 0,436 | 0,325 / 0,539 | voir 2 |
| Héritage Gk / attaquant | 0,877 | 0,635 | voir 3 |
| Héritage Cm / attaquant | 1,250 | 1,057 | voir 3 |
| Héritage Cb / attaquant | 1,436 | 1,411 | voir 3 |
| Sélections seniors, carrière d'étoile (3 saisons seniors) | 1,00 (7,70 par carrière) | 1,00 (7,70 par carrière) | voir 4 |

1. **Titres de presse.** Les titres naissent de performances par match (doublé, triplé, note ≥ 8, mauvais match, banc). La règle par match n'a pas changé ; une saison compte 3,4 fois plus de matchs, donc plus de titres : 2,1 → 4,6 (× 2,2 seulement, car la plupart des titres de saison, de transfert ou de rival ne dépendent pas du nombre de matchs). L'ancienne mesure (taille du fil ÷ 8) était plafonnée par `HEADLINE_LIMIT` (40), donc par construction ≤ 5 : elle ne pouvait jamais échouer. Elle compte maintenant les titres de la saison jouée, avec une borne haute de 8 (un titre pour 7 matchs environ). Choix assumé : ne pas atténuer les titres par match.
2. **Buts par apparition en seniors (0,436 → 0,539).** Le nombre d'apparitions ne l'explique pas (c'est un ratio) ; la mesure par tranche d'âge de la saison senior, personnage de même niveau (`overall` identique : 55,3 / 59,6 / 60,3 sur `main` comme sur la tête), l'isole :

   | Tranche | Buts / apparition | Buts / 90 min | Minutes / apparition | Titularisations / apparition | Note |
   |---|---|---|---|---|---|
   | ≤ 21 ans | 0,486 → 0,542 | 0,683 → 0,664 | 64,1 → 73,5 | 0,70 → 0,77 | 7,16 → 7,37 |
   | 22-26 ans | 0,456 → 0,567 | 0,649 → 0,686 | 63,3 → 74,4 | 0,68 → 0,77 | 7,27 → 7,51 |
   | ≥ 27 ans | 0,408 → 0,522 | 0,670 → 0,673 | 54,9 → 69,8 | 0,50 → 0,71 | 7,09 → 7,37 |

   Les buts par 90 minutes sont stables (± 0,04) : la finition n'a pas changé. La hausse vient du temps de jeu par apparition (+ 9 à + 15 minutes) : en 10 matchs, un attaquant de 27 ans et plus entrait à moitié sur le banc (0,50 titularisation par apparition) ; en 34 matchs il est titulaire dans 71 % des cas. Une première cause était réelle et est corrigée : la confiance de l'entraîneur bougeait d'un pas complet après chacun des 34 matchs (au lieu de 10), donc saturait ; elle est désormais multipliée par `match_pace`, ce qui ramène les titularisations de 0,80 / 0,84 / 0,79 à 0,77 / 0,77 / 0,71 et les buts par apparition seniors de 0,558 à 0,539 (test `what_a_match_tells_the_coach_follows_the_pace_of_the_season`). Le reste (+ 0,07 à + 0,21 titularisation par apparition) n'a pas de règle par match identifiée : la titularisation se décide chaque semaine, et une saison de 34 semaines laisse au personnage le temps de s'imposer là où 10 semaines le laissaient sur le banc. C'est un effet de la durée de saison, assumé ; la valeur (0,526) reste dans la cible 0,2 à 0,9.
3. **Héritage par poste.** Mesuré sur 8 carrières par poste (`careers/25` avec les 200 carrières par défaut ; 4 auparavant ; 4 en CI). Attaquant 304 → 354, gardien 267 → 225, Cb 437 → 499, Cm 380 → 374. Le gardien perd 16 % (0,877 → 0,635, plancher 0,6, marge 0,035) : ses arrêts par carrière passent de 425 à 954, soit × 2,2, quand les buts de l'attaquant passent de 86 à 299 (× 3,5). **À surveiller**, accepté par la revue ; le gardien cumule environ 2 clean sheets par carrière (54 à 61 pour l'attaquant), sur `main` comme sur la tête : une correction relèverait son héritage, c'est une règle distincte à ouvrir en ticket.
4. **Sélections seniors.** La mesure « carrière normale, sélection avant 20 ans » donne 0,00 sur `main` comme sur la tête : un joueur de 20 ans n'est pas assez fort pour la sélection, la cible (0 à 0,25) ne peut donc pas détecter une fenêtre qui ne s'ouvre jamais (c'est ce qui a masqué la régression : tous les clubs seniors jouaient la semaine 7). Une section dédiée force un personnage de niveau 88 pendant 3 saisons seniors : 100 % de sélectionnés, 7,70 sélections par carrière, **identique à `main`** ; la cible exige au moins 50 %. Le calendrier senior saute désormais la semaine de la fenêtre (`calendar::reserved_weeks`), qui tombe après la 5e journée de l'aller (et non entre l'aller et le retour) : 37 semaines.

Corrections de revue : l'héritage pondère chaque saison par son propre rythme enregistré (`SeasonRecord.match_pace`, 1 par défaut pour une ancienne sauvegarde) au lieu d'une moyenne recalculée avec les données actuelles. Le match international annuel n'est plus divisé par `match_pace`. L'expérience de match de chaque joueur utilise le rythme de la compétition du match, plus celui de la compétition du personnage : un match senior rapportait 3,39 fois plus aux PNJ quand le personnage était encore en jeunes. La croissance hebdomadaire des PNJ (`training::npc_week`) n'a pas ce biais : elle tourne une fois par semaine de saison du personnage, soit un total annuel identique (13 semaines équivalentes) quelle que soit sa compétition.

### Correction de revue 3 (FOO-10)

- **Sélections seniors, détection.** La part de sélectionnés ne voit pas une fenêtre qui ne s'ouvre plus : les tournois sélectionnent encore 100 % des carrières d'étoile. Nouveau contrôle « senior caps per star career » (cible 6 à 10). Graines 42 / 1 / 2 / 3 : 7,70 / 7,54 / 7,78 / 7,82. Avec la mutation `reserved_weeks` → `[0]` (graine 42) : 4,70, **OUT**.
- **Héritage Cb / attaquant : dérive acceptée par le mainteneur, correctif suivi dans FOO-47.** La graine 3 donne 1,538 (cible ≤ 1,5), hors cible, non corrigé dans cette PR. Mesure de la revue sur 18 graines (1 à 16, 42, 99), 8 carrières par poste, `main` ramené au même échantillon : rapport moyen **1,373 sur `main` → 1,444 sur la PR**, soit + 0,071 (écart type apparié 0,159, erreur type 0,037, environ 1,9 erreur type). Graines hors cible : **3 / 18 sur `main` → 7 / 18 sur la PR**. L'estimation précédente (« + 0,05, le reste est du bruit ») était donc trop basse : l'effet est modéré mais réel.
  - minutes par apparition, moyenne sur 18 graines : attaquant 57,6 → 69,4 et Cb 62,4 → 74,8, soit **+ 20 % pour les deux postes** (les + 16 % / + 19 % de la graine 3 ne se généralisent pas) ;
  - production (comptes × `match_pace`) : attaquant + 13 %, Cb + 16 % ; honneurs en baisse pour les deux (attaquant 95 → 85, Cb 65 → 53) ; héritage total attaquant + 3 %, Cb + 9 %.
  
  Cause : `match_pace` (10 / 34) pondère par apparition, alors qu'une apparition dure environ 20 % de plus en saison de 34 journées ; la production gonfle donc pour les deux postes. L'asymétrie vient de la **composition de l'héritage** : sur `main`, les comptes pondérés font 78 % de l'héritage du Cb contre 61 % de celui de l'attaquant, qui dépend davantage des honneurs (en baisse). Pondérer l'héritage aux minutes plutôt qu'aux apparitions devrait ramener le rapport près de `main` : estimation arithmétique de la revue (production divisée par 1,2), d'environ 1,40 contre 1,37, **non exécutée ni mesurée**. Cette correction change la règle de l'héritage pour tous les postes ; elle est rattachée à FOO-47 (fiabilisation de cette cible), décision du mainteneur du 2026-12-14. La cible et l'échantillon ne sont pas modifiés.
