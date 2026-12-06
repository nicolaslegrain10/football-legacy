# Rapport d'équilibrage

Généré le 2026-12-05 avec `cargo run --release -p fl-simulation-cli -- balance-report` (seed 42, 2000 matchs, 200 carrières). Vérifié aussi avec `--seed 7` et `--seed 99` : ALL WITHIN TARGETS sur les trois graines.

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
  character appearances / 6                 5.835   target [3.6, 6] OK
  character starts / 6                      2.510   target [2.1, 4.8] OK
  character goals per season                1.220   target [1, 6] OK
  character average rating                  6.384   target [6.1, 7.2] OK
  interventions in last match               3.255   target [1, 6] OK
  overall gain over a season                1.779   target [1.5, 6] OK
  narrative events per season               6.515   target [3, 9] OK
  event frequency: {"bench_frustration": 5, "captain_for_a_day": 12, "captain_noticed": 9, "coach_extra_drills": 20, "coach_the_kids": 58, "decisive_goal": 1, "derby_hype": 51, "fatigue_warning": 3, "first_day": 200, "friend_birthday": 65, "futsal_tournament": 28, "grandparents_visit": 67, "heavy_defeat": 44, "injured_teammate": 41, "late_night_games": 50, "local_newspaper": 3, "mentor_farewell": 4, "mentor_session": 12, "new_boots": 61, "older_player_advice": 51, "parent_pressure": 4, "rain_training": 62, "referee_controversy": 22, "rival_after_meeting": 59, "rival_banter": 63, "rival_rematch": 21, "school_test": 91, "scout_in_stands": 24, "struggling_teammate": 56, "struggling_teammate_later": 9, "struggling_teammate_thanks": 16, "study_group": 15, "tactical_suggestion": 56, "video_analysis": 19, "yellow_card_talk": 1}
  max share of careers with a given event    0.455   target [0, 0.6] OK
  timing: 5.2 ms per simulated season

## Other positions (character on autopilot, 1 season each)
  W: appearances / 6                        5.940   target [3, 6] OK
  W: average rating                         6.539   target [6, 7.2] OK
  W: interventions (last match, >=30 min)    2.815   target [1, 6.5] OK
  W: tackles+interceptions+saves per season 8.5
  Cm: appearances / 6                       5.750   target [3, 6] OK
  Cm: average rating                        6.351   target [6, 7.2] OK
  Cm: interventions (last match, >=30 min)    3.089   target [1, 6.5] OK
  Cm: tackles+interceptions+saves per season 24.2
  Cb: appearances / 6                       5.820   target [3, 6] OK
  Cb: average rating                        6.198   target [6, 7.2] OK
  Cb: interventions (last match, >=30 min)    4.209   target [1, 6.5] OK
  Cb: tackles+interceptions+saves per season 39.4
  Gk: appearances / 6                       4.470   target [3, 6] OK
  Gk: average rating                        6.349   target [6, 7.2] OK
  Gk: interventions (last match, >=30 min)    6.121   target [1, 6.5] OK
  Gk: tackles+interceptions+saves per season 19.3

## Youth pathway (striker, 4 seasons + start of the 5th, autopilot with random choices)
  scouted 0.41, trial 0.23, admitted 0.12, joined 0.06
  share of careers scouted in 3 seasons     0.405   target [0.3, 0.9] OK
  academy admission rate after a trial      0.543   target [0.3, 0.8] OK
  share of careers joining an academy       0.055   target [0.02, 0.45] OK

## First professional contract (striker, 6 seasons, autopilot)
  agent 0.72, offer at 17 0.50, offer by 18 0.52, released 0.02, first wage 1803
  share of careers with an agent by 18      0.720   target [0.4, 1] OK
  share of careers offered a pro contract by 18    0.520   target [0.2, 0.8] OK
  share of careers released by an academy    0.020   target [0, 0.25] OK
  first monthly salary (EUR)             1802.885   target [1200, 6000] OK

## Senior pyramid (striker, 8 seasons, autopilot signs the first offer)
  senior at 19 1.00, pro club at 20 0.50, loan 0.34, transfer 0.00, promoted/relegated 0.18
  share of careers in senior football at 19    1.000   target [0.95, 1] OK
  share of careers at a pro club at 20      0.500   target [0.15, 0.75] OK
  senior seasons: appearances               6.667   target [4, 10] OK
  senior seasons: average rating            6.939   target [6, 7.4] OK
  Pro League 1: goals per match             3.019   target [2, 3.6] OK
  loans and transfers are reported, not targeted (autopilot accepts any offer)

## National teams (striker, 8 seasons, autopilot)
  youth caps 0.42, senior caps 0.00, tournament won 0.14
  share of careers with a youth cap         0.420   target [0.1, 0.7] OK
  share of careers with a senior cap by 20    0.000   target [0, 0.25] OK
  youth internationals: average rating      7.053   target [5.8, 7.6] OK

## Rival, media and money (striker, 8 seasons, autopilot)
  rival met 3+ times 1.00, rival in the same league 1.00, sponsor 0.54, headlines/season 2.0, savings at 20 16054
  share of careers meeting the rival 3+ times    1.000   target [0.5, 1] OK
  seasons with the rival in the same league    1.000   target [0.8, 1] OK
  share of careers with a sponsor by 20     0.540   target [0.1, 0.8] OK
  headlines per season                      2.005   target [0.5, 5] OK
  savings at 20 (EUR)                    16053.640   target [0, 400000] OK

## Whole careers (striker, autopilot until retirement)
  retired 20/20, seasons 22.9, legacy 343
  retirement age                           34.950   target [33, 40] OK
  age reaching the peak level (within 1 point)   25.850   target [23, 30] OK
  overall change from 28 to 33             -1.735   target [-12, -1] OK
  career goals per appearance (striker)     0.488   target [0.2, 0.9] OK
  narrative events per season by age (informative; adult target 6 to 7):
    13-15   5.73 (344 events, 60 seasons)
    16-18   5.15 (309 events, 60 seasons)
    19-24   4.73 (568 events, 120 seasons)
    25-29   3.84 (384 events, 100 seasons)
    30+     3.34 (398 events, 119 seasons)

## Youth events at 30 (striker forced to 30, 200 seasons, autopilot)
  200 seasons, 1290 events, 20 youth events watched (incl. older_player_advice, scout_in_stands)
  youth events fired at 30+                 0.000   target [0, 0] OK
  seasons simulated at 30+                200.000   target [200, 200] OK

## Senior narrative (striker, 18 to 27, autopilot)
  412 events in 90 senior seasons, 25 distinct, save size at 26 1559 kB
  senior seasons: narrative events per season    4.578   target [2, 8] OK
  senior seasons: share of the most frequent event    0.172   target [0, 0.25] OK
  save size at 26 (kB)                   1559.440   target [0, 2500] OK

## Legacy by position (whole careers, autopilot)
  St: legacy 364
  Cm: legacy 312
  Cb: legacy 386
  Gk: legacy 261
  Cm legacy / striker legacy                0.859   target [0.6, 1.5] OK
  Cb legacy / striker legacy                1.060   target [0.6, 1.5] OK
  Gk legacy / striker legacy                0.717   target [0.6, 1.5] OK

## World renewal (12 seasons, autopilot)
  players in the save after 12 seasons 778
  senior squads: players per club after 12 seasons   17.044   target [16.5, 18.5] OK
  senior squads: average age after 12 seasons   25.883   target [22, 28] OK
  leagues abroad (statistical level): goals per match    2.836   target [2.2, 3.4] OK

RESULT: ALL WITHIN TARGETS
```
