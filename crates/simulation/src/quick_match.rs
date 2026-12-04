//! Statistical simulation level (lot 11) for leagues far from the character:
//! the score and its scorers are drawn from the two line-ups' strength, at a
//! fraction of the cost of the full match engine. Every statistic it produces
//! (goals, assists, minutes, clean sheets, ratings) comes from these
//! simulated goal events.
//!
//! The three levels:
//! - detailed: the character's match (`MatchSession` with interventions);
//! - standard: other matches of the character's country (`MatchSession`);
//! - statistical: other countries (this module).

use crate::match_engine::{select_lineup, Players};
use crate::rng::Rng;
use fl_domain::matchday::*;
use fl_domain::player::Position;
use fl_domain::world::{Club, Fixture};
use fl_domain::PlayerId;

/// Goals per team over 90 minutes between equal sides.
const BASE_GOALS_90: f32 = 1.3;
const HOME_FACTOR: f32 = 1.12;
/// Sensitivity of the expected goals to the strength gap.
const STRENGTH_SLOPE: f32 = 0.045;

fn poisson(rng: &mut Rng, lambda: f32) -> u8 {
    // Knuth; lambda stays small (< 6) here.
    let l = (-lambda).exp();
    let mut k = 0u8;
    let mut p = 1.0f32;
    loop {
        p *= rng.range_f32(0.0, 1.0);
        if p <= l || k >= 12 {
            return k;
        }
        k += 1;
    }
}

fn scoring_weight(pos: Position) -> f32 {
    match pos {
        Position::St => 5.0,
        Position::W => 3.0,
        Position::Am => 3.0,
        Position::Cm => 1.4,
        Position::Dm => 0.6,
        Position::Fb => 0.5,
        Position::Cb => 0.7,
        Position::Gk => 0.0,
    }
}

fn assist_weight(pos: Position) -> f32 {
    match pos {
        Position::Am | Position::W => 3.0,
        Position::Cm | Position::St => 2.0,
        Position::Fb => 1.5,
        Position::Dm => 1.0,
        Position::Cb => 0.4,
        Position::Gk => 0.05,
    }
}

pub fn simulate(
    seed: u64,
    f: &Fixture,
    home: &Club,
    away: &Club,
    players: &Players,
    half_length: u8,
) -> MatchReport {
    let mut rng = Rng::stream(seed, "quick-match", &[f.id as u64]);
    let (hxi, _) = select_lineup(home, players, &mut rng);
    let (axi, _) = select_lineup(away, players, &mut rng);
    let strength = |xi: &[(PlayerId, Position)]| {
        xi.iter()
            .map(|(id, slot)| players[id].ability_at(*slot))
            .sum::<f32>()
            / xi.len().max(1) as f32
    };
    let (sh, sa) = (strength(&hxi), strength(&axi));
    let total = half_length * 2;
    let scale = total as f32 / 90.0;
    let lh = BASE_GOALS_90 * scale * HOME_FACTOR * ((sh - sa) * STRENGTH_SLOPE).exp();
    let la = BASE_GOALS_90 * scale * ((sa - sh) * STRENGTH_SLOPE).exp();
    let goals = [poisson(&mut rng, lh), poisson(&mut rng, la)];

    let mut lines: Vec<PlayerLine> = Vec::new();
    for (side, xi) in [(Side::Home, &hxi), (Side::Away, &axi)] {
        for (id, slot) in xi.iter() {
            lines.push(PlayerLine {
                player: *id,
                side: Some(side),
                position: Some(*slot),
                started: true,
                minutes: total,
                goals: 0,
                assists: 0,
                shots: 0,
                shots_on_target: 0,
                xg: 0.0,
                xa: 0.0,
                key_passes: 0,
                passes: 0,
                passes_completed: 0,
                duels: 0,
                duels_won: 0,
                dribbles: 0,
                dribbles_won: 0,
                tackles: 0,
                interceptions: 0,
                saves: 0,
                fouls: 0,
                yellow_cards: 0,
                red_cards: 0,
                rating: 6.4,
            });
        }
    }
    let mut events = Vec::new();
    let mut stats = [TeamStats::default(), TeamStats::default()];
    for (si, (side, xi)) in [(Side::Home, &hxi), (Side::Away, &axi)]
        .into_iter()
        .enumerate()
    {
        for _ in 0..goals[si] {
            let w: Vec<f32> = xi
                .iter()
                .map(|(id, slot)| {
                    scoring_weight(*slot) * (0.5 + players[id].ability_at(*slot) / 100.0)
                })
                .collect();
            let scorer = xi[rng.weighted_index(&w).unwrap_or(0)].0;
            let assist = if rng.chance(0.7) {
                let w: Vec<f32> = xi
                    .iter()
                    .map(|(id, slot)| {
                        if *id == scorer {
                            0.0
                        } else {
                            assist_weight(*slot)
                        }
                    })
                    .collect();
                rng.weighted_index(&w).map(|i| xi[i].0)
            } else {
                None
            };
            let minute = rng.range_u32(1, total as u32) as u8;
            events.push(MatchEvent {
                minute,
                side,
                kind: MatchEventKind::Goal,
                player: Some(scorer),
                secondary: assist,
                xg: None,
                by_protagonist: false,
            });
            stats[si].shots += 1;
            stats[si].shots_on_target += 1;
            for l in lines.iter_mut() {
                if l.player == scorer {
                    l.goals += 1;
                    l.shots += 1;
                    l.shots_on_target += 1;
                    l.rating += 0.9;
                }
                if Some(l.player) == assist {
                    l.assists += 1;
                    l.rating += 0.5;
                }
            }
        }
    }
    events.sort_by_key(|e| e.minute);
    for l in lines.iter_mut() {
        let (gf, ga) = if l.side == Some(Side::Home) {
            (goals[0], goals[1])
        } else {
            (goals[1], goals[0])
        };
        l.rating += match gf.cmp(&ga) {
            std::cmp::Ordering::Greater => 0.3,
            std::cmp::Ordering::Equal => 0.0,
            std::cmp::Ordering::Less => -0.3,
        };
        if ga == 0 && matches!(l.position, Some(Position::Gk | Position::Cb | Position::Fb)) {
            l.rating += 0.4;
        }
        l.rating = (l.rating + rng.normal() * 0.3).clamp(4.0, 10.0);
    }
    let motm = lines
        .iter()
        .max_by(|a, b| a.rating.total_cmp(&b.rating).then(b.player.cmp(&a.player)))
        .map(|l| l.player);
    let [home_stats, away_stats] = stats;
    MatchReport {
        fixture: f.id,
        week: f.week,
        home: home.id,
        away: away.id,
        home_goals: goals[0],
        away_goals: goals[1],
        events,
        home_stats,
        away_stats,
        lines,
        man_of_the_match: motm,
        interventions: vec![],
    }
}
