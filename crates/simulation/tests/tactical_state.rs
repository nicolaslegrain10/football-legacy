//! Shared tactical state (FOO-9): what the player is shown comes from the
//! same state the engine resolves, across seeds, with score and statistics
//! staying tied to simulated events.

use fl_domain::contracts::Command;
use fl_domain::matchday::*;
use fl_domain::player::Position;
use fl_simulation::autoplay::default_input;
use fl_simulation::intervention;
use fl_simulation::match_engine::MatchSession;
use fl_simulation::state::GameState;
use fl_simulation::tactical_state::TacticalState;
use fl_simulation::Engine;

type Seen = Vec<(SituationKind, TacticalState, Vec<ContextTag>)>;

fn state(seed: u32, pos: Position) -> GameState {
    let mut input = default_input(seed, pos);
    input.settings.auto_qte = false;
    let mut e = Engine::new();
    e.apply(&Command::NewCareer { input }).unwrap();
    let mut s = e.state.unwrap();
    let p = s.players.get_mut(&s.career.player).unwrap();
    p.state.form = 95.0;
    p.state.coach_confidence = 95.0;
    s
}

fn new_match(s: &GameState, seed: u64) -> MatchSession {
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
        45,
    )
}

/// Plays a whole match, letting the engine resolve each intervention, and
/// returns every tactical state seen with its situation and view tags.
fn play(s: &GameState, seed: u64) -> (MatchSession, Seen) {
    let mut m = new_match(s, seed);
    let mut seen = Vec::new();
    for _ in 0..1000 {
        m.run(&s.players);
        if m.finished {
            break;
        }
        let p = m
            .pending
            .clone()
            .expect("run stops on a pending intervention");
        seen.push((p.view.situation, p.tactical.clone(), p.view.tags.clone()));
        intervention::auto_resolve(&mut m, &s.players);
    }
    assert!(m.finished, "match did not finish");
    (m, seen)
}

fn is_match_tag(t: ContextTag) -> bool {
    use ContextTag::*;
    matches!(
        t,
        Tired | LateInGame | TeamLosing | TeamWinning | WeakFoot | CrowdPressure
    )
}

#[test]
fn the_tags_shown_come_from_the_state_across_seeds() {
    let mut moments = 0;
    for (n, pos) in [Position::St, Position::Cb, Position::Gk, Position::Cm]
        .into_iter()
        .enumerate()
    {
        let s = state(11 + n as u32, pos);
        for seed in 0..12u64 {
            let (_, seen) = play(&s, seed);
            for (situation, ts, tags) in seen {
                moments += 1;
                // The spatial tags of the view are exactly those of the state.
                let from_state = ts.tags(situation);
                let mut shown: Vec<_> =
                    tags.iter().copied().filter(|t| !is_match_tag(*t)).collect();
                let mut expected = from_state.clone();
                shown.sort_by_key(|t| format!("{t:?}"));
                expected.sort_by_key(|t| format!("{t:?}"));
                assert_eq!(shown, expected, "{situation:?} seed {seed}");
                // Bounds of the abstract state.
                assert!((0.0..=1.0).contains(&ts.pressure));
                assert!((0.0..=1.0).contains(&ts.space));
                assert!((0.0..=1.0).contains(&ts.angle));
                assert!(ts.mate_calls <= 3 && ts.cover <= 2 && ts.box_crowd <= 8);
                // A defensive situation is lived while the opposition attacks.
                let me = m_side(&s);
                if let Some(me) = me {
                    assert_eq!(
                        ts.attacking == me,
                        !situation.is_defensive(),
                        "{situation:?} seed {seed}"
                    );
                }
            }
        }
    }
    assert!(moments > 100, "only {moments} moments checked");
}

/// Side of the character in the first fixture of his club.
fn m_side(s: &GameState) -> Option<Side> {
    new_match(s, 0).protagonist_side
}

#[test]
fn score_events_and_statistics_stay_tied_across_seeds() {
    let s = state(5, Position::St);
    for seed in [42u64, 7, 99, 1, 2, 3] {
        let (m, _) = play(&s, seed);
        let r = m.report();
        for (side, st, goals) in [
            (Side::Home, &r.home_stats, r.home_goals),
            (Side::Away, &r.away_stats, r.away_goals),
        ] {
            let ev_goals = r
                .events
                .iter()
                .filter(|e| {
                    e.side == side
                        && matches!(e.kind, MatchEventKind::Goal | MatchEventKind::PenaltyGoal)
                })
                .count();
            assert_eq!(ev_goals, goals as usize, "seed {seed} {side:?}");
            assert!(goals as u32 <= st.shots_on_target && st.shots_on_target <= st.shots);
            assert!(st.passes_completed <= st.passes && st.duels_won <= st.duels);
        }
        // A QTE that scored is backed by a goal event of the character.
        let scored = m
            .results
            .iter()
            .filter(|x| x.outcome == OutcomeKind::Goal)
            .count();
        let my_goals = r
            .events
            .iter()
            .filter(|e| {
                e.by_protagonist
                    && matches!(e.kind, MatchEventKind::Goal | MatchEventKind::PenaltyGoal)
            })
            .count();
        assert!(scored <= my_goals, "seed {seed}: {scored} vs {my_goals}");
    }
}

#[test]
fn the_state_is_deterministic_for_a_seed() {
    let s = state(5, Position::St);
    for seed in [42u64, 7, 99] {
        let a = play(&s, seed).1;
        let b = play(&s, seed).1;
        assert_eq!(a, b, "seed {seed}");
    }
}

#[test]
fn a_state_built_from_tags_gives_them_back() {
    use ContextTag::*;
    for tags in [
        vec![DefenderClosing, TeammateRunning, KeeperOffLine],
        vec![TightAngle, OpenSpace, HighDefensiveLine],
        vec![AttackerFast, CoverBehind, CrowdedBox, ShooterCloseRange],
        vec![NoCover, WeakFoot],
        vec![],
    ] {
        let mut got = TacticalState::with_tags(&tags).tags_any();
        for t in &tags {
            assert!(got.contains(t), "{t:?} lost in {tags:?}");
        }
        got.retain(|t| !tags.contains(t));
        // The neutral state has one covering defender: no cover tag at all.
        assert!(got.is_empty(), "extra tags {got:?} for {tags:?}");
    }
}

#[test]
fn chance_quality_follows_keeper_angle_and_pressure() {
    let base = TacticalState::default();
    let off = TacticalState {
        keeper_off_line: true,
        ..base.clone()
    };
    let wide = TacticalState {
        angle: 0.1,
        ..base.clone()
    };
    let smothered = TacticalState {
        pressure: 1.0,
        ..base.clone()
    };
    assert!(off.xg_multiplier() > base.xg_multiplier());
    assert!(wide.xg_multiplier() < base.xg_multiplier());
    assert!(smothered.xg_multiplier() < base.xg_multiplier());
}
