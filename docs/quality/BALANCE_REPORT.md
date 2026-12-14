# Rapport d'équilibrage

Généré le 2026-12-14 à la tête de la branche FOO-52 (basée sur `main` bda9145) avec `cargo run --release -p fl-simulation-cli -- balance-report` (seed 42, 2000 matchs, 200 carrières). Nouvelle métrique FOO-52 (carrières complètes) : part du texte d'événement le plus fréquent, variantes comprises, cible ≤ 5 % ; mesurée à 3,5 % (74 textes distincts) contre 9,1 % (transfer_rumour) et 5,1 % (veteran_leadership) tant que ces deux événements n'avaient pas de variantes.

Analyse d'impact (main bda9145 contre la PR, graines 42 et 99, tout dans les cibles). **Ce n'est pas qu'un changement de texte** : quatre choix sont ajoutés à des événements existants. `promise_rematch` (après une défaite : motivation +4, affinité du rival +1) s'ajoute aux choix de base ; il ne remplace pas `tease`, qui reste réservé aux victoires et n'est donc pas proposé après une défaite. `next_time` (après un nul : motivation +3, sans effet sur l'affinité) s'ajoute de la même façon. Dans la conférence de presse, `stay_positive` (après une défaite lourde : moral +2, cohésion +2) et `ask_minutes` (remplaçant : réputation locale +3, confiance du coach -3) remplacent `ambition` avec des effets propres à leur texte ; `take_blame` et `patience` reprennent ceux de `team_first`. L'équivalence est contrôlée, pas supposée : le test `own_choices_of_a_variant_stay_equivalent_on_average_to_the_base_choices` exige que la moyenne des effets par statistique des choix propres d'une variante reste à moins de 2 points de celle des choix de base réellement proposés dans le même contexte (ceux dont les conditions tiennent pour tous les résultats qui déclenchent la variante : `tease` est donc exclu après une défaite ou un nul), avec le même signe quand les deux dépassent 1. Les métriques de match sont identiques à la virgule près (buts par match 2,967 et 3,082). Seule la carrière complète bouge, parce que les tirages de texte et les effets déplacent les flux aléatoires : legacy moyen 343 → 346 (graine 42) et 337 → 341 (graine 99). Rapports legacy/attaquant, graine 42 : Cm 1,204 → 1,078, Cb 1,259 → 1,321 (Gk 0,855) ; graine 99 : Cm 1,221 → 1,199, Cb 1,506 (hors cible sur `main`) → 1,387 (Gk 0,961, inchangé). Les écarts vont dans les deux sens et restent dans les cibles ; ils sont du niveau du bruit d'une graine et je ne les attribue pas à une règle précise.

```
# Balance report (seed 42, 2000 matches, 200 careers)
Targets are game-design hypotheses for 11-a-side U14 football (2x35 min), not verified data.

## Matches
  goals per match                           2.967   target [2.3, 3.6] OK
  goals per match (sd)                      1.746   target [1.2, 2.2] OK
  shots per team                           11.096   target [8, 15] OK
  shots on target per team                  5.269   target [2.5, 6] OK
  xG per team                               1.627   target [1, 1.8] OK
  total goals / total xG                    0.912   target [0.8, 1.2] OK
  pass accuracy                             0.791   target [0.7, 0.86] OK
  home possession share                     0.524   target [0.47, 0.56] OK
  yellow cards per team                     0.706   target [0.5, 2.2] OK
  corners per team                          3.361   target [2.5, 7] OK
  average player rating                     6.538   target [6.2, 6.8] OK
  player rating sd                          0.835   target [0.35, 1.1] OK
  home win rate                             0.445   target [0.35, 0.55] OK
  draw rate                                 0.183   target [0.15, 0.32] OK
  goal/event consistency errors             0.000   target [0, 0] OK
  score distribution (winner-loser): {"0-0": 95, "1-0": 317, "1-1": 171, "2-0": 280, "2-1": 271, "2-2": 85, "3-0": 186, "3-1": 159, "3-2": 69, "3-3": 13, "4-0": 93, "4-1": 71, "4-2": 25, "4-3": 8, "4-4": 2, "5-0": 68, "5-1": 52, "5-2": 27, "5-3": 5, "5-4": 2, "5-5": 1}
  goals by position: {"Am": 176, "Cb": 477, "Cm": 727, "Dm": 204, "Fb": 297, "St": 2255, "W": 1799}

## Careers (character on autopilot, 1 season each)
  character appearances / 6                 5.855   target [3.6, 6] OK
  character starts / 6                      2.565   target [2.1, 4.8] OK
  character goals per season                1.195   target [1, 6] OK
  character average rating                  6.413   target [6.1, 7.2] OK
  interventions in last match               4.470   target [1, 14] OK
  QTE per 90 min (last match, >=30 min)    10.666   target [9, 11] OK
  overall gain over a season                1.788   target [1.5, 6] OK
  narrative events per season               6.535   target [3, 9] OK
  event frequency: {"bench_frustration": 4, "captain_for_a_day": 8, "captain_noticed": 5, "coach_extra_drills": 16, "coach_the_kids": 64, "decisive_goal": 2, "derby_hype": 46, "first_day": 200, "friend_birthday": 64, "futsal_tournament": 26, "grandparents_visit": 67, "heavy_defeat": 35, "injured_teammate": 57, "late_night_games": 50, "local_newspaper": 4, "mentor_farewell": 4, "mentor_session": 12, "new_boots": 57, "older_player_advice": 53, "parent_pressure": 3, "rain_training": 60, "referee_controversy": 27, "rival_after_meeting": 66, "rival_banter": 61, "rival_rematch": 17, "school_test": 86, "scout_in_stands": 27, "struggling_teammate": 51, "struggling_teammate_later": 9, "struggling_teammate_thanks": 20, "study_group": 15, "tactical_suggestion": 55, "video_analysis": 34, "yellow_card_talk": 2}
  max share of careers with a given event    0.430   target [0, 0.6] OK
  timing: 6.1 ms per simulated season

## Other positions (character on autopilot, 1 season each)
  W: appearances / 6                        5.940   target [3, 6] OK
  W: average rating                         6.743   target [6, 7.2] OK
  W: interventions (last match, >=30 min)    5.552   target [1, 14] OK
  W: QTE per 90 min (last match, >=30 min)   10.729   target [9, 11] OK
  W: tackles+interceptions+saves per season 12.3
  Cm: appearances / 6                       5.830   target [3, 6] OK
  Cm: average rating                        6.741   target [6, 7.2] OK
  Cm: interventions (last match, >=30 min)    6.943   target [1, 14] OK
  Cm: QTE per 90 min (last match, >=30 min)   10.393   target [9, 11] OK
  Cm: tackles+interceptions+saves per season 33.9
  Cb: appearances / 6                       5.890   target [3, 6] OK
  Cb: average rating                        6.338   target [6, 7.2] OK
  Cb: interventions (last match, >=30 min)    5.689   target [1, 14] OK
  Cb: QTE per 90 min (last match, >=30 min)   10.385   target [9, 11] OK
  Cb: tackles+interceptions+saves per season 39.3
  Gk: appearances / 6                       4.550   target [3, 6] OK
  Gk: average rating                        6.443   target [6, 7.2] OK
  Gk: interventions (last match, >=30 min)    8.054   target [1, 14] OK
  Gk: QTE per 90 min (last match, >=30 min)   10.286   target [9, 11] OK
  Gk: tackles+interceptions+saves per season 21.4

## Youth pathway (striker, 4 seasons + start of the 5th, autopilot with random choices)
  scouted 0.41, trial 0.24, admitted 0.14, joined 0.07
  share of careers scouted in 3 seasons     0.410   target [0.3, 0.9] OK
  academy admission rate after a trial      0.571   target [0.3, 0.8] OK
  share of careers joining an academy       0.065   target [0.02, 0.45] OK

## First professional contract (striker, 6 seasons, autopilot)
  agent 0.71, offer at 17 0.46, offer by 18 0.49, released 0.01, first wage 1806
  share of careers with an agent by 18      0.710   target [0.4, 1] OK
  share of careers offered a pro contract by 18    0.490   target [0.2, 0.8] OK
  share of careers released by an academy    0.010   target [0, 0.25] OK
  first monthly salary (EUR)             1806.122   target [1200, 6000] OK

## Senior pyramid (striker, 8 seasons, autopilot signs the first offer)
  senior at 19 1.00, pro club at 20 0.46, loan 0.34, transfer 0.00, promoted/relegated 0.16
  share of careers in senior football at 19    1.000   target [0.95, 1] OK
  share of careers at a pro club at 20      0.460   target [0.15, 0.75] OK
  senior seasons: appearances               6.733   target [4, 10] OK
  senior seasons: average rating            6.929   target [6, 7.4] OK
  Pro League 1: goals per match             3.024   target [2, 3.6] OK
  loans and transfers are reported, not targeted (autopilot accepts any offer)

## National teams (striker, 8 seasons, autopilot)
  youth caps 0.42, senior caps 0.00, tournament won 0.14
  share of careers with a youth cap         0.420   target [0.1, 0.7] OK
  share of careers with a senior cap by 20    0.000   target [0, 0.25] OK
  youth internationals: average rating      6.916   target [5.8, 7.6] OK

## Rival, media and money (striker, 8 seasons, autopilot)
  rival met 3+ times 0.98, rival in the same league 1.00, sponsor 0.56, headlines/season 2.1, savings at 20 13657
  share of careers meeting the rival 3+ times    0.980   target [0.5, 1] OK
  seasons with the rival in the same league    1.000   target [0.8, 1] OK
  share of careers with a sponsor by 20     0.560   target [0.1, 0.8] OK
  headlines per season                      2.143   target [0.5, 5] OK
  savings at 20 (EUR)                    13656.680   target [0, 400000] OK

## Whole careers (striker, autopilot until retirement)
  retired 20/20, seasons 22.9, legacy 346
  2288 event texts, 74 distinct; most frequent:
    events.press_conference.variants.benched.text 80 (3.5 %)
    events.rival_press_comparison.text 80 (3.5 %)
    events.veteran_leadership.text 79 (3.5 %)
    events.transfer_rumour.variants.prime.text 75 (3.3 %)
    events.bench_frustration.text 74 (3.2 %)
    events.transfer_rumour.variants.veteran.text 74 (3.2 %)
    events.rival_after_meeting.variants.win.text 72 (3.1 %)
    events.fatigue_warning.variants.veteran.text 65 (2.8 %)
  whole careers: share of the most frequent event text    0.035   target [0, 0.05] OK
  retirement age                           34.900   target [33, 40] OK
  age reaching the peak level (within 1 point)   26.050   target [23, 30] OK
  overall change from 28 to 33             -1.683   target [-12, -1] OK
  career goals per appearance (striker)     0.417   target [0.2, 0.9] OK
  narrative events per season by age (informative; adult target 6 to 7):
    13-15   5.68 (341 events, 60 seasons)
    16-18   5.45 (327 events, 60 seasons)
    19-24   4.63 (556 events, 120 seasons)
    25-29   3.77 (377 events, 100 seasons)
    30+     3.36 (397 events, 118 seasons)

## Youth events at 30 (striker forced to 30, 200 seasons, autopilot)
  200 seasons, 1276 events, 20 youth events watched (incl. older_player_advice, scout_in_stands)
  youth events fired at 30+                 0.000   target [0, 0] OK
  seasons simulated at 30+                200.000   target [200, 200] OK

## Senior narrative (striker, 18 to 27, autopilot)
  400 events in 90 senior seasons, 24 distinct, save size at 26 1565 kB
  senior seasons: narrative events per season    4.444   target [2, 8] OK
  senior seasons: share of the most frequent event    0.165   target [0, 0.25] OK
  save size at 26 (kB)                   1564.578   target [0, 2500] OK

## Legacy by position (whole careers, autopilot)
  St: legacy 352
  Cm: legacy 380
  Cb: legacy 465
  Gk: legacy 301
  Cm legacy / striker legacy                1.078   target [0.6, 1.5] OK
  Cb legacy / striker legacy                1.321   target [0.6, 1.5] OK
  Gk legacy / striker legacy                0.855   target [0.6, 1.5] OK

## World renewal (12 seasons, autopilot)
  players in the save after 12 seasons 775
  senior squads: players per club after 12 seasons   17.044   target [16.5, 18.5] OK
  senior squads: average age after 12 seasons   25.888   target [22, 28] OK
  leagues abroad (statistical level): goals per match    2.834   target [2.2, 3.4] OK

RESULT: ALL WITHIN TARGETS
```
