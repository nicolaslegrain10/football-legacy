# Rapport d'équilibrage

Généré le 2026-12-04 avec `cargo run --release -p fl-simulation-cli -- balance-report --matches 3000 --careers 200` (seed 42).

```
# Balance report (seed 42, 3000 matches, 200 careers)
Targets are game-design hypotheses for 11-a-side U14 football (2x35 min), not verified data.

## Matches
  goals per match                           2.944   target [2.3, 3.6] OK
  goals per match (sd)                      1.737   target [1.2, 2.2] OK
  shots per team                           11.020   target [8, 15] OK
  shots on target per team                  5.221   target [2.5, 6] OK
  xG per team                               1.615   target [1, 1.8] OK
  total goals / total xG                    0.911   target [0.8, 1.2] OK
  pass accuracy                             0.791   target [0.7, 0.86] OK
  home possession share                     0.525   target [0.47, 0.56] OK
  yellow cards per team                     0.706   target [0.5, 2.2] OK
  corners per team                          3.299   target [2.5, 7] OK
  average player rating                     6.535   target [6.2, 6.8] OK
  player rating sd                          0.827   target [0.35, 1.1] OK
  home win rate                             0.442   target [0.35, 0.55] OK
  draw rate                                 0.189   target [0.15, 0.32] OK
  goal/event consistency errors             0.000   target [0, 0] OK
  score distribution (winner-loser): {"0-0": 145, "1-0": 498, "1-1": 255, "2-0": 415, "2-1": 420, "2-2": 137, "3-0": 251, "3-1": 236, "3-2": 116, "3-3": 24, "4-0": 132, "4-1": 100, "4-2": 42, "4-3": 11, "4-4": 5, "5-0": 93, "5-1": 72, "5-2": 36, "5-3": 9, "5-4": 3}
  goals by position: {"Am": 265, "Cb": 723, "Cm": 1114, "Dm": 361, "Fb": 463, "St": 3213, "W": 2692}

## Careers (character on autopilot, 1 season each)
  character appearances / 6                 5.915   target [3, 6] OK
  character goals per season                1.815   target [1, 6] OK
  character average rating                  6.601   target [6.1, 7.2] OK
  interventions in last match               3.280   target [1, 6] OK
  overall gain over a season                1.855   target [1.5, 6] OK
  narrative events per season               6.610   target [3, 9] OK
  event frequency: {"bench_frustration": 7, "captain_for_a_day": 24, "coach_extra_drills": 54, "fatigue_warning": 17, "first_day": 200, "friend_birthday": 114, "local_newspaper": 29, "parent_pressure": 6, "rival_banter": 168, "rival_rematch": 54, "school_test": 155, "scout_in_stands": 75, "struggling_teammate": 183, "struggling_teammate_later": 50, "struggling_teammate_thanks": 66, "tactical_suggestion": 120}
  timing: 6.6 ms per simulated season

RESULT: ALL WITHIN TARGETS
```

## Lecture
- Toutes les métriques sont dans les cibles de design.
- Buts/xG = 0,91 : les finisseurs U14 convertissent un peu moins que l'xG nominal, ce qui est cohérent avec des attributs de finition faibles à cet âge.
- **Point d'attention** : le personnage joue presque tous les matchs (5,9 / 6). La concurrence pour la titularisation est trop faible (US-014).
- **Répétitivité** : `struggling_teammate` apparaît dans 92 % des premières saisons et `rival_banter` dans 84 %. Comme ils sont uniques par carrière, ils deviendront répétitifs d'une carrière à l'autre (US-021).
- `academy_trial_invite` n'apparaît qu'en saison 2 et n'est donc pas visible dans un rapport d'une seule saison.
