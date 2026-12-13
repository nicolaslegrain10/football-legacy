//! FOO-56: season-by-season table, totals, records and career milestones.

use fl_domain::career::SeasonRecord;
use fl_domain::contracts::{Command, Phase};
use fl_domain::matchday::{MatchReport, PlayerLine};
use fl_domain::player::{Position, SeasonStats};
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::{career, career_table, Engine, GameState};

fn engine(seed: u32) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    e
}

fn st(e: &mut Engine) -> &mut GameState {
    e.state.as_mut().unwrap()
}

fn record(season: u16, club: &str, apps: u32, goals: u32, rating: f32) -> SeasonRecord {
    SeasonRecord {
        season,
        age: 15 + season as u8,
        club_name: club.into(),
        competition_key: "comp.test".into(),
        league_position: 3,
        stats: SeasonStats {
            appearances: apps,
            starts: apps / 2,
            goals,
            assists: goals / 2,
            rating_sum: rating * apps as f32,
            ..Default::default()
        },
        overall_end: 50.0,
        match_pace: 1.0,
    }
}

fn journal_count(s: &GameState, key: &str) -> usize {
    s.career.journal.iter().filter(|j| j.key == key).count()
}

#[test]
fn a_career_without_finished_season_has_an_empty_table() {
    let mut e = engine(11);
    let t = career_table::career_table(st(&mut e));
    assert!(t.rows.is_empty() && t.club_totals.is_empty());
    assert!(t.total.is_none() && t.best_season_goals.is_none());
    // The view carries the same table.
    assert!(e.view().unwrap().career_table.rows.is_empty());
}

#[test]
fn totals_per_club_and_overall_are_computed_by_the_engine() {
    let mut e = engine(11);
    let s = st(&mut e);
    s.career.season_history = vec![
        record(1, "Alpha", 20, 4, 6.0),
        record(2, "Beta", 10, 10, 7.0),
        record(3, "Alpha", 0, 0, 0.0),
        record(4, "Alpha", 30, 12, 7.0),
    ];
    let t = career_table::career_table(s);
    assert_eq!(t.rows.len(), 4);
    assert_eq!(t.rows[2].avg_rating, None, "RG4: no match, no rating");
    assert_eq!(t.club_totals.len(), 2);
    let alpha = &t.club_totals[0];
    assert_eq!(
        (alpha.club_name.as_str(), alpha.seasons, alpha.appearances),
        ("Alpha", 3, 50)
    );
    assert_eq!(alpha.goals, 16);
    // (20*6 + 30*7) / 50 = 6.6
    assert!((alpha.avg_rating.unwrap() - 6.6).abs() < 1e-4);
    let total = t.total.unwrap();
    assert_eq!((total.seasons, total.appearances, total.goals), (4, 60, 26));
    assert_eq!(
        total.goals,
        t.club_totals.iter().map(|c| c.goals).sum::<u32>()
    );
    let best = t.best_season_goals.unwrap();
    assert_eq!((best.season, best.goals), (4, 12));
    assert_eq!(t.best_season_rating.unwrap().season, 2);
}

#[test]
fn played_seasons_fill_the_table_one_row_each() {
    let mut e = engine(5);
    play_season(&mut e, 5, 5000);
    play_season(&mut e, 6, 5000);
    let v = e.view().unwrap();
    let finished = e.state.as_ref().unwrap().career.season_history.len();
    assert!(finished >= 1);
    assert_eq!(v.career_table.rows.len(), finished);
    let sum: u32 = v.career_table.rows.iter().map(|r| r.goals).sum();
    assert_eq!(v.career_table.total.unwrap().goals, sum);
}

#[test]
fn the_fiftieth_goal_creates_one_importance_3_entry_only_once() {
    let mut e = engine(11);
    let s = st(&mut e);
    career_table::goal_milestones(s, 48, 49);
    assert_eq!(journal_count(s, "journal.milestone.goals"), 0);
    career_table::goal_milestones(s, 49, 50);
    let entries: Vec<_> = s
        .career
        .journal
        .iter()
        .filter(|j| j.key == "journal.milestone.goals")
        .collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].importance, 3);
    assert_eq!(entries[0].params["count"], "50");
    career_table::goal_milestones(s, 50, 51);
    assert_eq!(journal_count(s, "journal.milestone.goals"), 1);
    // A hat-trick crossing two thresholds writes both.
    career_table::goal_milestones(s, 98, 101);
    assert_eq!(journal_count(s, "journal.milestone.goals"), 2);
}

#[test]
fn matches_and_caps_have_their_own_thresholds() {
    let mut e = engine(11);
    let s = st(&mut e);
    career_table::app_milestones(s, 199, 200);
    career_table::cap_milestones(s, 9, 10);
    career_table::cap_milestones(s, 10, 11);
    assert_eq!(journal_count(s, "journal.milestone.apps"), 1);
    assert_eq!(journal_count(s, "journal.milestone.caps"), 1);
}

#[test]
fn a_real_report_with_the_49th_goal_triggers_the_milestone_and_the_records() {
    let mut e = engine(11);
    let s = st(&mut e);
    s.career.career_totals.goals = 49;
    let me = s.career.player;
    let club = s.club;
    let fixture = s
        .competition
        .fixtures
        .iter()
        .find(|f| f.home == club || f.away == club)
        .cloned()
        .expect("a fixture to play");
    s.date.week = fixture.week;
    let line = PlayerLine {
        player: me,
        minutes: 90,
        goals: 2,
        assists: 1,
        rating: 8.4,
        started: true,
        ..Default::default()
    };
    let report = MatchReport {
        fixture: fixture.id,
        week: fixture.week,
        home: fixture.home,
        away: fixture.away,
        home_goals: 2,
        away_goals: 0,
        events: vec![],
        home_stats: Default::default(),
        away_stats: Default::default(),
        lines: vec![line],
        man_of_the_match: Some(me),
        interventions: vec![],
    };
    career::apply_report(s, &report, true);
    assert_eq!(journal_count(s, "journal.milestone.goals"), 1);
    let rec = &s.career.match_records;
    assert_eq!(rec.most_goals.as_ref().unwrap().value, 2.0);
    assert_eq!(rec.most_assists.as_ref().unwrap().value, 1.0);
    assert!((rec.best_rating.as_ref().unwrap().value - 8.4).abs() < 1e-4);
    // The report view mentions the milestone.
    s.last_report = Some(report);
    s.phase = Phase::PostMatch;
    let v = e.view().unwrap();
    assert_eq!(v.report_milestones.len(), 1);
    assert_eq!(v.report_milestones[0].params["count"], "50");
}

#[test]
fn a_tournament_that_brings_the_tenth_cap_creates_the_milestone() {
    let mut input = default_input(3, Position::St);
    input.nationality = "CAN".into();
    let mut e = Engine::new();
    e.apply(&Command::NewCareer { input }).unwrap();
    let s = st(&mut e);
    s.narrative.active = None;
    let p = s.protagonist_mut();
    p.age = 24;
    p.attributes = fl_domain::Attributes::uniform(85.0);
    s.career.international_totals.appearances = 9;
    s.date.season = 2;
    fl_simulation::international::season_tournaments(s);
    let caps = s.career.international_totals.appearances;
    assert!(caps >= 10, "the tournament adds caps: {caps}");
    assert_eq!(journal_count(s, "journal.milestone.caps"), 1);
    // The threshold is not written twice.
    fl_simulation::international::season_tournaments(s);
    assert_eq!(journal_count(s, "journal.milestone.caps"), 1);
}

#[test]
fn a_save_without_match_records_still_loads() {
    let mut e = engine(3);
    let mut json = serde_json::to_value(st(&mut e)).unwrap();
    json["career"]
        .as_object_mut()
        .unwrap()
        .remove("match_records");
    let s: GameState = serde_json::from_value(json).unwrap();
    assert!(s.career.match_records.most_goals.is_none());
    assert!(s.career.match_records.best_rating.is_none());
    let e2 = Engine::from_state(s);
    assert!(e2.view().unwrap().career_table.rows.is_empty());
}

#[test]
fn the_row_carries_the_age_class_of_a_youth_competition_label() {
    let mut e = engine(11);
    let s = st(&mut e);
    s.career.season_history = vec![record(1, "Alpha", 20, 4, 6.0)];
    let t = career_table::career_table(s);
    assert_eq!(t.rows[0].competition_age, t.rows[0].age + 1);
}
