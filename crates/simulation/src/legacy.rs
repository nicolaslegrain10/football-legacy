//! Lot 14: the end of a career. Ageing of the character, position changes,
//! retirement, the biography built from what was simulated, and the legacy
//! score used by the Hall of Fame.

use crate::career::journal;
use crate::rng::{fnv1a, Rng};
use crate::state::GameState;
use fl_domain::contracts::Phase;
use fl_domain::employment::*;
use fl_domain::player::{Position, SeasonStats};
use fl_domain::Attr;
use std::collections::BTreeMap;

pub const RETIREMENT_MIN_AGE: u8 = 30;
pub const RETIREMENT_MAX_AGE: u8 = 40;
/// A new position must not cost more than this much ability (unless it is the
/// secondary position).
pub const POSITION_TOLERANCE: f32 = 4.0;

pub fn line(key: &str, params: &[(&str, String)]) -> BioLine {
    BioLine {
        key: key.to_string(),
        params: params
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
    }
}

pub fn honour(s: &mut GameState, season: u16, key: &str, params: &[(&str, String)]) {
    s.career.honours.push(Honour {
        season,
        line: line(key, params),
    });
}

// ---------------------------------------------------------------------------
// Ageing
// ---------------------------------------------------------------------------

/// Start of a season (age already increased): from 30 the character loses
/// physical qualities; professional players lose less.
pub fn age_protagonist(s: &mut GameState) {
    let age = s.protagonist().age;
    if age < 30 {
        return;
    }
    let mut rng = Rng::stream(s.seed, "ageing", &[s.date.season as u64]);
    let p = s.protagonist_mut();
    let care = 1.15 - p.attributes.get(Attr::Professionalism) / 200.0;
    let years = (age - 29) as f32;
    let mut attrs = vec![
        Attr::Speed,
        Attr::Acceleration,
        Attr::Stamina,
        Attr::Agility,
        Attr::Reactions,
        Attr::Balance,
    ];
    if age >= 33 {
        attrs.push(Attr::Strength);
    }
    for a in attrs {
        p.attributes
            .add(a, -rng.range_f32(0.8, 2.0) * years / 2.0 * care);
    }
    // From 31, sharpness goes too: touch, dribbling, finishing, jumping.
    if age >= 31 {
        let sharp = (age - 30) as f32;
        for a in [
            Attr::BallControl,
            Attr::Dribbling,
            Attr::Finishing,
            Attr::Heading,
            Attr::Tackling,
        ] {
            p.attributes
                .add(a, -rng.range_f32(0.6, 1.4) * sharp / 2.0 * care);
        }
    }
    if age == 30 {
        journal(s, "journal.ageing", &[], 1);
    }
}

// ---------------------------------------------------------------------------
// Position change
// ---------------------------------------------------------------------------

/// Positions close enough on the pitch for a conversion.
pub fn neighbours(a: Position, b: Position) -> bool {
    use Position::*;
    matches!(
        (a, b),
        (St, W) | (St, Am) | (W, Am) | (W, Fb) | (Am, Cm) | (Cm, Dm) | (Dm, Cb) | (Cb, Fb)
    ) || matches!(
        (b, a),
        (St, W) | (St, Am) | (W, Am) | (W, Fb) | (Am, Cm) | (Cm, Dm) | (Dm, Cb) | (Cb, Fb)
    )
}

/// A neighbour position may cost up to this much ability.
pub const NEIGHBOUR_TOLERANCE: f32 = 10.0;

pub fn position_options(s: &GameState) -> Vec<PositionOption> {
    let p = s.protagonist();
    let current = p.ability_at(p.position);
    Position::ALL
        .iter()
        .map(|pos| {
            let ability = (p.ability_at(*pos) * 10.0).round() / 10.0;
            PositionOption {
                position: *pos,
                ability,
                allowed: *pos != p.position
                    && (Some(*pos) == p.secondary_position
                        || ability >= current - POSITION_TOLERANCE
                        || (neighbours(p.position, *pos)
                            && ability >= current - NEIGHBOUR_TOLERANCE)),
            }
        })
        .collect()
}

pub fn change_position(s: &mut GameState, pos: Position) -> Result<(), String> {
    if !matches!(s.phase, Phase::Week | Phase::SeasonEnd) {
        return Err("the position changes from the hub or the season review".into());
    }
    let ok = position_options(s)
        .iter()
        .any(|o| o.position == pos && o.allowed);
    if !ok {
        return Err("this position does not suit the character".into());
    }
    let p = s.protagonist_mut();
    let old = p.position;
    p.secondary_position = Some(old);
    p.position = pos;
    p.state.coach_confidence = (p.state.coach_confidence - 4.0).max(0.0);
    let key = format!("position.{}", serde_key(&pos));
    journal(s, "journal.position_change", &[("position_key", key)], 2);
    Ok(())
}

fn serde_key<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Retirement
// ---------------------------------------------------------------------------

pub fn retirement_view(s: &GameState) -> RetirementView {
    let age = s.protagonist().age;
    RetirementView {
        can_retire: s.phase == Phase::SeasonEnd && age >= RETIREMENT_MIN_AGE,
        forced: s.phase == Phase::SeasonEnd && age >= RETIREMENT_MAX_AGE,
        min_age: RETIREMENT_MIN_AGE,
        max_age: RETIREMENT_MAX_AGE,
    }
}

pub fn retire(s: &mut GameState) -> Result<(), String> {
    if !retirement_view(s).can_retire {
        return Err("retirement is decided at a season review, from 30".into());
    }
    let season = s.date.season;
    let club = s.club_ref().name.clone();
    s.career.retired_season = Some(season);
    for o in s.offers.iter_mut() {
        if o.offer.status == OfferStatus::Open {
            o.offer.status = OfferStatus::Expired;
        }
    }
    s.career.sponsor_offers.clear();
    let age = s.protagonist().age.to_string();
    journal(s, "journal.retired", &[("club", club), ("age", age)], 3);
    s.protagonist_mut().retired = true;
    s.phase = Phase::Retired;
    Ok(())
}

// ---------------------------------------------------------------------------
// Biography and legacy
// ---------------------------------------------------------------------------

fn add(t: &mut SeasonStats, x: &SeasonStats) {
    t.appearances += x.appearances;
    t.goals += x.goals;
    t.assists += x.assists;
    t.minutes += x.minutes;
    t.rating_sum += x.rating_sum;
}

fn add_counting(t: &mut SeasonStats, x: &SeasonStats) {
    t.appearances += x.appearances;
    t.goals += x.goals;
    t.assists += x.assists;
    t.clean_sheets += x.clean_sheets;
    t.tackles += x.tackles;
    t.interceptions += x.interceptions;
    t.saves += x.saves;
}

/// Legacy score: production, longevity, international career and honours.
pub fn legacy_score(s: &GameState) -> f32 {
    let t = &s.career.career_totals;
    let i = &s.career.international_totals;
    let best_avg = s
        .career
        .season_history
        .iter()
        .filter(|r| r.stats.appearances >= 4)
        .map(|r| r.stats.avg_rating())
        .fold(0.0f32, f32::max);
    // Counting stats come with the number of matches: each season weighs by the
    // pace it was played at (stored in its record), so adding a long season
    // never discounts an earlier one. What the history does not hold yet (the
    // season in progress) uses the current competition's pace.
    let counting = |x: &SeasonStats| {
        let defensive = (x.tackles + x.interceptions) as f32 * 0.15
            + x.saves as f32 * 0.5
            + x.clean_sheets as f32 * 1.5;
        x.goals as f32 + x.assists as f32 * 0.6 + x.appearances as f32 * 0.15 + defensive
    };
    let mut counted = SeasonStats::default();
    let mut production = 0.0f32;
    for r in &s.career.season_history {
        production += counting(&r.stats) * r.match_pace;
        add_counting(&mut counted, &r.stats);
    }
    let rest = SeasonStats {
        appearances: t.appearances.saturating_sub(counted.appearances),
        goals: t.goals.saturating_sub(counted.goals),
        assists: t.assists.saturating_sub(counted.assists),
        clean_sheets: t.clean_sheets.saturating_sub(counted.clean_sheets),
        tackles: t.tackles.saturating_sub(counted.tackles),
        interceptions: t.interceptions.saturating_sub(counted.interceptions),
        saves: t.saves.saturating_sub(counted.saves),
        ..SeasonStats::default()
    };
    production += counting(&rest) * crate::calendar::match_pace(s.competition.weeks_in_season);
    let score = production
        + i.appearances as f32 * 1.5
        + i.goals as f32 * 2.0
        + s.career.honours.len() as f32 * 8.0
        + (best_avg - 6.5).max(0.0) * 20.0;
    (score * 10.0).round() / 10.0
}

pub fn biography(s: &GameState) -> Biography {
    let mut chapters: Vec<BioChapter> = Vec::new();
    // A moment told once: repeated identical lines (scouts watching again…) are skipped.
    let mut told: Vec<(String, BTreeMap<String, String>)> = Vec::new();
    let mut i = 0;
    let hist = &s.career.season_history;
    while i < hist.len() {
        let club = hist[i].club_name.clone();
        let start = i;
        while i < hist.len() && hist[i].club_name == club {
            i += 1;
        }
        let stint = &hist[start..i];
        let mut totals = SeasonStats::default();
        for r in stint {
            add(&mut totals, &r.stats);
        }
        let first = &stint[0];
        let last = &stint[stint.len() - 1];
        let mut lines = vec![line(
            "bio.stint",
            &[
                ("apps", totals.appearances.to_string()),
                ("goals", totals.goals.to_string()),
                ("assists", totals.assists.to_string()),
                ("competition_key", first.competition_key.clone()),
                // Youth league names show the age category (U14…).
                ("age", (first.age + 1).to_string()),
            ],
        )];
        let seasons: Vec<u16> = stint.iter().map(|r| r.season).collect();
        for j in s
            .career
            .journal
            .iter()
            .filter(|j| j.importance >= 3 && seasons.contains(&j.season))
        {
            let id = (j.key.clone(), j.params.clone());
            if told.contains(&id) {
                continue;
            }
            told.push(id);
            lines.push(BioLine {
                key: j.key.clone(),
                params: j.params.clone(),
            });
        }
        chapters.push(BioChapter {
            title: line(
                "bio.chapter",
                &[
                    ("club", club),
                    ("from", first.age.to_string()),
                    ("to", last.age.to_string()),
                ],
            ),
            lines,
        });
    }
    let best = hist
        .iter()
        .filter(|r| r.stats.appearances >= 4)
        .max_by(|a, b| {
            a.stats
                .goals
                .cmp(&b.stats.goals)
                .then(a.stats.avg_rating().total_cmp(&b.stats.avg_rating()))
                .then(b.season.cmp(&a.season))
        })
        .map(|r| {
            line(
                "bio.best_season",
                &[
                    ("season", r.season.to_string()),
                    ("club", r.club_name.clone()),
                    ("goals", r.stats.goals.to_string()),
                    ("apps", r.stats.appearances.to_string()),
                ],
            )
        });
    Biography {
        chapters,
        honours: s.career.honours.clone(),
        totals: s.career.career_totals.clone(),
        caps: s.career.international_totals.appearances,
        international_goals: s.career.international_totals.goals,
        best_season: best,
        legacy: legacy_score(s),
        retired_season: s.career.retired_season,
    }
}

/// Stable identifier of a career (creation input), for the Hall of Fame.
pub fn career_id(s: &GameState) -> String {
    let origin = serde_json::to_string(&s.origin).unwrap_or_default();
    format!("{:016x}", fnv1a(origin.as_bytes()))
}

pub fn hall_of_fame_entry(s: &GameState) -> Option<HallOfFameEntry> {
    let season = s.career.retired_season?;
    let p = s.protagonist();
    let mut clubs: Vec<String> = Vec::new();
    for r in &s.career.season_history {
        if clubs.last() != Some(&r.club_name) {
            clubs.push(r.club_name.clone());
        }
    }
    let t = &s.career.career_totals;
    Some(HallOfFameEntry {
        career_id: career_id(s),
        name: p.full_name(),
        nationality: p.nationality.clone(),
        position: p.position,
        retired_season: season,
        retired_age: p.age,
        seasons: s.career.season_history.len() as u16,
        clubs,
        appearances: t.appearances,
        goals: t.goals,
        assists: t.assists,
        caps: s.career.international_totals.appearances,
        honours: s.career.honours.len() as u32,
        legacy: legacy_score(s),
        recorded_at: String::new(),
    })
}
