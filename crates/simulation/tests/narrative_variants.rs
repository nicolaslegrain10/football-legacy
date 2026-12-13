//! FOO-52: contextual variants of the recurring events.

use fl_domain::contracts::{Command, EventView};
use fl_domain::matchday::{MatchReport, PlayerLine, Side};
use fl_domain::player::Position;
use fl_simulation::autoplay::default_input;
use fl_simulation::narrative::{self, Condition, LastMatchMetric, NarrativeState, Op};
use fl_simulation::{Engine, GameState};

fn engine(seed: u32) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    e.state.as_mut().unwrap().narrative.active = None;
    e
}

fn st(e: &mut Engine) -> &mut GameState {
    e.state.as_mut().unwrap()
}

/// The protagonist's team (home) scored `gf` against `ga`; he scored `goals`.
fn play(s: &mut GameState, gf: u8, ga: u8, goals: u8, started: bool) {
    let me = s.career.player;
    let line = PlayerLine {
        player: me,
        side: Some(Side::Home),
        started,
        minutes: if started { 90 } else { 0 },
        goals,
        rating: 6.5,
        ..Default::default()
    };
    s.last_report = Some(MatchReport {
        fixture: Default::default(),
        week: s.date.week,
        home: s.club,
        away: s.club,
        home_goals: gf,
        away_goals: ga,
        events: vec![],
        home_stats: Default::default(),
        away_stats: Default::default(),
        lines: if started || goals > 0 {
            vec![line]
        } else {
            vec![]
        },
        man_of_the_match: None,
        interventions: vec![],
    });
}

fn fire(s: &mut GameState, id: &str) -> EventView {
    s.narrative.active = None;
    assert!(narrative::trigger(s, id), "{id} could not fire");
    narrative::view(s).expect("an active event")
}

const BASE_PRESS: &str = "events.press_conference.text";

#[test]
fn a_drawn_match_where_i_scored_gives_the_after_a_goal_press_conference() {
    let mut e = engine(1);
    let s = st(&mut e);
    play(s, 1, 1, 1, true);
    let v = fire(s, "press_conference");
    assert_eq!(
        v.text_key,
        "events.press_conference.variants.after_goal.text"
    );
    assert_ne!(v.text_key, BASE_PRESS);
}

#[test]
fn after_a_defeat_the_rival_does_not_offer_the_score_reminder() {
    for goals_against in [1u8, 4] {
        let mut e = engine(2);
        let s = st(&mut e);
        s.career.set_flag("rival_met");
        play(s, 0, goals_against, 0, true);
        let v = fire(s, "rival_after_meeting");
        let ids: Vec<&str> = v.choices.iter().map(|c| c.id.as_str()).collect();
        assert!(!ids.contains(&"tease"), "{ids:?}");
        assert!(ids.contains(&"promise_rematch"), "{ids:?}");
        // The defeat choice resolves and clears the meeting.
        narrative::resolve(s, "promise_rematch").unwrap();
        assert!(!s.career.has_flag("rival_met"));
        assert_eq!(
            s.narrative.last_outcome.as_ref().unwrap().choice_id,
            "promise_rematch"
        );
    }
}

#[test]
fn after_a_win_the_rival_keeps_the_base_choices_including_the_score_reminder() {
    let mut e = engine(3);
    let s = st(&mut e);
    s.career.set_flag("rival_met");
    play(s, 2, 0, 0, true);
    let v = fire(s, "rival_after_meeting");
    assert!(v.text_key.contains("variants."), "{}", v.text_key);
    let tease = v.choices.iter().find(|c| c.id == "tease").expect("kept");
    assert!(tease.available);
}

#[test]
fn a_choice_that_assumes_a_win_requires_one() {
    let data = fl_simulation::data::GameData::embedded();
    for ev in &data.events {
        let all = ev
            .choices
            .iter()
            .chain(ev.variants.iter().flat_map(|v| v.choices.iter()));
        for c in all.filter(|c| c.id == "tease") {
            assert!(
                c.conditions.iter().any(|k| matches!(
                    k,
                    Condition::LastMatch { metric: LastMatchMetric::Won, op: Op::Eq, value }
                        if *value == 1.0
                )),
                "{}: '{}' lacks last_match won",
                ev.id,
                c.id
            );
        }
    }
}

#[test]
fn the_last_variant_is_not_drawn_again_when_another_is_eligible() {
    // Heavy defeat 0-4: heavy_defeat and narrow_defeat are both eligible.
    for seed in 0..60u32 {
        let mut e = engine(4);
        let s = st(&mut e);
        s.seed = seed as u64;
        play(s, 0, 4, 0, true);
        s.narrative
            .last_variant
            .insert("press_conference".into(), "heavy_defeat".into());
        let v = fire(s, "press_conference");
        assert!(
            !v.text_key.contains("heavy_defeat"),
            "seed {seed}: {}",
            v.text_key
        );
        // The draw is remembered for the next time.
        assert_eq!(
            s.narrative.last_variant["press_conference"],
            "narrow_defeat"
        );
    }
}

#[test]
fn the_last_variant_is_kept_when_it_is_the_only_eligible_one() {
    let mut e = engine(5);
    let s = st(&mut e);
    // Not in the squad, goalless 1-1: only "benched" fits.
    play(s, 1, 1, 0, false);
    s.narrative
        .last_variant
        .insert("press_conference".into(), "benched".into());
    let v = fire(s, "press_conference");
    assert!(v.text_key.contains("benched"), "{}", v.text_key);
}

#[test]
fn without_any_eligible_variant_the_base_version_shows() {
    let mut e = engine(6);
    let s = st(&mut e);
    s.last_report = None;
    let v = fire(s, "press_conference");
    assert_eq!(v.text_key, BASE_PRESS);
    assert_eq!(v.choices.len(), 3);
    assert!(s.narrative.active.as_ref().unwrap().variant.is_none());
    assert!(!s.narrative.last_variant.contains_key("press_conference"));
    narrative::resolve(s, "team_first").unwrap();
}

#[test]
fn variant_choices_replace_the_base_choices_only_when_declared() {
    let mut e = engine(7);
    let s = st(&mut e);
    play(s, 0, 4, 0, true);
    let mut seen_own = false;
    let mut seen_base = false;
    for seed in 0..60u32 {
        s.seed = seed as u64;
        s.narrative.last_variant.clear();
        let v = fire(s, "press_conference");
        let ids: Vec<&str> = v.choices.iter().map(|c| c.id.as_str()).collect();
        if v.text_key.contains("heavy_defeat") {
            assert!(ids.contains(&"take_blame") && !ids.contains(&"ambition"));
            seen_own = true;
        } else {
            assert!(ids.contains(&"ambition"), "{}: {ids:?}", v.text_key);
            seen_base = true;
        }
    }
    assert!(seen_own && seen_base);
}

#[test]
fn every_variant_key_exists_in_both_languages() {
    let fr: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("../../../game-data/localization/fr.json")).unwrap();
    let en: std::collections::BTreeMap<String, String> =
        serde_json::from_str(include_str!("../../../game-data/localization/en.json")).unwrap();
    let data = fl_simulation::data::GameData::embedded();
    let placeholders = |t: &str| {
        let mut v: Vec<String> = t
            .split('{')
            .skip(1)
            .filter_map(|x| x.split('}').next().map(str::to_string))
            .collect();
        v.sort();
        v
    };
    for ev in &data.events {
        for k in ev.localisation_keys() {
            let (f, n) = (fr.get(&k), en.get(&k));
            assert!(f.is_some() && n.is_some(), "{}: {k}", ev.id);
            assert_eq!(
                placeholders(f.unwrap()),
                placeholders(n.unwrap()),
                "placeholders of {k}"
            );
        }
    }
}

#[test]
fn the_three_recurring_events_have_enough_variants() {
    let data = fl_simulation::data::GameData::embedded();
    let n = |id: &str| {
        data.events
            .iter()
            .find(|e| e.id == id)
            .unwrap()
            .variants
            .len()
    };
    assert!(n("press_conference") >= 5);
    assert!(n("rival_after_meeting") >= 3);
    assert!(n("fatigue_warning") >= 3);
}

#[test]
fn old_saves_without_variant_fields_still_load() {
    let old = r#"{"active":{"id":"press_conference","bindings":{}},"scheduled":[],
        "counts":{},"last_seen":{},"last_category":{},"last_outcome":null}"#;
    let n: NarrativeState = serde_json::from_str(old).unwrap();
    assert!(n.active.unwrap().variant.is_none());
    assert!(n.last_variant.is_empty() && n.text_counts.is_empty());
}
