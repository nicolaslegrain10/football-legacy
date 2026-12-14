//! Fixture generation and league tables.

use crate::data::CompetitionDef;
use fl_domain::world::{Competition, Fixture, TableRow};
use fl_domain::{ClubId, FixtureId};

/// Length (in weeks) of the short seasons the weekly rates were tuned for.
pub const REFERENCE_SEASON_WEEKS: u8 = 13;

/// Share of a weekly rate applied each week so that what a season yields
/// (training, growth, narrative events, injuries) does not grow with its
/// length: a 34-match-day season is not three times a 10-match-day one. 1 for
/// seasons up to the reference length.
pub fn season_pace(weeks_in_season: u8) -> f32 {
    (REFERENCE_SEASON_WEEKS as f32 / weeks_in_season.max(1) as f32).min(1.0)
}

/// Same idea for what a match brings (experience, reputation, scouting,
/// legacy counts): the reference season had 10 match days, the other weeks
/// being the opening week, the mid-season break and the closing week.
pub fn match_pace(weeks_in_season: u8) -> f32 {
    let reference = REFERENCE_SEASON_WEEKS as f32 - 3.0;
    (reference / (weeks_in_season as f32 - 3.0).max(1.0)).min(1.0)
}

/// Reputation earned per match in a season longer than the reference one:
/// `match_pace`, trimmed by 25 %. Calibrated with `balance-report` (FOO-10):
/// the same performances over 34 match days made the character known faster
/// than over 10 (more appearances, better ratings), and sponsors came too early.
pub fn reputation_pace(weeks_in_season: u8) -> f32 {
    let pace = match_pace(weeks_in_season);
    if pace < 1.0 {
        pace * 0.75
    } else {
        pace
    }
}

/// Weeks no club plays in: the international window (the national team
/// plays, see `international::open_window`). A club match there would hide
/// the call-up, so the calendars skip these weeks.
pub fn reserved_weeks() -> [u8; 1] {
    [crate::international::window_week()]
}

/// Week of each match day (all rounds, in order) and the week the season
/// closes on. Reserved weeks are skipped; rest weeks come after each round
/// but the last.
fn schedule(def: &CompetitionDef, reserved: &[u8]) -> (Vec<u8>, usize) {
    let n = def.clubs.len();
    let matchdays = if n.is_multiple_of(2) { n - 1 } else { n };
    let cap = |w: usize| w.min(u8::MAX as usize) as u8;
    let mut week = def.first_match_week as usize;
    let mut weeks = Vec::with_capacity(matchdays * def.rounds as usize);
    for round in 0..def.rounds as usize {
        for _ in 0..matchdays {
            // `cap` saturates: a reserved week 255 would never be passed.
            while week < u8::MAX as usize && reserved.contains(&cap(week)) {
                week += 1;
            }
            weeks.push(cap(week));
            week += 1;
        }
        if round + 1 < def.rounds as usize {
            week += def.rest_weeks_after_round as usize;
        }
    }
    (weeks, week)
}

/// Weeks a season of this competition takes, the closing week included.
pub fn season_weeks(def: &CompetitionDef, reserved: &[u8]) -> u8 {
    schedule(def, reserved).1.min(u8::MAX as usize) as u8
}

/// Double (or n-fold) round robin using the circle method. Deterministic.
pub fn generate(
    def: &CompetitionDef,
    clubs: &[ClubId],
    first_fixture_id: FixtureId,
) -> Competition {
    let mut teams: Vec<Option<ClubId>> = clubs.iter().copied().map(Some).collect();
    if teams.len() % 2 == 1 {
        teams.push(None); // bye
    }
    let n = teams.len();
    let mut rounds_pairs: Vec<Vec<(ClubId, ClubId)>> = Vec::new();
    let mut rot = teams.clone();
    for r in 0..n - 1 {
        let mut pairs = Vec::new();
        for i in 0..n / 2 {
            let (a, b) = (rot[i], rot[n - 1 - i]);
            if let (Some(a), Some(b)) = (a, b) {
                // Alternate home advantage for fairness.
                if (r + i) % 2 == 0 {
                    pairs.push((a, b));
                } else {
                    pairs.push((b, a));
                }
            }
        }
        rounds_pairs.push(pairs);
        let last = rot.pop().unwrap();
        rot.insert(1, last);
    }

    let mut fixtures = Vec::new();
    let (matchday_weeks, closing_week) = schedule(def, &reserved_weeks());
    let mut matchday_weeks = matchday_weeks.into_iter();
    let mut id = first_fixture_id;
    for round in 0..def.rounds {
        for pairs in &rounds_pairs {
            let week = matchday_weeks.next().unwrap_or(u8::MAX);
            for (h, a) in pairs {
                let (home, away) = if round % 2 == 0 { (*h, *a) } else { (*a, *h) };
                fixtures.push(Fixture {
                    id,
                    week,
                    home,
                    away,
                    result: None,
                });
                id += 1;
            }
        }
    }
    Competition {
        id: def.id.clone(),
        name_key: def.name_key.clone(),
        clubs: clubs.to_vec(),
        fixtures,
        half_length_minutes: def.half_length_minutes,
        // One closing week for the season review.
        weeks_in_season: closing_week.min(u8::MAX as usize) as u8,
    }
}

pub fn table(c: &Competition, points_win: u16, points_draw: u16) -> Vec<TableRow> {
    let mut rows: Vec<TableRow> = c
        .clubs
        .iter()
        .map(|id| TableRow {
            club: *id,
            ..Default::default()
        })
        .collect();
    for f in &c.fixtures {
        let Some(r) = &f.result else { continue };
        for (club, gf, ga) in [
            (f.home, r.home_goals, r.away_goals),
            (f.away, r.away_goals, r.home_goals),
        ] {
            if let Some(row) = rows.iter_mut().find(|x| x.club == club) {
                row.played += 1;
                row.goals_for += gf as u16;
                row.goals_against += ga as u16;
                if gf > ga {
                    row.won += 1;
                    row.points += points_win;
                } else if gf == ga {
                    row.drawn += 1;
                    row.points += points_draw;
                } else {
                    row.lost += 1;
                }
            }
        }
    }
    rows.sort_by(|a, b| {
        b.points
            .cmp(&a.points)
            .then(b.goal_difference().cmp(&a.goal_difference()))
            .then(b.goals_for.cmp(&a.goals_for))
            .then(a.club.cmp(&b.club))
    });
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;

    #[test]
    fn every_pair_meets_home_and_away() {
        let def = &GameData::embedded().competition;
        let c = generate(def, &[1, 2, 3, 4], 1);
        assert_eq!(c.fixtures.len(), 12);
        for a in 1..=4u16 {
            for b in 1..=4u16 {
                if a != b {
                    let n = c
                        .fixtures
                        .iter()
                        .filter(|f| f.home == a && f.away == b)
                        .count();
                    assert_eq!(n, 1, "{a} vs {b}");
                }
            }
        }
    }

    #[test]
    fn a_reserved_last_week_does_not_hang_the_calendar() {
        // Regression (FOO-10 review 3): `window_week` = 255 looped forever.
        // Week 255 is where `cap` saturates: a season reaching it never left it.
        let mut def = GameData::embedded().competition.clone();
        def.first_match_week = 250;
        let (weeks, closing) = schedule(&def, &[u8::MAX]);
        assert_eq!(weeks.len(), (def.clubs.len() - 1) * def.rounds as usize);
        assert!(closing > 250);
        assert_eq!(season_weeks(&def, &[u8::MAX]), u8::MAX);
    }

    #[test]
    fn no_club_plays_twice_in_a_week() {
        let def = &GameData::embedded().competition;
        let c = generate(def, &[1, 2, 3, 4, 5], 1);
        for w in 0..=c.weeks_in_season {
            let mut seen = std::collections::BTreeSet::new();
            for f in c.fixtures.iter().filter(|f| f.week == w) {
                assert!(seen.insert(f.home));
                assert!(seen.insert(f.away));
            }
        }
    }

    #[test]
    fn table_points_match_results() {
        let def = &GameData::embedded().competition;
        let mut c = generate(def, &[1, 2, 3, 4], 1);
        for (i, f) in c.fixtures.iter_mut().enumerate() {
            f.result = Some(fl_domain::world::FixtureResult {
                home_goals: (i % 3) as u8,
                away_goals: 1,
            });
        }
        let t = table(&c, 3, 1);
        let total_points: u16 = t.iter().map(|r| r.points).sum();
        let draws = c
            .fixtures
            .iter()
            .filter(|f| f.result.as_ref().unwrap().home_goals == 1)
            .count() as u16;
        let decisive = c.fixtures.len() as u16 - draws;
        assert_eq!(total_points, decisive * 3 + draws * 2);
        let gf: u16 = t.iter().map(|r| r.goals_for).sum();
        let ga: u16 = t.iter().map(|r| r.goals_against).sum();
        assert_eq!(gf, ga);
    }
}
