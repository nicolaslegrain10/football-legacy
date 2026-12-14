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
    // 2-5 with a goal: heavy_defeat and after_goal are both eligible.
    for seed in 0..60u32 {
        let mut e = engine(4);
        let s = st(&mut e);
        s.seed = seed as u64;
        play(s, 2, 5, 1, true);
        s.narrative
            .last_variant
            .insert("press_conference".into(), "heavy_defeat".into());
        let v = fire(s, "press_conference");
        assert!(
            !v.text_key.contains("heavy_defeat"),
            "seed {seed}: {}",
            v.text_key
        );
        // The variant just drawn is remembered for the next time.
        assert_eq!(s.narrative.last_variant["press_conference"], "after_goal");
    }
}

#[test]
fn a_narrow_defeat_text_never_follows_a_heavy_defeat_and_vice_versa() {
    for id in ["press_conference", "rival_after_meeting"] {
        for (goals_against, forbidden) in [(4u8, "narrow_defeat"), (1, "heavy_defeat")] {
            for seed in 0..60u32 {
                let mut e = engine(8);
                let s = st(&mut e);
                s.seed = seed as u64;
                s.career.set_flag("rival_met");
                play(s, 0, goals_against, 0, true);
                // Whatever was drawn last, the other text must stay out.
                s.narrative.last_variant.clear();
                let v = fire(s, id);
                assert!(
                    !v.text_key.contains(forbidden),
                    "{id} 0-{goals_against} seed {seed}: {}",
                    v.text_key
                );
            }
        }
    }
}

fn veteran_texts(age: u8, gf: u8, ga: u8) -> Vec<String> {
    (0..60u32)
        .map(|seed| {
            let mut e = engine(9);
            let s = st(&mut e);
            s.seed = seed as u64;
            s.protagonist_mut().age = age;
            play(s, gf, ga, 0, true);
            fire(s, "veteran_leadership").text_key
        })
        .collect()
}

#[test]
fn the_veterans_defeat_text_needs_a_real_defeat_not_a_draw() {
    const DEFEAT: &str = "events.veteran_leadership.variants.after_defeat.text";
    assert!(
        veteran_texts(32, 1, 1).iter().all(|k| k != DEFEAT),
        "after a draw"
    );
    assert!(
        veteran_texts(32, 0, 1).iter().any(|k| k == DEFEAT),
        "after a defeat"
    );
}

#[test]
fn the_goalless_run_text_is_for_attacking_positions_only() {
    const RUN: &str = "events.press_conference.variants.goalless_run.text";
    let texts = |position: Position| -> Vec<String> {
        (0..60u32)
            .map(|seed| {
                let mut e = engine(10);
                let s = st(&mut e);
                s.seed = seed as u64;
                let me = s.protagonist_mut();
                me.position = position;
                me.season.goals = 0;
                me.season.appearances = 8;
                // A clean-sheet win without a goal of his own.
                play(s, 1, 0, 0, true);
                fire(s, "press_conference").text_key
            })
            .collect()
    };
    assert!(texts(Position::Gk).iter().all(|k| k != RUN), "goalkeeper");
    assert!(texts(Position::Cb).iter().all(|k| k != RUN), "centre-back");
    assert!(texts(Position::St).iter().any(|k| k == RUN), "striker");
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
    // 1-4 with a goal: heavy_defeat (own choices) or after_goal (base choices).
    play(s, 1, 4, 1, true);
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

/// Mean effect of a set of choices, per affected statistic.
fn mean_effects(choices: &[narrative::ChoiceDef]) -> std::collections::BTreeMap<String, f32> {
    use narrative::Effect;
    let mut sums = std::collections::BTreeMap::<String, f32>::new();
    for c in choices {
        for e in &c.effects {
            let (key, delta) = match e {
                Effect::Stat { stat, delta } => (format!("stat:{stat:?}"), *delta),
                Effect::Attr { attr, delta } => (format!("attr:{attr:?}"), *delta),
                Effect::Relationship {
                    character,
                    affinity,
                    ..
                } => (format!("affinity:{character}"), *affinity),
                _ => continue,
            };
            *sums.entry(key).or_default() += delta;
        }
    }
    let n = choices.len() as f32;
    sums.into_iter().map(|(k, v)| (k, v / n)).collect()
}

fn op_holds(op: Op, a: f32, b: f32) -> bool {
    match op {
        Op::Lt => a < b,
        Op::Le => a <= b,
        Op::Gt => a > b,
        Op::Ge => a >= b,
        Op::Eq => (a - b).abs() < 1e-4,
    }
}

/// Whether a condition on the last match holds for a match won/lost by `gd`
/// goals. Conditions on anything else are ignored (treated as satisfied).
fn last_match_holds(c: &Condition, gd: i32) -> bool {
    match c {
        Condition::LastMatch { metric, op, value } => match metric {
            LastMatchMetric::Won => op_holds(*op, (gd > 0) as u8 as f32, *value),
            LastMatchMetric::GoalDifference => op_holds(*op, gd as f32, *value),
            _ => true,
        },
        _ => true,
    }
}

/// The base choices actually offered in the context of a variant: those whose
/// conditions hold in every match result the variant itself can be drawn for.
fn base_choices_offered_with(
    base: &[narrative::ChoiceDef],
    variant: &narrative::VariantDef,
) -> Vec<narrative::ChoiceDef> {
    let scenarios: Vec<i32> = (-8..=8)
        .filter(|gd| variant.conditions.iter().all(|c| last_match_holds(c, *gd)))
        .collect();
    base.iter()
        .filter(|ch| {
            scenarios
                .iter()
                .all(|gd| ch.conditions.iter().all(|c| last_match_holds(c, *gd)))
        })
        .cloned()
        .collect()
}

/// Maximum gap between the mean effect of a variant's own choices and that
/// of the base choices, per statistic.
const VARIANT_MEAN_TOLERANCE: f32 = 2.0;

#[test]
fn own_choices_of_a_variant_stay_equivalent_on_average_to_the_base_choices() {
    let data = fl_simulation::data::GameData::embedded();
    let mut checked = 0;
    for ev in &data.events {
        for v in ev.variants.iter().filter(|v| !v.choices.is_empty()) {
            checked += 1;
            // Compare with the base choices really offered in the same context.
            let base = mean_effects(&base_choices_offered_with(&ev.choices, v));
            let own = mean_effects(&v.choices);
            let keys: std::collections::BTreeSet<&String> = base.keys().chain(own.keys()).collect();
            for k in keys {
                let (b, o) = (
                    base.get(k).copied().unwrap_or(0.0),
                    own.get(k).copied().unwrap_or(0.0),
                );
                assert!(
                    (b - o).abs() <= VARIANT_MEAN_TOLERANCE,
                    "{}.{}: mean {k} is {o:+.2} against {b:+.2} in the base choices",
                    ev.id,
                    v.id
                );
                assert!(
                    b.abs() < 1.0 || o.abs() < 1.0 || b.signum() == o.signum(),
                    "{}.{}: mean {k} flips sign ({o:+.2} against {b:+.2})",
                    ev.id,
                    v.id
                );
            }
        }
    }
    assert!(checked >= 4, "only {checked} variants with own choices");
}

#[test]
fn each_own_choice_of_a_variant_does_what_its_text_says() {
    use narrative::Effect;
    let data = fl_simulation::data::GameData::embedded();
    let choice = |event: &str, variant: &str, id: &str| {
        let ev = data.events.iter().find(|e| e.id == event).unwrap();
        let v = ev.variants.iter().find(|v| v.id == variant).unwrap();
        v.choices.iter().find(|c| c.id == id).unwrap().clone()
    };
    let stat = |c: &narrative::ChoiceDef, key: &str| -> f32 {
        c.effects
            .iter()
            .filter_map(|e| match e {
                Effect::Stat { stat, delta } if format!("{stat:?}") == key => Some(*delta),
                _ => None,
            })
            .sum()
    };
    let affinity = |c: &narrative::ChoiceDef| -> f32 {
        c.effects
            .iter()
            .filter_map(|e| match e {
                Effect::Relationship { affinity, .. } => Some(*affinity),
                _ => None,
            })
            .sum()
    };
    // Rallying the group never costs cohesion.
    let rally = choice("press_conference", "heavy_defeat", "stay_positive");
    assert!(stat(&rally, "Cohesion") > 0.0, "stay_positive");
    // The outcome says the coach read it: coach confidence is touched.
    let ask = choice("press_conference", "benched", "ask_minutes");
    assert!(stat(&ask, "CoachConfidence") < 0.0, "ask_minutes");
    // A promised rematch is motivation, and milder than outright teasing.
    let tease = data
        .events
        .iter()
        .find(|e| e.id == "rival_after_meeting")
        .unwrap()
        .choices
        .iter()
        .find(|c| c.id == "tease")
        .unwrap()
        .clone();
    for (variant, id) in [
        ("heavy_defeat", "promise_rematch"),
        ("narrow_defeat", "promise_rematch"),
        ("draw", "next_time"),
    ] {
        let c = choice("rival_after_meeting", variant, id);
        assert!(stat(&c, "Motivation") > 0.0, "{id}: motivation");
        assert!(affinity(&c) > affinity(&tease), "{id}: milder than tease");
    }
}
