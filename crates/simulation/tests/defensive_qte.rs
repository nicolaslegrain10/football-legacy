//! FOO-8: defensive and goalkeeper gesture QTEs (tackle, interception,
//! aerial duel, save, rush-out, distribution). Cues are drawn by the engine,
//! the UI only sends raw measurements, and the gesture can impose a foul or
//! a failure but never guarantees a success.

use fl_domain::contracts::Command;
use fl_domain::matchday::*;
use fl_domain::player::Position;
use fl_simulation::autoplay::default_input;
use fl_simulation::data::GameData;
use fl_simulation::defensive_qte::{ideal_input, reading, Verdict};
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
    Some(m)
}

fn open(m: &mut MatchSession, players: &Players, situation: SituationKind, action: ActionKind) {
    let side = m.protagonist_side.unwrap();
    m.open_intervention(
        situation,
        side,
        players,
        None,
        &GameData::embedded().balancing,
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
        defence: Some(cue),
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
            attacker_x: 0.4,
            touch_ms: 1100,
        },
    );
    let r = |offset, error_ms| read(&sp, QteInput::RushOut { offset, error_ms });
    let (q, v) = r(0.0, 0);
    assert!(q > 0.95 && v == Verdict::Play);
    assert!(r(0.3, 0).0 < q, "angle half open");
    assert_eq!(r(0.0, 300).1, Verdict::Foul, "late: takes the man");
    assert_eq!(r(0.0, 1500).1, Verdict::Beaten, "never came out");
    assert_eq!(r(0.0, -260).1, Verdict::Beaten, "early: chipped or rounded");
    assert_eq!(r(0.9, 0).1, Verdict::Beaten, "near post open");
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
    // A late dive is beaten but the shot can still miss: failure is not always a goal.
    let conceded = rate(&late, |o| *o == OutcomeKind::GoalConceded);
    assert!(
        conceded > 0.3 && conceded < 1.0,
        "late dives concede {conceded}"
    );
}

#[test]
fn rush_out_and_distribution_outcomes_follow_the_gesture() {
    // Late rush: the keeper takes the man, a penalty is given.
    let late = play(
        Position::Gk,
        SituationKind::KeeperOneOnOne,
        ActionKind::RushOut,
        120,
        |sp| QteInput::RushOut {
            offset: 0.0,
            error_ms: 4 * sp.window_ms as i32,
        },
        |m, _| {
            assert_eq!(team_stats(m).fouls, 1);
            assert!(m
                .events
                .iter()
                .any(|e| e.kind == MatchEventKind::PenaltyAwarded));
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
        let out = play(pos, situation, action, 30, |_| QteInput::Auto, |_, _| {});
        assert!(!out.is_empty());
    }
}
