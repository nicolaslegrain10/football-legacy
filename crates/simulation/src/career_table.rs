//! Season-by-season career table, totals, records and milestones (FOO-56).
//!
//! Everything shown on the "Career" tab is computed here from the recorded
//! season history and simulated match lines; the UI only formats values.

use crate::career::journal;
use crate::data::GameData;
use crate::state::GameState;
use fl_domain::career::{JournalEntry, MatchRecordEntry, SeasonRecord};
use fl_domain::contracts::{BestSeasonView, CareerTable, CareerTableRow, CareerTotalRow, Phase};
use fl_domain::matchday::PlayerLine;
use fl_domain::player::SeasonStats;

/// Minimum minutes for a match to count as the best-rated match.
const MIN_MINUTES_FOR_RATING_RECORD: u8 = 30;

fn avg(stats: &SeasonStats) -> Option<f32> {
    (stats.appearances > 0).then(|| stats.avg_rating())
}

fn total_row(club_name: &str, rows: &[&SeasonRecord]) -> CareerTotalRow {
    let mut s = SeasonStats::default();
    for r in rows {
        s.appearances += r.stats.appearances;
        s.starts += r.stats.starts;
        s.goals += r.stats.goals;
        s.assists += r.stats.assists;
        s.rating_sum += r.stats.rating_sum;
    }
    CareerTotalRow {
        club_name: club_name.to_string(),
        seasons: rows.len() as u16,
        appearances: s.appearances,
        starts: s.starts,
        goals: s.goals,
        assists: s.assists,
        avg_rating: avg(&s),
    }
}

fn best_view(r: &SeasonRecord) -> BestSeasonView {
    BestSeasonView {
        season: r.season,
        club_name: r.club_name.clone(),
        goals: r.stats.goals,
        avg_rating: avg(&r.stats),
    }
}

/// History table (one row per finished season), totals per club and overall,
/// best seasons and single-match records.
pub fn career_table(s: &GameState) -> CareerTable {
    let hist = &s.career.season_history;
    let rows = hist
        .iter()
        .map(|r| CareerTableRow {
            season: r.season,
            age: r.age,
            club_name: r.club_name.clone(),
            competition_key: r.competition_key.clone(),
            // Same convention as the league page and the honours: age class of the season.
            competition_age: r.age + 1,
            appearances: r.stats.appearances,
            starts: r.stats.starts,
            goals: r.stats.goals,
            assists: r.stats.assists,
            avg_rating: avg(&r.stats),
            league_position: r.league_position,
        })
        .collect();
    // Clubs in order of first season.
    let mut clubs: Vec<&str> = Vec::new();
    for r in hist {
        if !clubs.contains(&r.club_name.as_str()) {
            clubs.push(&r.club_name);
        }
    }
    let club_totals = clubs
        .iter()
        .map(|c| {
            let of: Vec<&SeasonRecord> = hist.iter().filter(|r| r.club_name == *c).collect();
            total_row(c, &of)
        })
        .collect();
    let all: Vec<&SeasonRecord> = hist.iter().collect();
    let total = (!hist.is_empty()).then(|| total_row("", &all));
    // Seasons with at least one match; ties go to the earliest season.
    let played = || hist.iter().filter(|r| r.stats.appearances > 0);
    let best_season_goals = played()
        .max_by(|a, b| {
            a.stats
                .goals
                .cmp(&b.stats.goals)
                .then(a.stats.avg_rating().total_cmp(&b.stats.avg_rating()))
                .then(b.season.cmp(&a.season))
        })
        .map(best_view);
    let best_season_rating = played()
        .max_by(|a, b| {
            a.stats
                .avg_rating()
                .total_cmp(&b.stats.avg_rating())
                .then(b.season.cmp(&a.season))
        })
        .map(best_view);
    CareerTable {
        rows,
        club_totals,
        total,
        best_season_goals,
        best_season_rating,
        match_records: s.career.match_records.clone(),
    }
}

/// Updates the personal single-match records with one simulated line.
pub fn update_match_records(s: &mut GameState, l: &PlayerLine, opponent: &str) {
    let season = s.date.season;
    let entry = |value: f32| MatchRecordEntry {
        value,
        season,
        opponent: opponent.to_string(),
    };
    let rec = &mut s.career.match_records;
    let beats = |cur: &Option<MatchRecordEntry>, v: f32| cur.as_ref().is_none_or(|c| v > c.value);
    if l.goals > 0 && beats(&rec.most_goals, l.goals as f32) {
        rec.most_goals = Some(entry(l.goals as f32));
    }
    if l.assists > 0 && beats(&rec.most_assists, l.assists as f32) {
        rec.most_assists = Some(entry(l.assists as f32));
    }
    if l.minutes >= MIN_MINUTES_FOR_RATING_RECORD && beats(&rec.best_rating, l.rating) {
        rec.best_rating = Some(entry(l.rating));
    }
}

/// Writes one importance-3 journal entry for every threshold crossed when a
/// career total goes from `before` to `after`. Each threshold is crossed once.
fn crossed(s: &mut GameState, key: &str, thresholds: &[u32], before: u32, after: u32) {
    for &t in thresholds.iter().filter(|&&t| before < t && t <= after) {
        journal(s, key, &[("count", t.to_string())], 3);
    }
}

pub fn goal_milestones(s: &mut GameState, before: u32, after: u32) {
    let t = &GameData::embedded().balancing.milestones.goals;
    crossed(s, "journal.milestone.goals", t, before, after);
}

pub fn app_milestones(s: &mut GameState, before: u32, after: u32) {
    let t = &GameData::embedded().balancing.milestones.apps;
    crossed(s, "journal.milestone.apps", t, before, after);
}

pub fn cap_milestones(s: &mut GameState, before: u32, after: u32) {
    let t = &GameData::embedded().balancing.milestones.caps;
    crossed(s, "journal.milestone.caps", t, before, after);
}

/// Milestones written while the match of the current report was played.
pub fn report_milestones(s: &GameState) -> Vec<JournalEntry> {
    let (Phase::PostMatch, Some(r)) = (s.phase, s.last_report.as_ref()) else {
        return vec![];
    };
    s.career
        .journal
        .iter()
        .rev()
        .take(12)
        .filter(|j| {
            j.key.starts_with("journal.milestone.") && j.season == s.date.season && j.week == r.week
        })
        .cloned()
        .collect()
}
