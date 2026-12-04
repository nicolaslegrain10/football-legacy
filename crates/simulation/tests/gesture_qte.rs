//! Gesture QTEs (FOO-6): strike, contact (volley/header) and penalty.
//! The frontend sends raw measurements; these tests check that the engine
//! reads them coherently (aim, power, contact timing, goalkeeper reading).

use fl_domain::contracts::Command;
use fl_domain::matchday::*;
use fl_domain::player::Position;
use fl_simulation::autoplay::default_input;
use fl_simulation::data::GameData;
use fl_simulation::intervention::{self, keeper_read_ms, measure, qte_for, quality};
use fl_simulation::match_engine::MatchSession;
use fl_simulation::Engine;

fn spec(kind: QteKind) -> QteSpec {
    QteSpec {
        kind,
        difficulty: 0.5,
        window_ms: 80,
        duration_ms: 1200,
        sequence: vec![],
        target_power: 0.6,
        drift: 0.2,
        untimed: false,
        charge_ms: 1000,
    }
}

#[test]
fn attacking_gestures_use_the_three_new_mechanics() {
    assert_eq!(qte_for(ActionKind::Shoot), Some(QteKind::Strike));
    assert_eq!(qte_for(ActionKind::ControlAndShoot), Some(QteKind::Strike));
    assert_eq!(qte_for(ActionKind::FirstTimeShot), Some(QteKind::Contact));
    assert_eq!(qte_for(ActionKind::Header), Some(QteKind::Contact));
    assert_eq!(qte_for(ActionKind::PenaltyKick), Some(QteKind::Penalty));
    // The goalkeeper's dive keeps the zone-reading QTE.
    assert_eq!(qte_for(ActionKind::Dive), Some(QteKind::Direction));
}

#[test]
fn strike_reads_aim_and_power() {
    let s = spec(QteKind::Strike);
    // Dosed shot into the top-left corner: on target, top-left zone, well placed.
    let m = measure(
        &s,
        ActionKind::Shoot,
        &QteInput::Strike {
            aim_x: 0.08,
            aim_y: 0.15,
            power: 0.6,
        },
        0.5,
    )
    .unwrap();
    assert!(m.on_target);
    assert_eq!(m.zone, Some(0));
    assert!(m.quality > 0.95);
    assert!(m.placement.unwrap() > 0.7);
    // Same aim, over-hit: the ball rises over the bar.
    let over = measure(
        &s,
        ActionKind::Shoot,
        &QteInput::Strike {
            aim_x: 0.08,
            aim_y: 0.15,
            power: 1.0,
        },
        0.5,
    )
    .unwrap();
    assert!(!over.on_target);
    assert!(over.quality <= 0.3);
    // Aimed outside the post: wide whatever the power.
    let wide = measure(
        &s,
        ActionKind::Shoot,
        &QteInput::Strike {
            aim_x: 1.2,
            aim_y: 0.7,
            power: 0.6,
        },
        0.5,
    )
    .unwrap();
    assert!(!wide.on_target);
    // A central shot is worse placed than a corner.
    let centre = measure(
        &s,
        ActionKind::Shoot,
        &QteInput::Strike {
            aim_x: 0.5,
            aim_y: 0.5,
            power: 0.6,
        },
        0.5,
    )
    .unwrap();
    assert!(centre.placement.unwrap() < 0.05);
    // Under-hit: on target but a poorer execution.
    let soft = quality(
        &s,
        &QteInput::Strike {
            aim_x: 0.1,
            aim_y: 0.7,
            power: 0.2,
        },
    )
    .unwrap();
    assert!(soft < 0.6);
}

#[test]
fn contact_timing_deflects_the_ball() {
    let s = spec(QteKind::Contact);
    let header = |error_ms| {
        measure(
            &s,
            ActionKind::Header,
            &QteInput::Contact {
                error_ms,
                aim_x: 0.15,
            },
            0.5,
        )
        .unwrap()
    };
    let clean = header(0);
    assert!(clean.on_target);
    assert_eq!(clean.zone, Some(3), "a header is aimed low");
    assert!(clean.quality > 0.95);
    // Far too early: the ball is lifted over the bar.
    assert!(!header(-480).on_target);
    // Far too late: the ball is pushed wide of the aimed post.
    assert!(!header(480).on_target);
    // Quality falls monotonically with the timing error.
    let mut last = 2.0;
    for e in [0, 40, 80, 160, 320] {
        let q = header(e).quality;
        assert!(q <= last);
        last = q;
    }
    // A volley is struck higher than a header.
    let volley = measure(
        &s,
        ActionKind::FirstTimeShot,
        &QteInput::Contact {
            error_ms: -100,
            aim_x: 0.85,
        },
        0.5,
    )
    .unwrap();
    assert_eq!(volley.zone, Some(2));
}

#[test]
fn penalty_keeper_reads_a_telegraphed_aim() {
    let s = spec(QteKind::Penalty);
    assert!(
        keeper_read_ms(0.9) < keeper_read_ms(0.2),
        "good keepers read faster"
    );
    let kick = |still_ms, spec: &QteSpec| {
        measure(
            spec,
            ActionKind::PenaltyKick,
            &QteInput::Penalty {
                aim_x: 0.85,
                aim_y: 0.7,
                power: 0.6,
                still_ms,
            },
            0.8,
        )
        .unwrap()
    };
    assert!(!kick(0, &s).keeper_read);
    assert!(kick(keeper_read_ms(0.8), &s).keeper_read);
    // Untimed (accessibility) mode removes the mind game.
    let untimed = QteSpec {
        untimed: true,
        ..s.clone()
    };
    assert!(!kick(10_000, &untimed).keeper_read);
}

#[test]
fn gesture_measurements_are_validated() {
    let strike = spec(QteKind::Strike);
    assert!(quality(
        &strike,
        &QteInput::Strike {
            aim_x: f32::NAN,
            aim_y: 0.5,
            power: 0.5
        }
    )
    .is_err());
    assert!(quality(
        &spec(QteKind::Contact),
        &QteInput::Contact {
            error_ms: 0,
            aim_x: f32::INFINITY
        }
    )
    .is_err());
    assert!(quality(
        &spec(QteKind::Penalty),
        &QteInput::Penalty {
            aim_x: 0.5,
            aim_y: 0.5,
            power: f32::NAN,
            still_ms: 0
        }
    )
    .is_err());
    // A measurement of another kind is rejected.
    assert!(quality(&strike, &QteInput::Timing { error_ms: 0 }).is_err());
    assert!(quality(
        &spec(QteKind::Penalty),
        &QteInput::Strike {
            aim_x: 0.5,
            aim_y: 0.5,
            power: 0.5
        }
    )
    .is_err());
}

struct Setup {
    state: fl_simulation::GameState,
}

fn setup() -> Setup {
    let mut input = default_input(3, Position::St);
    input.settings.auto_qte = false;
    let mut e = Engine::new();
    e.apply(&Command::NewCareer { input }).unwrap();
    let mut state = e.state.unwrap();
    let me = state.career.player;
    let p = state.players.get_mut(&me).unwrap();
    p.state.form = 95.0;
    p.state.coach_confidence = 95.0;
    Setup { state }
}

/// Plays `n` resolutions of `situation`/`action` with the same input and
/// returns (goals, samples, outcomes matched the recorded events).
fn play(
    st: &Setup,
    situation: SituationKind,
    action: ActionKind,
    input: &QteInput,
    n: u64,
) -> (u32, u32, Vec<OutcomeKind>) {
    let s = &st.state;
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
    let (mut goals, mut total, mut outcomes) = (0, 0, vec![]);
    for i in 0..n {
        let mut m = MatchSession::new(
            i,
            &f,
            &home,
            &away,
            &s.players,
            Some(s.career.player),
            &s.career.settings,
            35,
        );
        if !m.protagonist_on_pitch() {
            continue;
        }
        let side = m.protagonist_side.unwrap();
        m.open_intervention(situation, side, &s.players, None, &data.balancing);
        intervention::choose(&mut m, action, &s.players).unwrap();
        intervention::submit(&mut m, input, &s.players).unwrap();
        let r = m.last_result.clone().unwrap();
        // The outcome shown must match the recorded event.
        let ev = m
            .events
            .iter()
            .rev()
            .find(|e| e.player == Some(s.career.player) && e.by_protagonist)
            .unwrap();
        let expected = match ev.kind {
            MatchEventKind::Goal | MatchEventKind::PenaltyGoal => OutcomeKind::Goal,
            MatchEventKind::ShotSaved => OutcomeKind::Saved,
            MatchEventKind::PenaltyMissed if ev.secondary.is_some() => OutcomeKind::Saved,
            MatchEventKind::ShotBlocked => OutcomeKind::Blocked,
            _ => OutcomeKind::Wide,
        };
        assert_eq!(r.outcome, expected, "outcome/event mismatch");
        total += 1;
        goals += (r.outcome == OutcomeKind::Goal) as u32;
        outcomes.push(r.outcome);
    }
    (goals, total, outcomes)
}

#[test]
fn off_target_strike_is_always_wide() {
    let st = setup();
    let (goals, total, outcomes) = play(
        &st,
        SituationKind::InBoxChance,
        ActionKind::ControlAndShoot,
        &QteInput::Strike {
            aim_x: -0.2,
            aim_y: 0.6,
            power: 0.5,
        },
        80,
    );
    assert!(total > 30);
    assert_eq!(goals, 0);
    assert!(outcomes.iter().all(|o| *o == OutcomeKind::Wide));
}

#[test]
fn placed_strike_scores_more_than_a_central_one_but_never_always() {
    let st = setup();
    let strike = |aim_x, aim_y| QteInput::Strike {
        aim_x,
        aim_y,
        power: 0.5,
    };
    let (gc, tc, _) = play(
        &st,
        SituationKind::InBoxChance,
        ActionKind::ControlAndShoot,
        &strike(0.92, 0.85),
        500,
    );
    let (gm, tm, _) = play(
        &st,
        SituationKind::InBoxChance,
        ActionKind::ControlAndShoot,
        &strike(0.5, 0.5),
        500,
    );
    let corner = gc as f32 / tc as f32;
    let middle = gm as f32 / tm as f32;
    assert!(corner > middle, "corner {corner} vs middle {middle}");
    assert!(corner < 0.9, "a perfect strike never guarantees a goal");
}

#[test]
fn telegraphed_penalty_is_saved_more_often() {
    let st = setup();
    let pen = |still_ms| QteInput::Penalty {
        aim_x: 0.1,
        aim_y: 0.8,
        power: 0.65,
        still_ms,
    };
    let (gq, tq, _) = play(
        &st,
        SituationKind::Penalty,
        ActionKind::PenaltyKick,
        &pen(0),
        400,
    );
    let (gs, ts, _) = play(
        &st,
        SituationKind::Penalty,
        ActionKind::PenaltyKick,
        &pen(10_000),
        400,
    );
    let quick = gq as f32 / tq as f32;
    let slow = gs as f32 / ts as f32;
    assert!(quick > slow + 0.1, "quick {quick} vs telegraphed {slow}");
}
