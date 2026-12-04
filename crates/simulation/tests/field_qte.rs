//! Field-player gesture QTEs (FOO-7): dribble, pass and control.
//! The UI sends raw measurements; these tests pin how the engine reads them.

use fl_domain::contracts::Command;
use fl_domain::matchday::*;
use fl_domain::player::Position;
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

/// Opens `situation` for the protagonist in a fresh session and chooses
/// `action`. Returns `None` when the character is not on the pitch.
fn session_with(
    s: &GameState,
    seed: u64,
    situation: SituationKind,
    action: ActionKind,
) -> Option<MatchSession> {
    let data = GameData::embedded();
    let f = s
        .competition
        .fixtures
        .iter()
        .find(|f| f.home == s.club || f.away == s.club)
        .unwrap()
        .clone();
    let home = s.club_by_id(f.home).clone();
    let away = s.club_by_id(f.away).clone();
    let mut m = MatchSession::new(
        seed,
        &f,
        &home,
        &away,
        &s.players,
        Some(s.career.player),
        &s.career.settings,
        35,
    );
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
        cue: Some(cue),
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
    let lead = 0.1 + 0.2 * arrival;
    let now = 0.1 + 0.2 * release_ms as f32 / 1000.0;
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
    // Dosage: over-hit and under-hit both cost.
    assert!(pass(lead, 1.0).quality < led.quality);
    assert!(pass(lead, 0.2).quality < led.quality);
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
            let before = m.sides[opp.idx()].stats.interceptions;
            let input = QteInput::Pass {
                aim: interceptor,
                power: 0.3,
                release_ms: 500,
            };
            intervention::submit(&mut m, &input, &s.players).unwrap();
            assert_eq!(m.last_result.unwrap().outcome, OutcomeKind::LostBall);
            assert_eq!(m.sides[opp.idx()].stats.interceptions, before + 1);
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
    assert!(g < 0.97, "a perfect dribble is not guaranteed ({g})");
    assert!(g > l + 0.05, "execution must matter: {g} vs {l}");
}

#[test]
fn zone_and_pressure_shape_the_cues() {
    let s = state(5);
    let mut box_commit = 0u32;
    let mut field_commit = 0u32;
    let mut n = 0;
    for i in 0..60u64 {
        let (Some(a), Some(b)) = (
            session_with(&s, i, SituationKind::InBoxChance, ActionKind::Dribble),
            session_with(&s, i, SituationKind::Counterattack, ActionKind::Dribble),
        ) else {
            continue;
        };
        let commit = |m: &MatchSession| match spec_of(m).cue {
            Some(GestureCue::Dribble { commit_ms, .. }) => commit_ms,
            _ => panic!("dribble cue"),
        };
        box_commit += commit(&a);
        field_commit += commit(&b);
        n += 1;
    }
    assert!(n > 20);
    // In the box defenders wait longer before committing.
    assert!(box_commit > field_commit, "{box_commit} vs {field_commit}");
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
