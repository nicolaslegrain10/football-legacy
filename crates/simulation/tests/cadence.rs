//! QTE cadence (FOO-5): about 10 QTEs per 90 minutes on the pitch, spread over
//! the match, never outside the character's time on the pitch, for every
//! position, in manual and automatic modes.

use fl_domain::contracts::Command;
use fl_domain::matchday::*;
use fl_domain::player::Position;
use fl_domain::PlayerId;
use fl_simulation::autoplay::default_input;
use fl_simulation::intervention::{self, qte_for};
use fl_simulation::match_engine::{MatchSession, Players};
use fl_simulation::rng::Rng;
use fl_simulation::{Engine, GameState};

const POSITIONS: [Position; 8] = [
    Position::St,
    Position::W,
    Position::Am,
    Position::Cm,
    Position::Dm,
    Position::Fb,
    Position::Cb,
    Position::Gk,
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Driver {
    /// Accessibility mode: the engine decides and executes.
    Auto,
    /// Human-like: always picks an action with a QTE and plays it well.
    QteFirst,
    /// Sometimes picks actions without QTE (they must not count), never
    /// twice in a row.
    Mixed,
    /// Refuses twice in a row before every QTE (when it can).
    Refuses,
}

fn state_at(seed: u32, pos: Position, starter: bool) -> GameState {
    let mut input = default_input(seed, pos);
    input.settings.auto_qte = false;
    let mut e = Engine::new();
    e.apply(&Command::NewCareer { input }).unwrap();
    let mut s = e.state.unwrap();
    let me = s.career.player;
    let p = s.players.get_mut(&me).unwrap();
    if starter {
        p.state.form = 95.0;
        p.state.coach_confidence = 95.0;
    } else {
        p.state.form = 5.0;
        p.state.coach_confidence = 5.0;
    }
    s
}

fn new_match(s: &GameState, seed: u64, half: u8, auto: bool) -> MatchSession {
    let f = s
        .competition
        .fixtures
        .iter()
        .find(|f| f.home == s.club || f.away == s.club)
        .unwrap()
        .clone();
    let home = s.club_by_id(f.home).clone();
    let away = s.club_by_id(f.away).clone();
    let mut settings = s.career.settings.clone();
    settings.auto_qte = auto;
    MatchSession::new(
        seed,
        &f,
        &home,
        &away,
        &s.players,
        Some(s.career.player),
        &settings,
        half,
    )
}

fn qte_input(spec: &QteSpec) -> QteInput {
    match spec.kind {
        QteKind::Timing => QteInput::Timing { error_ms: 10 },
        QteKind::Direction => QteInput::Direction {
            zone: 0,
            offset: 0.1,
        },
        QteKind::Sequence => QteInput::Sequence {
            correct: spec.sequence.len() as u8,
            total: spec.sequence.len() as u8,
            elapsed_ms: 100,
        },
        QteKind::Power => QteInput::Power {
            power: spec.target_power,
        },
        QteKind::Strike => QteInput::Strike {
            aim_x: 0.12,
            aim_y: 0.7,
            power: spec.target_power,
        },
        QteKind::Contact => QteInput::Contact {
            error_ms: 10,
            aim_x: 0.15,
        },
        QteKind::Penalty => QteInput::Penalty {
            aim_x: 0.12,
            aim_y: 0.3,
            power: spec.target_power,
            still_ms: 0,
        },
        QteKind::Dribble | QteKind::Pass | QteKind::Control => field_qte_perfect_input(spec),
        _ => fl_simulation::defensive_qte::ideal_input(spec).expect("gesture cue"),
    }
}

/// Ideal raw measurement for a dribble, pass or control QTE.
fn field_qte_perfect_input(spec: &QteSpec) -> QteInput {
    match spec.cue.clone().expect("gesture QTE carries a cue") {
        GestureCue::Dribble { defender_side, .. } => QteInput::Dribble {
            side: -defender_side,
            reaction_ms: 120,
        },
        GestureCue::Pass {
            mate_from,
            mate_speed,
            ..
        } => {
            let power = spec.target_power;
            let release_ms = 0;
            let t = (release_ms as f32 + intervention::pass_travel_ms(power)) / 1000.0;
            QteInput::Pass {
                aim: (mate_from + mate_speed * t).min(1.0),
                power,
                release_ms,
            }
        }
        GestureCue::Control {
            ball_height,
            ball_pace,
            pressure_side,
            ..
        } => QteInput::Control {
            error_ms: 10,
            cushion: intervention::ideal_cushion(ball_height, ball_pace),
            turn: if pressure_side == 0 {
                1
            } else {
                -pressure_side
            },
        },
    }
}

/// Plays a whole match with the given driver. Panics if an intervention is
/// ever pending while the character is off the pitch.
fn play(m: &mut MatchSession, players: &Players, driver: Driver, seed: u64) {
    let mut rng = Rng::stream(seed, "test-driver", &[]);
    let mut refused = 0;
    for _ in 0..1000 {
        m.run(players);
        if m.finished {
            return;
        }
        let p = m
            .pending
            .clone()
            .expect("run stops on a pending intervention");
        assert!(m.protagonist_on_pitch(), "intervention while off the pitch");
        let with_qte: Vec<ActionKind> = p
            .view
            .choices
            .iter()
            .filter(|c| c.qte.is_some())
            .map(|c| c.action)
            .collect();
        let without: Vec<ActionKind> = p
            .view
            .choices
            .iter()
            .filter(|c| c.qte.is_none())
            .map(|c| c.action)
            .collect();
        let action = match driver {
            // Declines now and then, but not twice in a row.
            Driver::Mixed if !without.is_empty() && !m.qte_overdue() && rng.chance(0.35) => {
                *rng.pick(&without).unwrap()
            }
            Driver::Refuses if !without.is_empty() && refused < 2 => {
                refused += 1;
                *rng.pick(&without).unwrap()
            }
            _ => {
                refused = 0;
                *rng.pick(&with_qte).unwrap_or(&p.view.choices[0].action)
            }
        };
        if intervention::choose(m, action, players).unwrap() {
            let spec = m.pending.as_ref().unwrap().view.qte.clone().unwrap();
            intervention::submit(m, &qte_input(&spec), players).unwrap();
        }
    }
    panic!("match did not finish");
}

fn qte_results(m: &MatchSession) -> Vec<&InterventionResult> {
    m.results
        .iter()
        .filter(|r| qte_for(r.action).is_some())
        .collect()
}

/// Minutes during which the character was on the pitch, from the events.
fn presence(m: &MatchSession, me: PlayerId) -> Option<(u8, u8)> {
    let started = m.lineup.home.contains(&me) || m.lineup.away.contains(&me);
    let entered = if started {
        0
    } else {
        m.events
            .iter()
            .find(|e| e.kind == MatchEventKind::Substitution && e.player == Some(me))?
            .minute
    };
    let left = m
        .events
        .iter()
        .find(|e| {
            (e.kind == MatchEventKind::Substitution && e.secondary == Some(me))
                || (e.kind == MatchEventKind::RedCard && e.player == Some(me))
        })
        .map(|e| e.minute)
        .unwrap_or(m.total_minutes);
    Some((entered, left))
}

fn played_whole_match(m: &MatchSession, me: PlayerId) -> bool {
    presence(m, me) == Some((0, m.total_minutes))
}

fn assert_stats_coherent(m: &MatchSession) {
    let r = m.report();
    for (side, st, goals) in [
        (Side::Home, &r.home_stats, r.home_goals),
        (Side::Away, &r.away_stats, r.away_goals),
    ] {
        assert!(st.shots_on_target <= st.shots);
        assert!(goals as u32 <= st.shots_on_target);
        assert!(st.passes_completed <= st.passes);
        assert!(st.duels_won <= st.duels);
        let line_goals: u32 = r
            .lines
            .iter()
            .filter(|l| l.side == Some(side))
            .map(|l| l.goals as u32)
            .sum();
        assert_eq!(line_goals, goals as u32);
        let ev_goals = r
            .events
            .iter()
            .filter(|e| {
                e.side == side
                    && matches!(e.kind, MatchEventKind::Goal | MatchEventKind::PenaltyGoal)
            })
            .count();
        assert_eq!(ev_goals, goals as usize);
    }
    for l in &r.lines {
        assert!(l.shots_on_target <= l.shots);
        assert!(l.goals <= l.shots_on_target);
        assert!((3.0..=10.0).contains(&l.rating));
    }
}

#[test]
fn ten_qtes_in_a_full_standard_match_for_every_position() {
    for driver in [Driver::QteFirst, Driver::Auto, Driver::Mixed] {
        // 9-minute slices of the match, over every position.
        let mut buckets = [0u32; 10];
        let mut all_full = 0;
        for pos in POSITIONS {
            let s = state_at(11, pos, true);
            let me = s.career.player;
            let mut full = 0;
            let mut first_half = 0usize;
            for seed in 0..48u64 {
                let mut m = new_match(&s, seed, 45, driver == Driver::Auto);
                play(&mut m, &s.players, driver, seed);
                assert_stats_coherent(&m);
                let qtes = qte_results(&m);
                assert!(qtes.len() as u8 <= m.qte_target());
                assert_eq!(m.qte_played as usize, qtes.len());
                if !played_whole_match(&m, me) {
                    continue;
                }
                full += 1;
                assert_eq!(m.qte_target(), 10);
                assert_eq!(
                    qtes.len(),
                    10,
                    "{driver:?} {pos:?} seed {seed}: {:?}",
                    qtes.iter().map(|r| r.minute).collect::<Vec<_>>()
                );
                let minutes: Vec<u8> = qtes.iter().map(|r| r.minute).collect();
                let h1 = minutes.iter().filter(|x| **x <= 45).count();
                assert!(
                    (3..=7).contains(&h1),
                    "{pos:?} seed {seed}: unbalanced halves {minutes:?}"
                );
                first_half += h1;
                for x in &minutes {
                    buckets[((*x as usize).saturating_sub(1) / 9).min(9)] += 1;
                }
                // No long silence: at most ~3 windows (27 min) between two QTEs.
                // A chain may use the next window in advance (two QTEs at 46),
                // so the following deadline is up to 2.5 windows away, plus the
                // wait for a possession (FOO-9: seed 24, 46 -> 72).
                let mut prev = 0u8;
                for x in minutes.iter().chain(std::iter::once(&90)) {
                    assert!(
                        x - prev <= 27,
                        "{pos:?} seed {seed}: gap {prev}->{x} in {minutes:?}"
                    );
                    prev = *x;
                }
            }
            assert!(full >= 8, "{driver:?} {pos:?}: only {full} full matches");
            all_full += full;
            let avg_first_half = first_half as f32 / full as f32;
            assert!(
                (4.0..=6.0).contains(&avg_first_half),
                "{driver:?} {pos:?}: {avg_first_half} QTEs per first half"
            );
        }
        // Spread over the match: about one QTE per 9-minute slice.
        assert!(
            buckets
                .iter()
                .all(|b| (0.7..=1.3).contains(&(*b as f32 / all_full as f32))),
            "{driver:?}: slices {buckets:?} over {all_full} matches"
        );
    }
}

#[test]
fn situations_follow_the_position_and_are_not_all_shots() {
    let shots = [
        ActionKind::Shoot,
        ActionKind::FirstTimeShot,
        ActionKind::ControlAndShoot,
        ActionKind::Header,
        ActionKind::PenaltyKick,
    ];
    for pos in POSITIONS {
        let s = state_at(5, pos, true);
        let me = s.career.player;
        let (mut total, mut shot_count, mut goals) = (0usize, 0usize, 0u32);
        let mut kinds = std::collections::BTreeSet::new();
        for seed in 0..12u64 {
            let mut m = new_match(&s, seed, 45, true);
            play(&mut m, &s.players, Driver::Auto, seed);
            for r in qte_results(&m) {
                total += 1;
                kinds.insert(format!("{:?}", r.situation));
                if shots.contains(&r.action) {
                    shot_count += 1;
                }
                if pos == Position::Gk {
                    assert!(r.situation.is_defensive(), "keeper got {:?}", r.situation);
                }
            }
            goals += m
                .report()
                .lines
                .iter()
                .find(|l| l.player == me)
                .map(|l| l.goals as u32)
                .unwrap_or(0);
        }
        assert!(total > 0);
        assert!(kinds.len() >= 3, "{pos:?}: situations {kinds:?}");
        let shot_share = shot_count as f32 / total as f32;
        assert!(shot_share < 0.8, "{pos:?}: {shot_share} of QTEs are shots");
        // Ten QTEs never mean ten goals.
        assert!(
            (goals as f32 / 12.0) < 2.5,
            "{pos:?}: {goals} goals in 12 matches"
        );
        if pos == Position::Gk {
            assert_eq!(shot_count, 0);
        }
    }
}

#[test]
fn youth_matches_scale_with_their_length() {
    for (half, expected) in [(35u8, 8u8), (40, 9)] {
        let s = state_at(21, Position::Cm, true);
        let me = s.career.player;
        let mut checked = 0;
        for seed in 0..10u64 {
            let mut m = new_match(&s, seed, half, true);
            play(&mut m, &s.players, Driver::Auto, seed);
            if played_whole_match(&m, me) {
                checked += 1;
                assert_eq!(m.qte_target(), expected);
                assert_eq!(qte_results(&m).len(), expected as usize, "seed {seed}");
            }
        }
        assert!(checked >= 5);
    }
}

#[test]
fn no_qte_outside_the_time_on_the_pitch() {
    let mut subs_in = 0;
    let mut subbed_off = 0;
    for pos in POSITIONS {
        for starter in [true, false] {
            let s = state_at(31, pos, starter);
            let me = s.career.player;
            for seed in 0..10u64 {
                let mut m = new_match(&s, seed, 45, false);
                play(&mut m, &s.players, Driver::QteFirst, seed);
                let Some((entered, left)) = presence(&m, me) else {
                    // Never came on: no intervention at all.
                    assert!(m.results.is_empty(), "{pos:?}: intervened from the bench");
                    assert_eq!(m.qte_target(), 0);
                    continue;
                };
                if entered > 0 {
                    subs_in += 1;
                    // Target proportional to the time left when he came on.
                    let expected = ((m.total_minutes - entered) as f32 / 9.0).round() as i32;
                    assert!(
                        (m.qte_target() as i32 - expected).abs() <= 1,
                        "came on at {entered}: target {}",
                        m.qte_target()
                    );
                }
                if left < m.total_minutes {
                    subbed_off += 1;
                }
                for r in &m.results {
                    assert!(
                        r.minute >= entered.max(1) && r.minute <= left,
                        "{pos:?} seed {seed}: intervention at {} outside {entered}..{left}",
                        r.minute
                    );
                }
                if left == m.total_minutes {
                    assert_eq!(qte_results(&m).len() as u8, m.qte_target());
                }
            }
        }
    }
    assert!(subs_in > 0, "no substitute appearance sampled");
    assert!(subbed_off > 0, "no early exit sampled");
}

#[test]
fn choices_without_qte_do_not_count() {
    let s = state_at(41, Position::W, true);
    let me = s.career.player;
    let mut extra = 0;
    for seed in 0..10u64 {
        let mut m = new_match(&s, seed, 45, false);
        play(&mut m, &s.players, Driver::Mixed, seed);
        let qtes = qte_results(&m).len();
        extra += m.results.len() - qtes;
        if played_whole_match(&m, me) {
            assert_eq!(qtes, 10);
        }
    }
    assert!(
        extra > 0,
        "the mixed driver never chose an action without QTE"
    );
}

#[test]
fn cadence_is_deterministic() {
    let s = state_at(51, Position::St, true);
    let run = |driver| {
        let mut m = new_match(&s, 77, 45, driver == Driver::Auto);
        play(&mut m, &s.players, driver, 77);
        (m.results.clone(), m.goals, m.events.len())
    };
    for d in [Driver::Auto, Driver::Mixed] {
        assert_eq!(run(d), run(d));
    }
}

#[test]
fn matches_without_the_character_are_unchanged_by_the_cadence() {
    // NPC-only matches never build a plan nor draw from the cadence stream:
    // score and events are frozen (same values on `main` before the cadence).
    let s = state_at(61, Position::St, true);
    let f = s.competition.fixtures[0].clone();
    let home = s.club_by_id(f.home).clone();
    let away = s.club_by_id(f.away).clone();
    let mut m = MatchSession::new(
        3,
        &f,
        &home,
        &away,
        &s.players,
        None,
        &Default::default(),
        35,
    );
    m.run(&s.players);
    assert!(m.qte_plan.is_none());
    assert!(m.results.is_empty());
    // FNV-1a fingerprint of the score and of every event.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in format!("{:?}{:?}", m.goals, m.events).bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    assert_eq!(
        (m.goals, m.events.len(), h),
        FROZEN_NPC_MATCH,
        "an NPC-only match changed: the cadence must not touch it"
    );
}

/// (score, number of events, fingerprint) of the NPC-only match above.
const FROZEN_NPC_MATCH: ([u8; 2], usize, u64) = ([2, 0], 45, 15602193316696829479);

#[test]
fn the_character_never_takes_a_penalty_without_a_qte() {
    // He is the designated taker (Penalties 99) but may have no QTE credit
    // left: a teammate must take it then, never him without a QTE.
    let (mut taken, mut with_qte) = (0, 0);
    for driver in [Driver::QteFirst, Driver::Auto] {
        let mut s = state_at(71, Position::St, true);
        let me = s.career.player;
        s.players
            .get_mut(&me)
            .unwrap()
            .attributes
            .set(fl_domain::Attr::Penalties, 99.0);
        for seed in 0..150u64 {
            let mut m = new_match(&s, seed, 45, driver == Driver::Auto);
            play(&mut m, &s.players, driver, seed);
            let by_me = m
                .events
                .iter()
                .filter(|e| {
                    matches!(
                        e.kind,
                        MatchEventKind::PenaltyGoal | MatchEventKind::PenaltyMissed
                    ) && e.player == Some(me)
                })
                .count();
            let played = m
                .results
                .iter()
                .filter(|r| r.situation == SituationKind::Penalty)
                .count();
            assert_eq!(by_me, played, "{driver:?} seed {seed}: penalty without QTE");
            taken += by_me;
            with_qte += played;
        }
    }
    assert!(taken > 0 && with_qte == taken, "no penalty sampled");
}

#[test]
fn refusals_do_not_use_up_the_qte_cap() {
    // Two refusals before each QTE: the safety cap bears on the QTEs only.
    let mut full = 0;
    for pos in [Position::St, Position::W, Position::Cm, Position::Cb] {
        let s = state_at(81, pos, true);
        let me = s.career.player;
        for seed in 0..12u64 {
            let mut m = new_match(&s, seed, 45, false);
            play(&mut m, &s.players, Driver::Refuses, seed);
            if played_whole_match(&m, me) {
                full += 1;
                assert_eq!(
                    qte_results(&m).len(),
                    10,
                    "{pos:?} seed {seed}: {} choices, {} QTEs",
                    m.results.len(),
                    qte_results(&m).len()
                );
            }
        }
    }
    assert!(full >= 10, "only {full} full matches sampled");
}

#[test]
fn the_displayed_target_follows_the_character_off_the_pitch() {
    let mut exits = 0;
    for pos in POSITIONS {
        let s = state_at(91, pos, true);
        let me = s.career.player;
        for seed in 0..12u64 {
            let mut m = new_match(&s, seed, 45, true);
            play(&mut m, &s.players, Driver::Auto, seed);
            let Some((_, left)) = presence(&m, me) else {
                continue;
            };
            if left < m.total_minutes {
                exits += 1;
                assert_eq!(
                    m.qte_target(),
                    m.qte_played,
                    "{pos:?} seed {seed}: left at {left}, {}/{}",
                    m.qte_played,
                    m.qte_target()
                );
            }
        }
    }
    assert!(exits > 0, "no early exit sampled");
}

#[test]
fn the_character_does_not_take_simulated_open_play_shots_outside_qte_windows() {
    let (mut teammates_shots, mut character_shots) = (0, 0);
    for driver in [Driver::Auto, Driver::QteFirst] {
        for pos in [Position::St, Position::W] {
            let s = state_at(71, pos, true);
            let me = s.career.player;
            for seed in 0..60 {
                let mut m = new_match(&s, seed, 45, driver == Driver::Auto);
                play(&mut m, &s.players, driver, seed);
                for e in m.events.iter().filter(|e| {
                    matches!(
                        e.kind,
                        MatchEventKind::Goal
                            | MatchEventKind::ShotSaved
                            | MatchEventKind::ShotWide
                            | MatchEventKind::ShotBlocked
                    )
                }) {
                    if e.player == Some(me) {
                        character_shots += 1;
                        assert!(e.by_protagonist, "{driver:?} {pos:?} seed {seed}: {e:?}");
                    } else {
                        teammates_shots += 1;
                    }
                }
            }
        }
    }
    assert!(
        teammates_shots > 0 && character_shots > 0,
        "test must sample both paths"
    );
}
