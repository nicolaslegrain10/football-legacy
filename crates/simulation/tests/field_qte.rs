//! Field-player gesture QTEs (FOO-7): dribble, pass and control.
//! The UI sends raw measurements; these tests pin how the engine reads them.

use fl_domain::contracts::Command;
use fl_domain::matchday::*;
use fl_domain::player::{Foot, Position};
use fl_simulation::autoplay::default_input;
use fl_simulation::data::GameData;
use fl_simulation::intervention::{self, measure, quality};
use fl_simulation::match_engine::MatchSession;
use fl_simulation::state::GameState;
use fl_simulation::Engine;

fn state(seed: u32) -> GameState {
    let mut input = default_input(seed, Position::St);
    input.settings.auto_qte = false;
    let mut e = Engine::new();
    e.apply(&Command::NewCareer { input }).unwrap();
    let mut s = e.state.unwrap();
    let me = s.career.player;
    let p = s.players.get_mut(&me).unwrap();
    p.state.form = 95.0;
    p.state.coach_confidence = 95.0;
    s
}

/// A fresh session: same seed, same random stream.
fn fresh_session(s: &GameState, seed: u64) -> MatchSession {
    let f = s
        .competition
        .fixtures
        .iter()
        .find(|f| f.home == s.club || f.away == s.club)
        .unwrap()
        .clone();
    let home = s.club_by_id(f.home).clone();
    let away = s.club_by_id(f.away).clone();
    MatchSession::new(
        seed,
        &f,
        &home,
        &away,
        &s.players,
        Some(s.career.player),
        &s.career.settings,
        35,
    )
}

/// Opens `situation` for the protagonist in a fresh session and chooses
/// `action`. Returns `None` when the character is not on the pitch.
fn session_with(
    s: &GameState,
    seed: u64,
    situation: SituationKind,
    action: ActionKind,
) -> Option<MatchSession> {
    let data = GameData::embedded();
    let mut m = fresh_session(s, seed);
    if !m.protagonist_on_pitch() {
        return None;
    }
    let side = m.protagonist_side.unwrap();
    m.open_intervention(situation, side, &s.players, None, &data.balancing);
    let pending = m.pending.as_ref().unwrap();
    if !pending.fitness.iter().any(|(a, _)| *a == action) {
        return None;
    }
    assert!(intervention::choose(&mut m, action, &s.players).unwrap());
    Some(m)
}

fn spec_of(m: &MatchSession) -> QteSpec {
    m.pending.as_ref().unwrap().view.qte.clone().unwrap()
}

fn base_spec(kind: QteKind, cue: GestureCue) -> QteSpec {
    QteSpec {
        kind,
        difficulty: 0.4,
        window_ms: 100,
        duration_ms: 2500,
        sequence: vec![],
        target_power: 0.65,
        drift: 0.2,
        untimed: false,
        charge_ms: 0,
        cue: Some(cue),
        defence: None,
    }
}

fn dribble_spec(weak_side: i8) -> QteSpec {
    QteSpec {
        window_ms: 350,
        ..base_spec(
            QteKind::Dribble,
            GestureCue::Dribble {
                defender_side: 1,
                commit_ms: 900,
                weak_side,
            },
        )
    }
}

fn pass_spec(weak_foot: bool) -> QteSpec {
    base_spec(
        QteKind::Pass,
        GestureCue::Pass {
            mate_from: 0.1,
            mate_speed: 0.2,
            interceptor: 0.5,
            interceptor_reach: 0.1,
            weak_foot,
            tolerance: intervention::pass_tolerance(100, weak_foot),
            through_power: intervention::PASS_THROUGH_POWER,
            charge_ms: intervention::PASS_CHARGE_MS,
            flight_fast_ms: 400,
            flight_slow_ms: 1100,
        },
    )
}

fn control_spec(pressure_side: i8, weak_foot: bool) -> QteSpec {
    QteSpec {
        window_ms: 150,
        ..base_spec(
            QteKind::Control,
            GestureCue::Control {
                ball_height: 0.6,
                ball_pace: 0.7,
                arrival_ms: 1200,
                pressure_side,
                weak_foot,
                cushion_full_ms: intervention::CUSHION_FULL_MS,
            },
        )
    }
}

fn q(spec: &QteSpec, input: QteInput) -> f32 {
    quality(spec, &input).unwrap()
}

#[test]
fn three_distinct_families_replace_arbitrary_sequences() {
    assert_eq!(
        intervention::qte_for(ActionKind::Dribble),
        Some(QteKind::Dribble)
    );
    assert_eq!(
        intervention::qte_for(ActionKind::ThroughBall),
        Some(QteKind::Pass)
    );
    assert_eq!(
        intervention::qte_for(ActionKind::KeepBall),
        Some(QteKind::Control)
    );
    let s = state(5);
    let cases = [
        (
            SituationKind::Counterattack,
            ActionKind::Dribble,
            QteKind::Dribble,
        ),
        (
            SituationKind::EdgeOfBox,
            ActionKind::ThroughBall,
            QteKind::Pass,
        ),
        (
            SituationKind::EdgeOfBox,
            ActionKind::KeepBall,
            QteKind::Control,
        ),
    ];
    for (situation, action, kind) in cases {
        let m = (0..20)
            .find_map(|i| session_with(&s, i, situation, action))
            .expect("protagonist on the pitch");
        let spec = spec_of(&m);
        assert_eq!(spec.kind, kind);
        let cue_kind_ok = matches!(
            (&spec.cue, kind),
            (Some(GestureCue::Dribble { .. }), QteKind::Dribble)
                | (Some(GestureCue::Pass { .. }), QteKind::Pass)
                | (Some(GestureCue::Control { .. }), QteKind::Control)
        );
        assert!(cue_kind_ok, "{kind:?} carries {:?}", spec.cue);
    }
}

#[test]
fn cues_are_deterministic_for_a_seed() {
    let s = state(5);
    for action in [
        ActionKind::Dribble,
        ActionKind::ThroughBall,
        ActionKind::KeepBall,
    ] {
        let a = (0..20)
            .find_map(|i| session_with(&s, i, SituationKind::EdgeOfBox, action).map(|m| (i, m)))
            .unwrap();
        let b = session_with(&s, a.0, SituationKind::EdgeOfBox, action).unwrap();
        assert_eq!(spec_of(&a.1), spec_of(&b));
    }
}

#[test]
fn dribble_reads_the_defender() {
    let spec = dribble_spec(0);
    let escape = |reaction_ms| {
        q(
            &spec,
            QteInput::Dribble {
                side: -1,
                reaction_ms,
            },
        )
    };
    // Quick escape on the other side beats a late one, which beats a guess.
    assert!(escape(150) >= 0.9);
    assert!(escape(150) > escape(700));
    assert!(escape(700) > escape(-300));
    assert!(escape(-300) >= 0.2, "a guess is risky, not hopeless");
    // Into the defender, or no move: the defender takes the ball.
    for side in [1, 0] {
        let m = measure(
            &spec,
            &QteInput::Dribble {
                side,
                reaction_ms: 150,
            },
        )
        .unwrap();
        assert!(m.forced_failure);
        assert!(m.quality < 0.1);
    }
    // Escaping on the weaker foot costs a little.
    let weak = dribble_spec(-1);
    assert!(
        q(
            &weak,
            QteInput::Dribble {
                side: -1,
                reaction_ms: 150
            }
        ) < escape(150)
    );
}

#[test]
fn pass_leads_a_moving_target_and_avoids_the_interceptor() {
    let spec = pass_spec(false);
    let power = spec.target_power;
    let release_ms = 1200;
    let arrival = (release_ms as f32 + intervention::pass_travel_ms(power)) / 1000.0;
    let lead = intervention::mate_position(0.1, 0.2, arrival * 1000.0);
    let now = intervention::mate_position(0.1, 0.2, release_ms as f32);
    let pass = |aim: f32, power: f32| {
        measure(
            &spec,
            &QteInput::Pass {
                aim,
                power,
                release_ms,
            },
        )
        .unwrap()
    };
    let led = pass(lead, power);
    assert!(led.quality >= 0.9, "{led:?}");
    // Aiming at where the teammate is now leaves the ball behind him.
    assert!(pass(now, power).quality < led.quality);
    // Dosage: the same gap over and under the ideal pace costs differently,
    // because an over-hit ball runs on towards the keeper (x0.85 on the
    // dosage part, weighted 0.4). Aim is recomputed per pace so that only
    // the dosage differs.
    let aimed = |power: f32| {
        let t = (release_ms as f32 + intervention::pass_travel_ms(power)) / 1000.0;
        pass(0.1 + 0.2 * t, power).quality
    };
    let gap = 0.15; // beyond the 0.1 tolerance of this spec
    let (over, under) = (aimed(power + gap), aimed(power - gap));
    let curve = 0.85 - (gap - 0.1) * 3.0;
    assert!(under < led.quality && over < under);
    assert!(
        ((under - over) - 0.4 * 0.15 * curve).abs() < 0.005,
        "over-hit penalty missing: under {under} over {over}"
    );
    // A soft ball into the interceptor's reach is cut out; a driven one goes through.
    assert!(pass(0.52, 0.5).forced_failure);
    assert!(!pass(0.52, intervention::PASS_THROUGH_POWER + 0.05).forced_failure);
    // The weaker foot narrows the tolerance.
    let weak = pass_spec(true);
    let off = lead + 0.09;
    let qw = quality(
        &weak,
        &QteInput::Pass {
            aim: off,
            power,
            release_ms,
        },
    )
    .unwrap();
    assert!(qw < pass(off, power).quality);
}

#[test]
fn control_cushions_the_trajectory_and_turns_away_from_pressure() {
    let spec = control_spec(-1, false);
    let ideal = intervention::ideal_cushion(0.6, 0.7);
    let ctl = |error_ms, cushion, turn| {
        q(
            &spec,
            QteInput::Control {
                error_ms,
                cushion,
                turn,
            },
        )
    };
    let best = ctl(0, ideal, 1);
    assert!(best >= 0.9);
    // A stiff touch on a hard, dropping ball bounces away.
    assert!(ctl(0, 0.0, 1) < best - 0.2);
    // Mistimed touch.
    assert!(ctl(600, ideal, 1) < best - 0.2);
    // Turning into the presser is worse than shielding, which is worse than turning away.
    assert!(ctl(0, ideal, -1) < ctl(0, ideal, 0));
    assert!(ctl(0, ideal, 0) < best);
    // The ideal cushion follows the trajectory.
    assert!(intervention::ideal_cushion(1.0, 0.9) > intervention::ideal_cushion(0.0, 0.2));
    // Weaker foot narrows the tolerance.
    let weak = control_spec(-1, true);
    let input = QteInput::Control {
        error_ms: 140,
        cushion: ideal + 0.15,
        turn: 1,
    };
    assert!(quality(&weak, &input).unwrap() < quality(&spec, &input).unwrap());
}

#[test]
fn invalid_measurements_are_rejected() {
    let d = dribble_spec(0);
    assert!(quality(
        &d,
        &QteInput::Dribble {
            side: 3,
            reaction_ms: 0
        }
    )
    .is_err());
    assert!(quality(&d, &QteInput::Power { power: 0.5 }).is_err());
    let p = pass_spec(false);
    for (aim, power) in [(f32::NAN, 0.5), (0.5, f32::INFINITY)] {
        assert!(quality(
            &p,
            &QteInput::Pass {
                aim,
                power,
                release_ms: 0
            }
        )
        .is_err());
    }
    let c = control_spec(0, false);
    assert!(quality(
        &c,
        &QteInput::Control {
            error_ms: 0,
            cushion: f32::NAN,
            turn: 0
        }
    )
    .is_err());
    assert!(quality(
        &c,
        &QteInput::Control {
            error_ms: 0,
            cushion: 0.5,
            turn: -4
        }
    )
    .is_err());
    // A gesture spec without its cue is refused rather than guessed.
    let no_cue = QteSpec { cue: None, ..c };
    assert!(quality(
        &no_cue,
        &QteInput::Control {
            error_ms: 0,
            cushion: 0.5,
            turn: 0
        }
    )
    .is_err());
}

#[test]
fn forced_failures_resolve_as_lost_balls() {
    let s = state(5);
    let mut dribbles = 0;
    let mut passes = 0;
    for i in 0..40u64 {
        if let Some(mut m) = session_with(&s, i, SituationKind::Counterattack, ActionKind::Dribble)
        {
            let Some(GestureCue::Dribble { defender_side, .. }) = spec_of(&m).cue else {
                panic!("dribble cue");
            };
            let input = QteInput::Dribble {
                side: defender_side,
                reaction_ms: 100,
            };
            intervention::submit(&mut m, &input, &s.players).unwrap();
            assert_eq!(m.last_result.unwrap().outcome, OutcomeKind::LostBall);
            dribbles += 1;
        }
        if let Some(mut m) =
            session_with(&s, i, SituationKind::Counterattack, ActionKind::ThroughBall)
        {
            let Some(GestureCue::Pass { interceptor, .. }) = spec_of(&m).cue else {
                panic!("pass cue");
            };
            let opp = m.protagonist_side.unwrap().other();
            let opponent = m.pending.as_ref().unwrap().view.opponent;
            assert!(opponent.is_some(), "the view names the opponent");
            let before = m.sides[opp.idx()].stats.interceptions;
            let input = QteInput::Pass {
                aim: interceptor,
                power: 0.3,
                release_ms: 500,
            };
            intervention::submit(&mut m, &input, &s.players).unwrap();
            assert_eq!(m.last_result.unwrap().outcome, OutcomeKind::LostBall);
            assert_eq!(m.sides[opp.idx()].stats.interceptions, before + 1);
            // The statistic comes from a simulated event.
            let ev = m
                .events
                .iter()
                .rev()
                .find(|e| e.kind == MatchEventKind::Interception)
                .expect("an Interception event");
            assert_eq!(ev.side, opp);
            assert_eq!(ev.player, opponent, "seed {i}");
            assert_eq!(ev.secondary, m.protagonist);
            passes += 1;
        }
    }
    assert!(
        dribbles > 10 && passes > 10,
        "{dribbles} / {passes} samples"
    );
}

/// Execution matters but never guarantees: a perfectly read dribble wins
/// more often than a late one, and still fails sometimes.
#[test]
fn dribble_execution_matters_without_guarantee() {
    let s = state(3);
    let (mut good_ok, mut good_n, mut late_ok, mut late_n) = (0, 0, 0, 0);
    for i in 0..400u64 {
        let Some(mut m) = session_with(&s, i, SituationKind::EdgeOfBox, ActionKind::Dribble) else {
            continue;
        };
        let Some(GestureCue::Dribble { defender_side, .. }) = spec_of(&m).cue else {
            panic!("dribble cue");
        };
        let good = i % 2 == 0;
        let input = QteInput::Dribble {
            side: -defender_side,
            reaction_ms: if good { 120 } else { 2500 },
        };
        intervention::submit(&mut m, &input, &s.players).unwrap();
        let ok = m.last_result.unwrap().outcome != OutcomeKind::LostBall;
        if good {
            good_n += 1;
            good_ok += ok as u32;
        } else {
            late_n += 1;
            late_ok += ok as u32;
        }
    }
    assert!(good_n > 100 && late_n > 100, "not enough samples");
    let g = good_ok as f32 / good_n as f32;
    let l = late_ok as f32 / late_n as f32;
    assert!(
        good_ok < good_n,
        "a perfect dribble is not guaranteed ({good_ok}/{good_n})"
    );
    assert!(g > l + 0.05, "execution must matter: {g} vs {l}");
}

/// Builds a cue for `kind` from a fresh session of the same seed, so that
/// only the arguments differ between two calls.
fn cue_for(
    s: &GameState,
    kind: QteKind,
    situation: SituationKind,
    tags: &[ContextTag],
    foot: Foot,
    pressure: f32,
) -> GestureCue {
    let mut m = fresh_session(s, 11);
    let mut spec = QteSpec {
        window_ms: 200,
        cue: None,
        ..dribble_spec(0)
    };
    spec.kind = kind;
    intervention::gesture_cue(
        &mut m,
        &mut spec,
        situation,
        tags,
        &fl_simulation::tactical_state::TacticalState::with_tags(tags),
        foot,
        pressure,
    );
    spec.cue.expect("a gesture cue")
}

const OPEN: SituationKind = SituationKind::EdgeOfBox;

#[test]
fn zone_shapes_the_dribble_commit() {
    let s = state(5);
    let commit = |sit| match cue_for(&s, QteKind::Dribble, sit, &[], Foot::Right, 0.0) {
        GestureCue::Dribble { commit_ms, .. } => commit_ms,
        c => panic!("{c:?}"),
    };
    // In the box the defender waits exactly 250 ms longer.
    assert_eq!(
        commit(SituationKind::InBoxChance),
        commit(SituationKind::Counterattack) + 250
    );
    assert_eq!(commit(OPEN), commit(SituationKind::Counterattack));
}

fn control_pressure_side(s: &GameState, seed: u64, tags: &[ContextTag]) -> i8 {
    let mut m = fresh_session(s, seed);
    let mut spec = QteSpec {
        cue: None,
        ..control_spec(0, false)
    };
    intervention::gesture_cue(
        &mut m,
        &mut spec,
        OPEN,
        tags,
        &fl_simulation::tactical_state::TacticalState::with_tags(tags),
        Foot::Right,
        0.5,
    );
    match spec.cue {
        Some(GestureCue::Control { pressure_side, .. }) => pressure_side,
        c => panic!("{c:?}"),
    }
}

#[test]
fn pressure_makes_the_defender_commit_earlier_and_press_at_control() {
    // A closing defender commits exactly 200 ms earlier, whatever the match:
    // the draws do not depend on the state, so the same stream gives the
    // same base commit time.
    for career in [5u32, 6, 7, 8] {
        let s = state(career);
        let commit =
            |tags: &[ContextTag]| match cue_for(&s, QteKind::Dribble, OPEN, tags, Foot::Right, 0.0)
            {
                GestureCue::Dribble { commit_ms, .. } => commit_ms,
                c => panic!("{c:?}"),
            };
        assert_eq!(
            commit(&[]),
            commit(&[ContextTag::DefenderClosing]) + 200,
            "career {career}"
        );
    }
    let s = state(5);
    // A closing defender always presses at control, from one side.
    for seed in 0..20u64 {
        assert_ne!(
            control_pressure_side(&s, seed, &[ContextTag::DefenderClosing]),
            0,
            "seed {seed}"
        );
    }
    // Without him some controls are free of pressure.
    let free = (0..40u64)
        .filter(|&seed| control_pressure_side(&s, seed, &[]) == 0)
        .count();
    assert!(free > 0);
}

#[test]
fn pass_cue_follows_pressure_and_zone() {
    let s = state(5);
    let pass = |sit, tags: &[ContextTag], pressure| match cue_for(
        &s,
        QteKind::Pass,
        sit,
        tags,
        Foot::Right,
        pressure,
    ) {
        GestureCue::Pass {
            interceptor_reach,
            mate_speed,
            ..
        } => (interceptor_reach, mate_speed),
        c => panic!("{c:?}"),
    };
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    let (calm, speed) = pass(OPEN, &[], 0.0);
    // Reach grows by 0.06 per unit of pressure (capped at 1).
    assert!(close(pass(OPEN, &[], 1.0).0, calm + 0.06));
    assert!(close(pass(OPEN, &[], 5.0).0, calm + 0.06));
    // Counter-attacks and open space leave less reach, the box and a crowded box more.
    assert!(close(
        pass(SituationKind::Counterattack, &[], 0.0).0,
        calm - 0.02
    ));
    assert!(close(
        pass(OPEN, &[ContextTag::OpenSpace], 0.0).0,
        calm - 0.02
    ));
    assert!(close(
        pass(SituationKind::InBoxChance, &[], 0.0).0,
        calm + 0.03
    ));
    assert!(close(
        pass(OPEN, &[ContextTag::CrowdedBox], 0.0).0,
        calm + 0.03
    ));
    // A running teammate or a high line makes him faster, once.
    assert!(close(
        pass(OPEN, &[ContextTag::TeammateRunning], 0.0).1,
        speed + 0.06
    ));
    assert!(close(
        pass(OPEN, &[ContextTag::HighDefensiveLine], 0.0).1,
        speed + 0.06
    ));
    let both = [ContextTag::TeammateRunning, ContextTag::HighDefensiveLine];
    assert!(close(pass(OPEN, &both, 0.0).1, speed + 0.06));
}

#[test]
fn control_cue_ball_is_faster_on_the_counter() {
    let s = state(5);
    let pace = |sit| match cue_for(&s, QteKind::Control, sit, &[], Foot::Right, 0.0) {
        GestureCue::Control { ball_pace, .. } => ball_pace,
        c => panic!("{c:?}"),
    };
    let base = pace(OPEN);
    assert!((pace(SituationKind::Counterattack) - (base + 0.1).min(1.0)).abs() < 1e-5);
}

#[test]
fn foot_sets_the_weak_side_and_the_weak_foot_tag_narrows_tolerances() {
    let s = state(5);
    let weak_side = |foot| match cue_for(&s, QteKind::Dribble, OPEN, &[], foot, 0.0) {
        GestureCue::Dribble { weak_side, .. } => weak_side,
        c => panic!("{c:?}"),
    };
    assert_eq!(weak_side(Foot::Right), -1);
    assert_eq!(weak_side(Foot::Left), 1);
    assert_eq!(weak_side(Foot::Both), 0);
    let pass = |tags: &[ContextTag]| match cue_for(&s, QteKind::Pass, OPEN, tags, Foot::Right, 0.0)
    {
        GestureCue::Pass {
            weak_foot,
            tolerance,
            ..
        } => (weak_foot, tolerance),
        c => panic!("{c:?}"),
    };
    let (strong, tol) = pass(&[]);
    let (weak, tol_weak) = pass(&[ContextTag::WeakFoot]);
    assert!(!strong && weak);
    assert!((tol - 0.2).abs() < 1e-6, "window 200 ms -> 0.2, got {tol}");
    assert!(
        (tol_weak - 0.16).abs() < 1e-6,
        "weak foot x0.8, got {tol_weak}"
    );
    match cue_for(
        &s,
        QteKind::Control,
        OPEN,
        &[ContextTag::WeakFoot],
        Foot::Left,
        0.0,
    ) {
        GestureCue::Control { weak_foot, .. } => assert!(weak_foot),
        c => panic!("{c:?}"),
    }
}

#[test]
fn cue_carries_the_gauge_and_flight_parameters_the_ui_stages() {
    let s = state(5);
    let GestureCue::Pass {
        through_power,
        charge_ms,
        flight_fast_ms,
        flight_slow_ms,
        ..
    } = cue_for(&s, QteKind::Pass, OPEN, &[], Foot::Right, 0.0)
    else {
        panic!("pass cue");
    };
    assert_eq!(through_power, intervention::PASS_THROUGH_POWER);
    assert_eq!(charge_ms, intervention::PASS_CHARGE_MS);
    assert_eq!(flight_fast_ms as f32, intervention::pass_travel_ms(1.0));
    assert_eq!(flight_slow_ms as f32, intervention::pass_travel_ms(0.0));
    let GestureCue::Control {
        cushion_full_ms, ..
    } = cue_for(&s, QteKind::Control, OPEN, &[], Foot::Right, 0.0)
    else {
        panic!("control cue");
    };
    assert_eq!(cushion_full_ms, intervention::CUSHION_FULL_MS);
}

/// FOO-7 review: `reaction_ms = i32::MIN` used to overflow on negation
/// (panic in debug, quality 1.0 in release).
/// Untimed mode has no deadline: a slow player legitimately measures more
/// than any bound. The engine brings the value back into range (the quality
/// is at its floor there anyway) instead of refusing it, otherwise the
/// intervention would stay stuck.
#[test]
fn extreme_timings_are_clamped_not_overflowed() {
    let d = dribble_spec(0);
    let dribble = |reaction_ms| {
        quality(
            &d,
            &QteInput::Dribble {
                side: -1,
                reaction_ms,
            },
        )
    };
    let at_max = dribble(intervention::MAX_GESTURE_MS as i32).unwrap();
    let at_min = dribble(-(intervention::MAX_GESTURE_MS as i32)).unwrap();
    for reaction_ms in [i32::MIN, i32::MAX, -700_000, 700_000, 600_001, -600_001] {
        let q = dribble(reaction_ms).unwrap_or_else(|e| panic!("reaction {reaction_ms}: {e}"));
        let bound = if reaction_ms < 0 { at_min } else { at_max };
        assert!((q - bound).abs() < 1e-6, "reaction {reaction_ms}: {q}");
    }
    // The floor of a very late reading is 0.1 (0.2 for a very early guess).
    assert!((at_max - 0.1).abs() < 1e-6, "{at_max}");
    assert!((at_min - 0.2).abs() < 1e-6, "{at_min}");
    let c = control_spec(0, false);
    let control = |error_ms| {
        quality(
            &c,
            &QteInput::Control {
                error_ms,
                cushion: 0.5,
                turn: 0,
            },
        )
    };
    let c_max = control(intervention::MAX_GESTURE_MS as i32).unwrap();
    for error_ms in [i32::MIN, i32::MAX, 600_001, -600_001] {
        let q = control(error_ms).unwrap_or_else(|e| panic!("error {error_ms}: {e}"));
        assert!((q - c_max).abs() < 1e-6, "error {error_ms}: {q}");
    }
    // A slow measure is as bad as the bound, never better than a quick one.
    assert!(c_max < control(100).unwrap());
}

/// The host marks the QTE as sent before the engine answers: a measure the
/// engine refused would leave the intervention stuck. Slow ones must resolve.
#[test]
fn a_very_slow_measure_still_resolves_the_intervention() {
    let s = state(5);
    for (action, input) in [
        (
            ActionKind::Dribble,
            QteInput::Dribble {
                side: 1,
                reaction_ms: 600_001,
            },
        ),
        (
            ActionKind::KeepBall,
            QteInput::Control {
                error_ms: 900_000,
                cushion: 0.5,
                turn: 0,
            },
        ),
    ] {
        let mut m = (0..20)
            .find_map(|i| session_with(&s, i, SituationKind::EdgeOfBox, action))
            .unwrap();
        intervention::submit(&mut m, &input, &s.players).expect("slow measure accepted");
        assert!(m.pending.is_none(), "{action:?} still pending");
        assert_eq!(m.last_result.as_ref().unwrap().action, action);
    }
}

/// Automatic simulation (no gesture) must not emit the new `Interception`
/// event: it would change saves and the balance report.
#[test]
fn automatic_simulation_emits_no_gesture_interception_event() {
    let s = state(5);
    let mut lost = 0;
    for i in 0..120u64 {
        let Some(mut m) =
            session_with(&s, i, SituationKind::Counterattack, ActionKind::ThroughBall)
        else {
            continue;
        };
        let before = m.events.len();
        let stat = |m: &MatchSession| m.sides.iter().map(|x| x.stats.interceptions).sum::<u32>();
        let stats_before = stat(&m);
        intervention::auto_resolve(&mut m, &s.players);
        if m.last_result.as_ref().unwrap().outcome == OutcomeKind::LostBall {
            lost += 1;
            // The statistic still counts, as before.
            assert_eq!(stat(&m), stats_before + 1);
            assert!(
                m.events[before..]
                    .iter()
                    .all(|e| e.kind != MatchEventKind::Interception),
                "seed {i}"
            );
        }
    }
    assert!(lost > 5, "{lost} lost passes sampled");
}

#[test]
fn letting_the_character_execute_still_works() {
    let s = state(5);
    for action in [
        ActionKind::Dribble,
        ActionKind::ThroughBall,
        ActionKind::KeepBall,
    ] {
        let mut m = (0..20)
            .find_map(|i| session_with(&s, i, SituationKind::EdgeOfBox, action))
            .unwrap();
        intervention::submit(&mut m, &QteInput::Auto, &s.players).unwrap();
        assert_eq!(m.last_result.unwrap().action, action);
    }
}

/// One constructor builds the whole spec, and the coherence of kind and cue
/// is a real predicate (the old `debug_assert` accepted a gesture without cue).
#[test]
fn built_specs_are_complete_and_incoherent_ones_are_detected() {
    let s = state(5);
    let kinds = [
        QteKind::Timing,
        QteKind::Direction,
        QteKind::Sequence,
        QteKind::Power,
        QteKind::Dribble,
        QteKind::Pass,
        QteKind::Control,
    ];
    for kind in kinds {
        let mut m = fresh_session(&s, 3);
        let spec = intervention::build_qte(
            &mut m,
            kind,
            0.5,
            0.5,
            OPEN,
            &[],
            &fl_simulation::tactical_state::TacticalState::with_tags(&[]),
            Foot::Right,
        );
        assert!(intervention::spec_is_complete(&spec), "{kind:?}");
        assert_eq!(
            spec.cue.is_some(),
            matches!(kind, QteKind::Dribble | QteKind::Pass | QteKind::Control),
            "{kind:?}"
        );
    }
    // Gesture without cue, with the cue of another family, or a plain QTE
    // that carries one: all incoherent.
    let d = dribble_spec(0);
    let p = pass_spec(false);
    assert!(intervention::spec_is_complete(&d));
    assert!(!intervention::spec_is_complete(&QteSpec {
        cue: None,
        ..d.clone()
    }));
    assert!(!intervention::spec_is_complete(&QteSpec {
        cue: p.cue.clone(),
        ..d.clone()
    }));
    assert!(!intervention::spec_is_complete(&QteSpec {
        kind: QteKind::Timing,
        ..d
    }));
}

/// The UI draws the teammate and the ball flight with its own copy of two
/// laws. This fixture, produced by the real engine functions on real cues,
/// is read by `packages/qte/src/gesture-field.test.ts`: if the engine changes
/// either law, one of the two sides fails until the fixture is regenerated
/// with `UPDATE_FIXTURES=1 cargo test -p fl-simulation --test field_qte`.
#[test]
fn ui_kinematics_fixture_matches_the_engine() {
    let s = state(5);
    let mut cases = Vec::new();
    for seed in [1u64, 2, 3, 4, 5, 6] {
        let mut m = fresh_session(&s, seed);
        let spec = intervention::build_qte(
            &mut m,
            QteKind::Pass,
            0.5,
            0.5,
            OPEN,
            &[ContextTag::TeammateRunning],
            &fl_simulation::tactical_state::TacticalState::with_tags(&[
                ContextTag::TeammateRunning,
            ]),
            Foot::Right,
        );
        let Some(GestureCue::Pass {
            mate_from,
            mate_speed,
            flight_fast_ms,
            flight_slow_ms,
            ..
        }) = spec.cue
        else {
            panic!("pass cue");
        };
        let r = |x: f32| (f64::from(x) * 1e4).round() / 1e4;
        let mate: Vec<_> = [0.0f32, 500.0, 1000.0, 2000.0, 3500.0, 60_000.0]
            .iter()
            .map(|t| serde_json::json!({"t_ms": t, "at": r(intervention::mate_position(mate_from, mate_speed, *t))}))
            .collect();
        let flights: Vec<_> = (0..=10)
            .map(|i| {
                let p = i as f32 / 10.0;
                serde_json::json!({"power": r(p), "flight_ms": r(intervention::pass_travel_ms(p))})
            })
            .collect();
        cases.push(serde_json::json!({
            "mate_from": r(mate_from),
            "mate_speed": r(mate_speed),
            "flight_fast_ms": flight_fast_ms,
            "flight_slow_ms": flight_slow_ms,
            "mate": mate,
            "flights": flights,
        }));
    }
    let text = serde_json::to_string_pretty(&cases).unwrap() + "\n";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/qte/src/fixtures/engine-kinematics.json");
    if std::env::var("UPDATE_FIXTURES").is_ok() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
    }
    let on_disk = std::fs::read_to_string(&path).expect("fixture missing: UPDATE_FIXTURES=1");
    assert_eq!(
        on_disk, text,
        "engine kinematics changed: regenerate the fixture"
    );
}
