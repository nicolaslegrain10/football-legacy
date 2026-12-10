//! FOO-8: defensive and goalkeeper gesture QTEs (tackle, interception,
//! aerial duel, save, rush-out, distribution). Cues are drawn by the engine,
//! the UI only sends raw measurements, and the gesture can impose a foul or
//! a failure but never guarantees a success.

use fl_domain::contracts::Command;
use fl_domain::matchday::*;
use fl_domain::player::Position;
use fl_simulation::autoplay::default_input;
use fl_simulation::defensive_qte::{closed_angle_x, ideal_input, reading, Verdict};
use fl_simulation::intervention;
use fl_simulation::match_engine::{MatchSession, Players};
use fl_simulation::{Engine, GameState};

fn state(seed: u32, pos: Position) -> GameState {
    let mut input = default_input(seed, pos);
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

/// A match where the character is on the pitch (in goal for a keeper).
fn session(s: &GameState, i: u64, pos: Position) -> Option<MatchSession> {
    let f = s
        .competition
        .fixtures
        .iter()
        .find(|f| f.home == s.club || f.away == s.club)?
        .clone();
    let home = s.club_by_id(f.home).clone();
    let away = s.club_by_id(f.away).clone();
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
        return None;
    }
    if pos == Position::Gk {
        let side = m.protagonist_side?.idx();
        let me = s.career.player;
        let mine = m.sides[side].on_pitch.iter().position(|o| o.id == me)?;
        if let Some(gk) = m.sides[side]
            .on_pitch
            .iter()
            .position(|o| o.slot == Position::Gk)
        {
            let my_slot = m.sides[side].on_pitch[mine].slot;
            m.sides[side].on_pitch[gk].slot = my_slot;
        }
        m.sides[side].on_pitch[mine].slot = Position::Gk;
    }
    // The cadence plan is normally created when the match runs; these tests
    // open the intervention by hand, so give the character his QTE budget.
    let engine = Engine::new();
    let balancing = &engine.data().balancing;
    m.qte_plan = Some(fl_simulation::cadence::QtePlan::new(
        i,
        m.fixture.id as u64,
        m.phase,
        m.total_phases,
        balancing.match_.possessions_per_minute,
        balancing.intervention.qte_per_90,
    ));
    Some(m)
}

fn open(m: &mut MatchSession, players: &Players, situation: SituationKind, action: ActionKind) {
    let side = m.protagonist_side.unwrap();
    m.open_intervention(
        situation,
        side,
        players,
        None,
        &Engine::new().data().balancing,
    );
    assert!(intervention::choose(m, action, players).unwrap());
}

fn spec(m: &MatchSession) -> QteSpec {
    m.pending.as_ref().unwrap().view.qte.clone().unwrap()
}

const CASES: [(Position, SituationKind, ActionKind, QteKind); 9] = [
    (
        Position::Cb,
        SituationKind::AttackerDribbling,
        ActionKind::StandingTackle,
        QteKind::Tackle,
    ),
    (
        Position::Fb,
        SituationKind::AttackerDribbling,
        ActionKind::SlidingTackle,
        QteKind::Tackle,
    ),
    (
        Position::Cb,
        SituationKind::ThroughBallDefence,
        ActionKind::Intercept,
        QteKind::Intercept,
    ),
    (
        Position::Cb,
        SituationKind::AerialDuel,
        ActionKind::ClearHeader,
        QteKind::Aerial,
    ),
    (
        Position::Gk,
        SituationKind::KeeperShot,
        ActionKind::Dive,
        QteKind::Save,
    ),
    (
        Position::Gk,
        SituationKind::PenaltyAgainst,
        ActionKind::Dive,
        QteKind::Save,
    ),
    (
        Position::Gk,
        SituationKind::KeeperOneOnOne,
        ActionKind::RushOut,
        QteKind::RushOut,
    ),
    (
        Position::Gk,
        SituationKind::KeeperDistribution,
        ActionKind::QuickThrow,
        QteKind::Distribution,
    ),
    (
        Position::Gk,
        SituationKind::KeeperDistribution,
        ActionKind::LongKick,
        QteKind::Distribution,
    ),
];

#[test]
fn each_defensive_action_stages_its_own_gesture() {
    for (pos, situation, action, kind) in CASES {
        let s = state(5, pos);
        let mut m = (0..40).find_map(|i| session(&s, i, pos)).expect("on pitch");
        open(&mut m, &s.players, situation, action);
        let sp = spec(&m);
        assert_eq!(sp.kind, kind, "{action:?}");
        let cue = sp.defence.clone().expect("cue");
        let matches_kind = matches!(
            (kind, &cue),
            (QteKind::Tackle, DefenceCue::Tackle { .. })
                | (QteKind::Intercept, DefenceCue::Intercept { .. })
                | (QteKind::Aerial, DefenceCue::Aerial { .. })
                | (QteKind::Save, DefenceCue::Save { .. })
                | (QteKind::RushOut, DefenceCue::RushOut { .. })
                | (QteKind::Distribution, DefenceCue::Distribution { .. })
        );
        assert!(matches_kind, "{action:?}: {cue:?}");
        assert!(
            sp.duration_ms >= 1500,
            "{action:?}: time limit set from the cue"
        );
        // Context shows in the cue.
        match cue {
            DefenceCue::Tackle { sliding, .. } => {
                assert_eq!(sliding, action == ActionKind::SlidingTackle)
            }
            DefenceCue::Save { penalty, .. } => {
                assert_eq!(penalty, situation == SituationKind::PenaltyAgainst)
            }
            DefenceCue::Distribution { targets, throw } => {
                assert_eq!(throw, action == ActionKind::QuickThrow);
                assert_eq!(targets.len(), 3);
                assert!(targets.iter().any(|t| !t.marked));
            }
            _ => {}
        }
        // The perfect gesture reads as a clean execution.
        let r = reading(&sp, &ideal_input(&sp).unwrap()).unwrap().unwrap();
        assert!(r.quality >= 0.9, "{action:?}: {r:?}");
        assert_eq!(r.verdict, Verdict::Play, "{action:?}");
    }
}

/// `spec_is_complete` (the check `choose` applies to every built spec): the
/// six defensive kinds built by `build_qte` + `stage` are complete, and each
/// condition of the defensive branch has a refusal test.
#[test]
fn defensive_specs_are_complete_and_incoherent_ones_are_refused() {
    for (pos, situation, action, kind) in CASES {
        let s = state(5, pos);
        let mut m = (0..40).find_map(|i| session(&s, i, pos)).expect("on pitch");
        open(&mut m, &s.players, situation, action);
        let sp = spec(&m);
        assert_eq!(sp.kind, kind);
        assert!(intervention::spec_is_complete(&sp), "{action:?}");
        assert!(sp.cue.is_none(), "{action:?}: no field-player cue");

        // Defensive kind without its `defence` cue.
        assert!(
            !intervention::spec_is_complete(&QteSpec {
                defence: None,
                ..sp.clone()
            }),
            "{action:?}: no defence cue"
        );
        // Defensive kind that also carries a field-player cue.
        let mate = QteSpec {
            kind: QteKind::Dribble,
            cue: Some(GestureCue::Dribble {
                defender_side: 1,
                commit_ms: 900,
                weak_side: 0,
            }),
            defence: None,
            ..sp.clone()
        };
        assert!(intervention::spec_is_complete(&mate));
        assert!(
            !intervention::spec_is_complete(&QteSpec {
                cue: mate.cue.clone(),
                ..sp.clone()
            }),
            "{action:?}: defence kind with a GestureCue"
        );
        // A generic or field-player kind that carries a `DefenceCue` (the UI
        // would stage the defensive scene for it).
        for other in [
            QteKind::Timing,
            QteKind::Direction,
            QteKind::Sequence,
            QteKind::Power,
        ] {
            assert!(
                !intervention::spec_is_complete(&QteSpec {
                    kind: other,
                    ..sp.clone()
                }),
                "{other:?} with a DefenceCue"
            );
        }
        assert!(
            !intervention::spec_is_complete(&QteSpec {
                defence: sp.defence.clone(),
                ..mate.clone()
            }),
            "dribble with a DefenceCue"
        );
        assert!(
            !intervention::spec_is_complete(&QteSpec {
                kind: QteKind::Timing,
                defence: sp.defence.clone(),
                cue: mate.cue.clone(),
                ..sp.clone()
            }),
            "generic kind with both cues"
        );
    }
}

#[test]
fn cues_are_deterministic_for_a_seed() {
    let s = state(9, Position::Gk);
    let mut a = (0..40).find_map(|i| session(&s, i, Position::Gk)).unwrap();
    let mut b = a.clone();
    open(
        &mut a,
        &s.players,
        SituationKind::KeeperShot,
        ActionKind::Dive,
    );
    open(
        &mut b,
        &s.players,
        SituationKind::KeeperShot,
        ActionKind::Dive,
    );
    assert_eq!(spec(&a), spec(&b));
}

fn base(kind: QteKind, cue: DefenceCue) -> QteSpec {
    QteSpec {
        kind,
        difficulty: 0.5,
        window_ms: 80,
        duration_ms: 2500,
        sequence: vec![],
        target_power: 0.6,
        drift: 0.2,
        untimed: false,
        charge_ms: 0,
        defence: Some(cue),
        cue: None,
    }
}

fn read(sp: &QteSpec, input: QteInput) -> (f32, Verdict) {
    let r = reading(sp, &input).unwrap().unwrap();
    (r.quality, r.verdict)
}

#[test]
fn tackle_reads_the_ball_contact_window() {
    let standing = base(
        QteKind::Tackle,
        DefenceCue::Tackle {
            exposed_ms: 1000,
            attacker_side: 1,
            sliding: false,
        },
    );
    let t = |sp: &QteSpec, error_ms, side| read(sp, QteInput::Tackle { error_ms, side });
    // Timing inside the window, on the attacker's side.
    let (q0, v0) = t(&standing, 0, 1);
    let (q1, v1) = t(&standing, 120, 1);
    assert!(q0 > q1 && v0 == Verdict::Play && v1 == Verdict::Play);
    // Staying square is safe but less sharp.
    assert!(t(&standing, 0, 0).0 < q0);
    // Too early: through the man.
    assert_eq!(t(&standing, -200, 1).1, Verdict::Foul);
    // Wrong side: he pushes the ball past.
    assert_eq!(t(&standing, 0, -1).1, Verdict::Beaten);
    // Too late: standing tackle is beaten, a sliding one fouls from behind.
    assert_eq!(t(&standing, 260, 1).1, Verdict::Beaten);
    let sliding = base(
        QteKind::Tackle,
        DefenceCue::Tackle {
            exposed_ms: 1000,
            attacker_side: 1,
            sliding: true,
        },
    );
    assert_eq!(t(&sliding, 200, 1).1, Verdict::Foul);
    // Never committed (QTE timed out): no foul, the attacker is through.
    assert_eq!(t(&sliding, 1500, 0).1, Verdict::Beaten);
    assert_eq!(t(&sliding, 0, 1).1, Verdict::Play);
}

#[test]
fn interception_cuts_the_passing_lane() {
    let sp = base(
        QteKind::Intercept,
        DefenceCue::Intercept {
            pass_ms: 700,
            cross_ms: 1300,
            lane: 0.75,
            start: 0.5,
            speed: 0.6,
            reach: 0.08,
        },
    );
    let i = |position, moved_ms| read(&sp, QteInput::Intercept { position, moved_ms });
    let (q, v) = i(0.75, 700);
    assert!(q > 0.95 && v == Verdict::Play);
    let (q2, v2) = i(0.69, 700);
    assert!(q2 < q && v2 == Verdict::Play, "stretching for it");
    // Out of reach: the ball goes through.
    assert_eq!(i(0.55, 700).1, Verdict::Beaten);
    // Moved before the pass: the passer picks the other lane.
    assert_eq!(i(0.75, 300).1, Verdict::Beaten);
    // A position the defender cannot reach in time is refused.
    assert!(reading(
        &sp,
        &QteInput::Intercept {
            position: 1.0,
            moved_ms: 1250
        }
    )
    .is_err());
}

#[test]
fn aerial_duel_needs_placement_and_timing() {
    let sp = base(
        QteKind::Aerial,
        DefenceCue::Aerial {
            start: 0.5,
            landing: 0.3,
            peak_ms: 1100,
            attacker_at: 0.38,
            speed: 0.5,
        },
    );
    let a = |position, error_ms| read(&sp, QteInput::Aerial { position, error_ms });
    let (q, v) = a(0.3, 0);
    assert!(q > 0.95 && v == Verdict::Play);
    assert!(a(0.3, 150).0 < q, "late jump");
    assert!(a(0.4, 0).0 < q, "badly placed");
    // Jumping early into the attacker's back.
    assert_eq!(a(0.36, -150).1, Verdict::Foul);
    // Far too late, or nowhere near the drop: the attacker wins it.
    assert_eq!(a(0.3, 400).1, Verdict::Beaten);
    assert_eq!(a(0.8, 0).1, Verdict::Beaten);
}

#[test]
fn save_reads_the_trajectory_and_the_dive() {
    let shot = base(
        QteKind::Save,
        DefenceCue::Save {
            release_ms: 800,
            flight_ms: 850,
            aim_x: 0.1,
            aim_y: 0.8,
            penalty: false,
        },
    );
    let d = |sp: &QteSpec, dive_x, dive_y, dive_ms| {
        read(
            sp,
            QteInput::Save {
                dive_x,
                dive_y,
                dive_ms,
            },
        )
    };
    let (q, v) = d(&shot, 0.1, 0.8, 200);
    assert!(q > 0.9 && v == Verdict::Play);
    // Same spot, later dive: less reach.
    assert!(d(&shot, 0.2, 0.8, 600).0 < d(&shot, 0.2, 0.8, 200).0);
    // Wrong side of the goal.
    assert_eq!(d(&shot, 0.9, 0.8, 200).1, Verdict::Beaten);
    // Ball already in.
    assert_eq!(d(&shot, 0.1, 0.8, 800).1, Verdict::Beaten);
    // Went before the strike on an open-play shot: the shooter adjusts.
    assert_eq!(d(&shot, 0.1, 0.8, -300).1, Verdict::Beaten);
    // On a penalty the keeper may (must) guess.
    let pen = base(
        QteKind::Save,
        DefenceCue::Save {
            release_ms: 1500,
            flight_ms: 450,
            aim_x: 0.85,
            aim_y: 0.8,
            penalty: true,
        },
    );
    assert_eq!(d(&pen, 0.85, 0.8, -300).1, Verdict::Play);
    assert_eq!(d(&pen, 0.15, 0.8, -300).1, Verdict::Beaten);
}

#[test]
fn rush_out_closes_the_angle() {
    let sp = base(
        QteKind::RushOut,
        DefenceCue::RushOut {
            attacker_x: 0.8,
            touch_ms: 1100,
            depth: 0.4,
            speed: 1.0,
            assist: true,
        },
    );
    let r = |keeper_x, error_ms| read(&sp, QteInput::RushOut { keeper_x, error_ms });
    // The engine's geometry: 0.8 * 0.4 of the way across, on the ball-goal line.
    assert!((closed_angle_x(0.8, 0.4) - 0.32).abs() < 1e-6);
    let (q, v) = r(0.32, 0);
    assert!(q > 0.95 && v == Verdict::Play);
    // The old front-end rule (0.5 * attacker_x = 0.4) is not the geometry.
    assert!(r(0.4, 0).0 < q, "off the line");
    assert!(r(0.0, 0).0 < q, "angle half open");
    assert_eq!(r(0.32, 300).1, Verdict::Foul, "late: takes the man");
    assert_eq!(r(0.32, 1500).1, Verdict::Beaten, "never came out");
    assert_eq!(
        r(0.32, -260).1,
        Verdict::Beaten,
        "early: chipped or rounded"
    );
    assert_eq!(r(-0.9, 0).1, Verdict::Beaten, "near post open");
    // The keeper cannot be further than his speed allows.
    assert!(reading(
        &sp,
        &QteInput::RushOut {
            keeper_x: 0.9,
            error_ms: -1000
        }
    )
    .is_err());
}

#[test]
fn distribution_needs_a_free_target_and_the_right_dose() {
    let cue = DefenceCue::Distribution {
        targets: vec![
            DistributionTarget {
                x: -0.7,
                distance: 0.4,
                marked: true,
            },
            DistributionTarget {
                x: 0.0,
                distance: 0.55,
                marked: false,
            },
            DistributionTarget {
                x: 0.7,
                distance: 0.9,
                marked: false,
            },
        ],
        throw: false,
    };
    let sp = base(QteKind::Distribution, cue);
    let g = |target, power| read(&sp, QteInput::Distribution { target, power });
    let (q, v) = g(1, 0.55);
    assert!(q > 0.95 && v == Verdict::Play);
    assert_eq!(g(0, 0.4).1, Verdict::Beaten, "marked target");
    assert_eq!(g(2, 0.6).1, Verdict::Beaten, "falls short");
    let (over, v_over) = g(1, 0.75);
    assert!(over < 0.85 && v_over == Verdict::Play, "over-hit");
    assert!(reading(
        &sp,
        &QteInput::Distribution {
            target: 3,
            power: 0.5
        }
    )
    .is_err());
}

#[test]
fn invalid_measurements_are_refused() {
    let tackle = base(
        QteKind::Tackle,
        DefenceCue::Tackle {
            exposed_ms: 1000,
            attacker_side: 1,
            sliding: false,
        },
    );
    assert!(reading(
        &tackle,
        &QteInput::Tackle {
            error_ms: 0,
            side: 2
        }
    )
    .is_err());
    assert!(reading(&tackle, &QteInput::Timing { error_ms: 0 }).is_err());
    // Durations from the bridge are bounded (FOO-8 review: u32::MAX overflowed).
    for bad in [i32::MIN, i32::MAX, -600_001, 600_001] {
        assert!(reading(
            &tackle,
            &QteInput::Tackle {
                error_ms: bad,
                side: 1
            }
        )
        .is_err());
    }
    let intercept = base(
        QteKind::Intercept,
        DefenceCue::Intercept {
            pass_ms: 700,
            cross_ms: 1300,
            lane: 0.7,
            start: 0.5,
            speed: 0.6,
            reach: 0.08,
        },
    );
    for bad in [u32::MAX, u32::MAX - 100, 600_001] {
        assert!(
            reading(
                &intercept,
                &QteInput::Intercept {
                    position: 0.53,
                    moved_ms: bad
                }
            )
            .is_err(),
            "moved_ms {bad}"
        );
    }
    assert!(reading(
        &intercept,
        &QteInput::Intercept {
            position: 0.53,
            moved_ms: 600_000
        }
    )
    .is_ok());
    let aerial = base(
        QteKind::Aerial,
        DefenceCue::Aerial {
            start: 0.5,
            landing: 0.3,
            peak_ms: 1100,
            attacker_at: 0.38,
            speed: 0.5,
        },
    );
    assert!(reading(
        &aerial,
        &QteInput::Aerial {
            position: 0.5,
            error_ms: i32::MAX
        }
    )
    .is_err());
    let rush = base(
        QteKind::RushOut,
        DefenceCue::RushOut {
            attacker_x: 0.4,
            touch_ms: 1100,
            depth: 0.4,
            speed: 1.0,
            assist: false,
        },
    );
    assert!(reading(
        &rush,
        &QteInput::RushOut {
            keeper_x: 0.0,
            error_ms: i32::MIN
        }
    )
    .is_err());
    for bad in [i32::MAX, i32::MIN] {
        assert!(intervention::quality(
            &base(
                QteKind::Save,
                DefenceCue::Save {
                    release_ms: 800,
                    flight_ms: 850,
                    aim_x: 0.1,
                    aim_y: 0.8,
                    penalty: false
                }
            ),
            &QteInput::Save {
                dive_x: 0.1,
                dive_y: 0.8,
                dive_ms: bad
            }
        )
        .is_err());
    }
    let save = base(
        QteKind::Save,
        DefenceCue::Save {
            release_ms: 800,
            flight_ms: 850,
            aim_x: 0.1,
            aim_y: 0.8,
            penalty: false,
        },
    );
    assert!(reading(
        &save,
        &QteInput::Save {
            dive_x: f32::NAN,
            dive_y: 0.5,
            dive_ms: 0
        }
    )
    .is_err());
    assert!(intervention::quality(
        &save,
        &QteInput::Save {
            dive_x: 0.5,
            dive_y: f32::INFINITY,
            dive_ms: 0
        }
    )
    .is_err());
    // A gesture QTE without its cue cannot be read.
    let mut no_cue = save.clone();
    no_cue.defence = None;
    assert!(reading(
        &no_cue,
        &QteInput::Save {
            dive_x: 0.1,
            dive_y: 0.8,
            dive_ms: 0
        }
    )
    .is_err());
    // Auto stays the engine's job; other kinds are not defensive gestures.
    assert_eq!(reading(&save, &QteInput::Auto).unwrap(), None);
    let mut timing = tackle;
    timing.kind = QteKind::Timing;
    assert_eq!(
        reading(&timing, &QteInput::Timing { error_ms: 0 }).unwrap(),
        None
    );
}

/// Plays `n` interventions with the input built by `input` and returns the outcomes.
fn play(
    pos: Position,
    situation: SituationKind,
    action: ActionKind,
    n: u64,
    input: impl Fn(&QteSpec) -> QteInput,
    mut check: impl FnMut(&MatchSession, &InterventionResult),
) -> Vec<OutcomeKind> {
    let s = state(3, pos);
    let mut out = Vec::new();
    for i in 0..n {
        let Some(mut m) = session(&s, i, pos) else {
            continue;
        };
        open(&mut m, &s.players, situation, action);
        let sp = spec(&m);
        intervention::submit(&mut m, &input(&sp), &s.players).unwrap();
        let r = m.last_result.clone().unwrap();
        check(&m, &r);
        out.push(r.outcome);
    }
    assert!(out.len() as u64 > n / 3, "not enough samples");
    out
}

fn rate(v: &[OutcomeKind], f: impl Fn(&OutcomeKind) -> bool) -> f32 {
    v.iter().filter(|o| f(o)).count() as f32 / v.len() as f32
}

fn team_stats(m: &MatchSession) -> &TeamStats {
    &m.sides[m.protagonist_side.unwrap().idx()].stats
}

#[test]
fn tackle_outcomes_follow_the_gesture() {
    let me_fouls = |m: &MatchSession| m.lines[&m.protagonist.unwrap()].fouls;
    // Clean tackle: often wins the ball, never guaranteed.
    let clean = play(
        Position::Cb,
        SituationKind::AttackerDribbling,
        ActionKind::StandingTackle,
        300,
        |sp| ideal_input(sp).unwrap(),
        |m, r| {
            if r.outcome == OutcomeKind::BallWon {
                assert!(m
                    .events
                    .iter()
                    .any(|e| e.kind == MatchEventKind::Interception
                        && Some(e.player.unwrap()) == m.protagonist));
                assert!(team_stats(m).duels_won <= team_stats(m).duels);
            }
        },
    );
    let won = rate(&clean, |o| *o == OutcomeKind::BallWon);
    assert!(won > 0.4 && won < 0.98, "clean tackle wins {won}");
    // Through the man: always a foul, counted and shown.
    let early = play(
        Position::Cb,
        SituationKind::AttackerDribbling,
        ActionKind::StandingTackle,
        120,
        |sp| match sp.defence {
            Some(DefenceCue::Tackle { attacker_side, .. }) => QteInput::Tackle {
                error_ms: -1000,
                side: attacker_side,
            },
            _ => unreachable!(),
        },
        |m, r| {
            assert!(matches!(
                r.outcome,
                OutcomeKind::FoulConceded | OutcomeKind::PenaltyConceded
            ));
            assert_eq!(me_fouls(m), 1);
            assert_eq!(team_stats(m).fouls, 1);
            assert!(m.events.iter().any(|e| e.kind == MatchEventKind::Foul));
        },
    );
    assert!(!early.is_empty());
    // Wrong side: never wins the ball, never a foul.
    let wrong = play(
        Position::Fb,
        SituationKind::AttackerDribbling,
        ActionKind::SlidingTackle,
        120,
        |sp| match sp.defence {
            Some(DefenceCue::Tackle { attacker_side, .. }) => QteInput::Tackle {
                error_ms: 0,
                side: -attacker_side,
            },
            _ => unreachable!(),
        },
        |m, _| assert_eq!(me_fouls(m), 0),
    );
    assert!(wrong
        .iter()
        .all(|o| matches!(o, OutcomeKind::ShotConceded | OutcomeKind::GoalConceded)));
}

#[test]
fn interception_and_aerial_outcomes_follow_the_gesture() {
    let good = play(
        Position::Cb,
        SituationKind::ThroughBallDefence,
        ActionKind::Intercept,
        300,
        |sp| ideal_input(sp).unwrap(),
        |_, _| {},
    );
    let early = play(
        Position::Cb,
        SituationKind::ThroughBallDefence,
        ActionKind::Intercept,
        200,
        |sp| match sp.defence {
            Some(DefenceCue::Intercept { lane, .. }) => QteInput::Intercept {
                position: lane,
                moved_ms: 0,
            },
            _ => unreachable!(),
        },
        |_, _| {},
    );
    let won = rate(&good, |o| *o == OutcomeKind::BallWon);
    assert!(won > 0.4 && won < 0.98, "interception {won}");
    assert_eq!(rate(&early, |o| *o == OutcomeKind::BallWon), 0.0);

    let header = play(
        Position::Cb,
        SituationKind::AerialDuel,
        ActionKind::ClearHeader,
        300,
        |sp| ideal_input(sp).unwrap(),
        |_, _| {},
    );
    let cleared = rate(&header, |o| *o == OutcomeKind::Cleared);
    assert!(cleared > 0.4 && cleared < 0.98, "clearances {cleared}");
    let pushed = play(
        Position::Cb,
        SituationKind::AerialDuel,
        ActionKind::ClearHeader,
        120,
        |sp| match sp.defence {
            Some(DefenceCue::Aerial { attacker_at, .. }) => QteInput::Aerial {
                position: attacker_at,
                error_ms: -2 * sp.window_ms as i32,
            },
            _ => unreachable!(),
        },
        |_, _| {},
    );
    assert!(pushed
        .iter()
        .all(|o| matches!(o, OutcomeKind::FoulConceded | OutcomeKind::PenaltyConceded)));
}

#[test]
fn keeper_saves_follow_the_dive() {
    let saves = |m: &MatchSession| m.lines.get(&m.protagonist.unwrap()).map_or(0, |l| l.saves);
    let good = play(
        Position::Gk,
        SituationKind::KeeperShot,
        ActionKind::Dive,
        300,
        |sp| ideal_input(sp).unwrap(),
        |m, r| {
            // Every save shown is counted and recorded as a saved shot.
            if r.outcome == OutcomeKind::KeeperSave {
                assert_eq!(saves(m), 1);
                assert!(m.events.iter().any(|e| e.kind == MatchEventKind::ShotSaved));
            }
        },
    );
    let late = play(
        Position::Gk,
        SituationKind::KeeperShot,
        ActionKind::Dive,
        300,
        |sp| match sp.defence {
            Some(DefenceCue::Save {
                aim_x,
                aim_y,
                flight_ms,
                ..
            }) => QteInput::Save {
                dive_x: aim_x,
                dive_y: aim_y,
                dive_ms: flight_ms as i32,
            },
            _ => unreachable!(),
        },
        |m, _| assert_eq!(saves(m), 0),
    );
    let g = rate(&good, |o| *o == OutcomeKind::KeeperSave);
    assert!(g > 0.3 && g < 0.98, "good dives save {g}");
    assert_eq!(rate(&late, |o| *o == OutcomeKind::KeeperSave), 0.0);
    // The shot was shown on target: a dive that is too late concedes it, always.
    assert_eq!(rate(&late, |o| *o == OutcomeKind::GoalConceded), 1.0);
}

/// Events of a resolved save: the shot the player saw cross the frame is a
/// goal or a save, never wide or blocked (a penalty is never just missed).
fn assert_on_target_only(m: &MatchSession, r: &InterventionResult) {
    assert!(
        matches!(
            r.outcome,
            OutcomeKind::KeeperSave | OutcomeKind::GoalConceded
        ),
        "{:?}",
        r.outcome
    );
    for e in &m.events {
        assert!(
            !matches!(
                e.kind,
                MatchEventKind::ShotWide | MatchEventKind::ShotBlocked
            ),
            "{:?}",
            e.kind
        );
        if e.kind == MatchEventKind::PenaltyMissed {
            assert!(e.secondary.is_some(), "a missed penalty here is a save");
        }
    }
    let st = team_stats(m);
    let opp = &m.sides[m.protagonist_side.unwrap().other().idx()].stats;
    assert_eq!(opp.shots, 1);
    assert_eq!(
        opp.shots_on_target, 1,
        "the shot shown on target counts as such"
    );
    assert_eq!(st.saves, u32::from(r.outcome == OutcomeKind::KeeperSave));
}

#[test]
fn a_shot_shown_on_target_never_ends_wide() {
    type Gesture = fn(&QteSpec) -> QteInput;
    let inputs: [(&str, Gesture); 4] = [
        ("ideal", |sp| ideal_input(sp).unwrap()),
        ("late", |sp| match sp.defence {
            Some(DefenceCue::Save {
                aim_x,
                aim_y,
                flight_ms,
                ..
            }) => QteInput::Save {
                dive_x: aim_x,
                dive_y: aim_y,
                dive_ms: flight_ms as i32,
            },
            _ => unreachable!(),
        }),
        ("wrong side", |sp| match sp.defence {
            Some(DefenceCue::Save { aim_x, aim_y, .. }) => QteInput::Save {
                dive_x: 1.0 - aim_x,
                dive_y: aim_y,
                dive_ms: 100,
            },
            _ => unreachable!(),
        }),
        ("auto", |_| QteInput::Auto),
    ];
    for situation in [SituationKind::KeeperShot, SituationKind::PenaltyAgainst] {
        for (name, input) in inputs {
            let out = play(
                Position::Gk,
                situation,
                ActionKind::Dive,
                150,
                input,
                |m, r| {
                    assert_on_target_only(m, r);
                    // The result carries what was shown and where the ball went.
                    let f = r.finish.as_ref().expect("finish");
                    let cue = spec_cue(m);
                    assert_eq!((f.ball_x, f.ball_y), cue);
                },
            );
            assert!(!out.is_empty(), "{name}");
        }
    }
}

/// Aim of the shot cue still held by the session's pending view or last result.
fn spec_cue(m: &MatchSession) -> (f32, f32) {
    match m.last_result.as_ref().unwrap().finish.as_ref().unwrap().cue {
        DefenceCue::Save { aim_x, aim_y, .. } => (aim_x, aim_y),
        _ => unreachable!(),
    }
}

#[test]
fn let_my_player_execute_saves_like_the_automatic_keeper() {
    // Same sample of shots: "auto" on the shown cue, the automatic keeper
    // (no cue), and the ideal gesture. FOO-8 review: the cue was ignored and
    // the stop rate fell to 0.137 against 0.22.
    let n = 500;
    let auto = play(
        Position::Gk,
        SituationKind::KeeperShot,
        ActionKind::Dive,
        n,
        |_| QteInput::Auto,
        |_, _| {},
    );
    let s = state(3, Position::Gk);
    let mut baseline = Vec::new();
    for i in 0..n {
        let Some(mut m) = session(&s, i, Position::Gk) else {
            continue;
        };
        open(
            &mut m,
            &s.players,
            SituationKind::KeeperShot,
            ActionKind::Dive,
        );
        // Automatic simulation: no cue was ever staged.
        m.pending.as_mut().unwrap().view.qte = None;
        intervention::auto_resolve(&mut m, &s.players);
        baseline.push(m.last_result.clone().unwrap().outcome);
    }
    let ideal = play(
        Position::Gk,
        SituationKind::KeeperShot,
        ActionKind::Dive,
        n,
        |sp| ideal_input(sp).unwrap(),
        |_, _| {},
    );
    let (a, b, g) = (
        rate(&auto, |o| *o == OutcomeKind::KeeperSave),
        rate(&baseline, |o| *o == OutcomeKind::KeeperSave),
        rate(&ideal, |o| *o == OutcomeKind::KeeperSave),
    );
    println!("auto {a:.3} baseline {b:.3} ideal {g:.3}");
    assert!(a >= b - 0.03, "auto on the cue {a} vs automatic keeper {b}");
    assert!(
        a < g,
        "an ideal gesture beats the automatic keeper: {a} / {g}"
    );
}

#[test]
fn a_shot_that_beats_the_keeper_but_misses_the_frame_is_counted_and_never_saved() {
    use fl_simulation::match_engine::{ShotFate, ShotOrigin};
    let s = state(3, Position::Gk);
    for origin in [ShotOrigin::OpenPlay, ShotOrigin::Penalty] {
        let mut m = (0..40)
            .find_map(|i| session(&s, i, Position::Gk))
            .expect("on pitch");
        let side = m.protagonist_side.unwrap();
        let att = side.other();
        let shooter = m.sides[att.idx()].on_pitch[1].id;
        let goal = m.record_shot_as(att, shooter, None, 0.4, 1.0, origin, true, ShotFate::Missed);
        assert!(!goal, "a missed shot never scores, whatever p_goal");
        let st = &m.sides[att.idx()].stats;
        assert_eq!((st.shots, st.shots_on_target), (1, 0));
        assert!((st.xg - 0.4).abs() < 1e-6);
        assert_eq!(m.sides[side.idx()].stats.saves, 0, "no save credited");
        assert_eq!(m.lines[&shooter].shots, 1);
        assert_eq!(m.lines[&shooter].shots_on_target, 0);
        let kinds: Vec<_> = m.events.iter().map(|e| e.kind).collect();
        let miss = if origin == ShotOrigin::Penalty {
            MatchEventKind::PenaltyMissed
        } else {
            MatchEventKind::ShotWide
        };
        assert!(kinds.contains(&miss), "{kinds:?}");
        assert_eq!(
            kinds.contains(&MatchEventKind::BigChance),
            origin == ShotOrigin::OpenPlay
        );
        assert!(m
            .events
            .iter()
            .filter(|e| e.kind == miss)
            .all(|e| e.secondary.is_none()));
    }
}

#[test]
fn a_rush_out_beaten_by_the_gesture_is_never_a_save() {
    // Left too early: the attacker rounds or chips him. Counted as a shot,
    // goal or wide, and the keeper is never credited a save.
    let out = play(
        Position::Gk,
        SituationKind::KeeperOneOnOne,
        ActionKind::RushOut,
        200,
        |sp| match sp.defence {
            Some(DefenceCue::RushOut {
                attacker_x, depth, ..
            }) => QteInput::RushOut {
                keeper_x: closed_angle_x(attacker_x, depth),
                error_ms: -3 * sp.window_ms as i32,
            },
            _ => unreachable!(),
        },
        |m, r| {
            assert!(matches!(
                r.outcome,
                OutcomeKind::GoalConceded | OutcomeKind::Wide
            ));
            assert_eq!(team_stats(m).saves, 0);
            let opp = &m.sides[m.protagonist_side.unwrap().other().idx()].stats;
            assert_eq!(opp.shots, 1);
            assert_eq!(
                opp.shots_on_target,
                u32::from(r.outcome == OutcomeKind::GoalConceded)
            );
        },
    );
    assert!(out.contains(&OutcomeKind::Wide) && out.contains(&OutcomeKind::GoalConceded));
}

#[test]
fn rush_out_and_distribution_outcomes_follow_the_gesture() {
    // Late rush: the keeper takes the man, a penalty is given.
    let late = play(
        Position::Gk,
        SituationKind::KeeperOneOnOne,
        ActionKind::RushOut,
        120,
        |sp| match sp.defence {
            Some(DefenceCue::RushOut {
                attacker_x, depth, ..
            }) => QteInput::RushOut {
                keeper_x: closed_angle_x(attacker_x, depth),
                error_ms: 4 * sp.window_ms as i32,
            },
            _ => unreachable!(),
        },
        |m, _| {
            assert_eq!(team_stats(m).fouls, 1);
            assert!(m
                .events
                .iter()
                .any(|e| e.kind == MatchEventKind::PenaltyAwarded));
            // The foul chains on a penalty to face.
            let next = m.pending.as_ref().expect("penalty to face");
            assert_eq!(next.view.situation, SituationKind::PenaltyAgainst);
        },
    );
    assert!(late.iter().all(|o| *o == OutcomeKind::PenaltyConceded));
    let good = play(
        Position::Gk,
        SituationKind::KeeperOneOnOne,
        ActionKind::RushOut,
        300,
        |sp| ideal_input(sp).unwrap(),
        |_, _| {},
    );
    let saved = rate(&good, |o| *o != OutcomeKind::GoalConceded);
    assert!(saved > 0.3 && saved < 1.0, "rush-outs stop {saved}");

    let marked = play(
        Position::Gk,
        SituationKind::KeeperDistribution,
        ActionKind::LongKick,
        150,
        |sp| match &sp.defence {
            Some(DefenceCue::Distribution { targets, .. }) => {
                let i = targets.iter().position(|t| t.marked).unwrap_or(0);
                let t = &targets[i];
                QteInput::Distribution {
                    target: i as u8,
                    power: if t.marked { t.distance } else { 0.0 },
                }
            }
            _ => unreachable!(),
        },
        |m, _| {
            let st = team_stats(m);
            assert_eq!(st.passes, 1);
            assert_eq!(st.passes_completed, 0);
        },
    );
    assert!(marked.iter().all(|o| *o == OutcomeKind::LostBall));
    let free = play(
        Position::Gk,
        SituationKind::KeeperDistribution,
        ActionKind::QuickThrow,
        200,
        |sp| ideal_input(sp).unwrap(),
        |m, r| {
            if r.outcome != OutcomeKind::LostBall {
                assert_eq!(team_stats(m).passes_completed, 1);
            }
        },
    );
    let kept = rate(&free, |o| *o != OutcomeKind::LostBall);
    assert!(kept > 0.5, "good throws keep the ball {kept}");
}

#[test]
fn let_my_player_execute_still_works_on_gestures() {
    for (pos, situation, action, _) in CASES {
        let out = play(
            pos,
            situation,
            action,
            30,
            |_| QteInput::Auto,
            |_, r| {
                // The result always carries the cue that was played, with a
                // verdict that imposed nothing (the engine played).
                let f = r.finish.as_ref().expect("finish");
                assert_eq!(f.verdict, Verdict::Play);
                assert_eq!((f.gesture_x, f.gesture_y), (None, None));
            },
        );
        assert!(!out.is_empty());
    }
}
