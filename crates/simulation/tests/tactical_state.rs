//! Shared tactical state (FOO-9): what the player is shown comes from the
//! same state the engine stages and resolves, across seeds, with score and
//! statistics staying tied to simulated events.

use fl_domain::contracts::Command;
use fl_domain::matchday::*;
use fl_domain::player::{Foot, Position};
use fl_simulation::autoplay::default_input;
use fl_simulation::data::GameData;
use fl_simulation::intervention::{self, PendingIntervention};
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

fn with_foot(mut s: GameState, foot: Foot) -> GameState {
    let me = s.career.player;
    s.players.get_mut(&me).unwrap().foot = foot;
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
        seen.push((p.view.situation, p.state(), p.view.tags.clone()));
        intervention::auto_resolve(&mut m, &s.players);
    }
    assert!(m.finished, "match did not finish");
    (m, seen)
}

/// Opens `situation` for the character in a fresh session.
fn open(s: &GameState, seed: u64, situation: SituationKind) -> Option<MatchSession> {
    let mut m = new_match(s, seed);
    if !m.protagonist_on_pitch() {
        return None;
    }
    let side = m.protagonist_side.unwrap();
    m.open_intervention(
        situation,
        side,
        &s.players,
        None,
        &GameData::embedded().balancing,
    );
    Some(m)
}

fn pending(m: &MatchSession) -> &PendingIntervention {
    m.pending.as_ref().unwrap()
}

const STAGED: [SituationKind; 6] = [
    SituationKind::EdgeOfBox,
    SituationKind::InBoxChance,
    SituationKind::Counterattack,
    SituationKind::AttackerDribbling,
    SituationKind::ThroughBallDefence,
    SituationKind::CrossIncoming,
];

#[test]
fn the_cues_follow_the_tags_and_the_presser_shown_across_seeds() {
    let mut staged = 0;
    for (career, foot) in [(11u32, Foot::Both), (12, Foot::Right), (13, Foot::Left)] {
        let s = with_foot(state(career, Position::St), foot);
        for seed in 0..25u64 {
            for situation in STAGED {
                let Some(probe) = open(&s, seed, situation) else {
                    continue;
                };
                let actions: Vec<ActionKind> = pending(&probe)
                    .view
                    .choices
                    .iter()
                    .filter(|c| c.qte.is_some())
                    .map(|c| c.action)
                    .collect();
                for action in actions {
                    let mut m = open(&s, seed, situation).unwrap();
                    let (tags, ts) = (pending(&m).view.tags.clone(), pending(&m).state());
                    assert_eq!(tags_spatial(&tags), ts.tags(situation), "{situation:?}");
                    intervention::choose(&mut m, action, &s.players).unwrap();
                    let spec = pending(&m).view.qte.clone().unwrap();
                    staged += 1;
                    // The weak foot of a cue is the weak foot shown: never for
                    // a two-footed player nor outside the shooting situations.
                    let weak_shown = tags.contains(&ContextTag::WeakFoot);
                    if foot == Foot::Both
                        || !matches!(
                            situation,
                            SituationKind::EdgeOfBox | SituationKind::InBoxChance
                        )
                    {
                        assert!(!weak_shown, "{situation:?} {foot:?} seed {seed}");
                    }
                    match (&spec.cue, &spec.defence) {
                        (Some(GestureCue::Pass { weak_foot, .. }), _)
                        | (Some(GestureCue::Control { weak_foot, .. }), _) => {
                            assert_eq!(*weak_foot, weak_shown, "{situation:?} seed {seed}");
                        }
                        _ => {}
                    }
                    if let Some(GestureCue::Dribble { defender_side, .. }) = &spec.cue {
                        if ts.pressure_side != 0 {
                            assert_eq!(*defender_side, ts.pressure_side);
                        }
                    }
                    if let Some(GestureCue::Control { pressure_side, .. }) = &spec.cue {
                        if tags.contains(&ContextTag::DefenderClosing) {
                            assert_eq!(*pressure_side, ts.pressure_side);
                        }
                    }
                    if let Some(DefenceCue::Tackle { attacker_side, .. }) = &spec.defence {
                        if ts.pressure_side != 0 {
                            assert_eq!(*attacker_side, ts.pressure_side);
                        }
                    }
                }
            }
        }
    }
    assert!(staged > 300, "only {staged} cues checked");
}

/// Spatial tags of a view: the match tags (fatigue, score, foot, stakes) are
/// not part of the state.
fn tags_spatial(tags: &[ContextTag]) -> Vec<ContextTag> {
    use ContextTag::*;
    tags.iter()
        .copied()
        .filter(|t| {
            !matches!(
                t,
                Tired | LateInGame | TeamLosing | TeamWinning | WeakFoot | CrowdPressure
            )
        })
        .collect()
}

#[test]
fn tag_frequencies_stay_those_of_the_independent_draws() {
    use ContextTag::*;
    use SituationKind::*;
    // Frequencies of the engine before the shared state, per situation.
    let expected: [(SituationKind, ContextTag, f32); 17] = [
        (EdgeOfBox, DefenderClosing, 0.5),
        (EdgeOfBox, TeammateRunning, 0.45),
        (EdgeOfBox, KeeperOffLine, 0.12),
        (EdgeOfBox, OpenSpace, 0.25),
        (InBoxChance, DefenderClosing, 0.55),
        (InBoxChance, TeammateRunning, 0.4),
        (InBoxChance, TightAngle, 0.25),
        (InBoxChance, KeeperOffLine, 0.2),
        (Counterattack, OpenSpace, 0.7),
        (Counterattack, TeammateRunning, 0.5),
        (Counterattack, HighDefensiveLine, 0.5),
        (Counterattack, KeeperOffLine, 0.15),
        (CrossIncoming, DefenderClosing, 0.5),
        (AttackerDribbling, AttackerFast, 0.35),
        (AttackerDribbling, CoverBehind, 0.4),
        (AerialDuel, CrowdedBox, 0.5),
        (ShotToBlock, ShooterCloseRange, 0.35),
    ];
    let mut counts = vec![0u32; expected.len()];
    let mut total = 0u32;
    for career in [21u32, 22, 23, 24] {
        let s = state(career, Position::St);
        // A match seed per career: the draws depend on it, not on the career.
        let m = new_match(&s, u64::from(career));
        let side = m.protagonist_side.unwrap();
        for id in 0..500u32 {
            total += 1;
            for (i, (situation, tag, _)) in expected.iter().enumerate() {
                let ts = TacticalState::derive(&m, id, *situation, side);
                if ts.tags(*situation).contains(tag) {
                    counts[i] += 1;
                }
            }
        }
    }
    for (i, (situation, tag, p)) in expected.iter().enumerate() {
        let f = counts[i] as f32 / total as f32;
        assert!(
            (f - p).abs() <= 0.05,
            "{situation:?} {tag:?}: {f:.3} instead of {p}"
        );
    }
}

#[test]
fn the_chance_multiplier_has_the_mean_of_the_flat_keeper_factor() {
    // Several careers and match seeds: the mean is the same in each match,
    // not only on average over one.
    for career in [31u32, 32, 33, 34, 35] {
        let s = state(career, Position::St);
        let m = new_match(&s, u64::from(career) * 7);
        let side = m.protagonist_side.unwrap();
        for (situation, keeper) in [
            (SituationKind::EdgeOfBox, 0.12),
            (SituationKind::InBoxChance, 0.2),
            (SituationKind::Counterattack, 0.15),
            (SituationKind::CrossIncoming, 0.0),
        ] {
            let n = 20_000;
            let mean: f32 = (0..n)
                .map(|id| TacticalState::derive(&m, id, situation, side).xg_multiplier())
                .sum::<f32>()
                / n as f32;
            let flat = 1.0 + 0.5 * keeper;
            assert!(
                (mean - flat).abs() < 0.01,
                "career {career} {situation:?}: mean {mean:.3}, flat factor {flat:.3}"
            );
        }
    }
}

#[test]
fn resolve_applies_the_chance_multiplier_of_the_state() {
    let s = state(7, Position::St);
    let mut xgs = Vec::new();
    for keeper_off_line in [false, true] {
        let mut m = open(&s, 3, SituationKind::EdgeOfBox).expect("on the pitch");
        {
            let p = m.pending.as_mut().unwrap();
            // Same state but for the keeper; the tags shown stay as they are.
            p.tactical = Some(TacticalState {
                keeper_off_line,
                pressure: 0.4,
                angle: 0.7,
                ..p.state()
            });
            p.view.tags.retain(|t| *t != ContextTag::KeeperOffLine);
        }
        assert!(intervention::choose(&mut m, ActionKind::Shoot, &s.players).unwrap());
        intervention::submit(&mut m, &QteInput::Auto, &s.players).unwrap();
        xgs.push(m.last_result.as_ref().expect("a result").xg);
    }
    assert!(xgs[0] > 0.0);
    assert!(
        (xgs[1] / xgs[0] - 1.5).abs() < 1e-4,
        "xg without/with keeper off his line: {xgs:?}"
    );
}

#[test]
fn the_defensive_staging_reads_the_presser_and_the_cover_shown() {
    let s = state(8, Position::Cb);
    // Side of the attacker follows the presser of the state.
    for side in [-1i8, 1] {
        let mut m = open(&s, 4, SituationKind::AttackerDribbling).expect("on the pitch");
        {
            let p = m.pending.as_mut().unwrap();
            p.tactical = Some(TacticalState {
                pressure: 0.9,
                pressure_side: side,
                ..p.state()
            });
        }
        assert!(intervention::choose(&mut m, ActionKind::StandingTackle, &s.players).unwrap());
        let spec = pending(&m).view.qte.clone().unwrap();
        match spec.defence {
            Some(DefenceCue::Tackle { attacker_side, .. }) => assert_eq!(attacker_side, side),
            c => panic!("{c:?}"),
        }
    }
    // A covered defence gives the interception 0.015 more reach.
    let reach = |tags: &[ContextTag]| {
        let mut m = open(&s, 4, SituationKind::ThroughBallDefence).expect("on the pitch");
        m.pending.as_mut().unwrap().view.tags = tags.to_vec();
        assert!(intervention::choose(&mut m, ActionKind::Intercept, &s.players).unwrap());
        match pending(&m).view.qte.clone().unwrap().defence {
            Some(DefenceCue::Intercept { reach, .. }) => reach,
            c => panic!("{c:?}"),
        }
    };
    let gap = reach(&[ContextTag::CoverBehind]) - reach(&[]);
    assert!((gap - 0.015).abs() < 1e-6, "gap {gap}");
}

#[test]
fn a_pending_intervention_saved_before_the_state_is_rebuilt_from_its_tags() {
    let s = state(9, Position::St);
    let m = (0..40u64)
        .filter_map(|seed| open(&s, seed, SituationKind::Counterattack))
        .find(|m| {
            pending(m).view.tags.contains(&ContextTag::KeeperOffLine)
                && pending(m).view.tags.contains(&ContextTag::OpenSpace)
        })
        .expect("a counter-attack with the keeper off his line");
    let mut json = serde_json::to_value(pending(&m)).unwrap();
    assert!(json.get("tactical").is_some());
    // An old save has no `tactical` field.
    json.as_object_mut().unwrap().remove("tactical");
    let old: PendingIntervention = serde_json::from_value(json).unwrap();
    assert!(old.tactical.is_none());
    let rebuilt = old.state();
    assert!(rebuilt.keeper_off_line);
    assert!(rebuilt
        .tags(SituationKind::Counterattack)
        .contains(&ContextTag::OpenSpace));
    assert_eq!(
        rebuilt.tags(SituationKind::Counterattack),
        tags_spatial(&old.view.tags)
    );
    // And it is resolved with the keeper advantage it displays.
    assert!((rebuilt.xg_multiplier() / 1.5 - 1.0).abs() < 0.2);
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
fn the_state_is_deterministic_and_bounded_across_seeds() {
    let s = state(5, Position::St);
    for seed in [42u64, 7, 99] {
        let a = play(&s, seed).1;
        let b = play(&s, seed).1;
        assert_eq!(a, b, "seed {seed}");
        for (_, ts, _) in a {
            for v in [ts.pressure, ts.space, ts.angle, ts.line_height, ts.crowd] {
                assert!((0.0..=1.0).contains(&v));
            }
            assert!(ts.mate_calls <= 3 && ts.cover <= 2);
        }
    }
}

#[test]
fn a_state_built_from_tags_shows_them_back() {
    use ContextTag::*;
    for (situation, tags) in [
        (
            SituationKind::EdgeOfBox,
            vec![DefenderClosing, TeammateRunning, KeeperOffLine],
        ),
        (SituationKind::InBoxChance, vec![TightAngle]),
        (
            SituationKind::Counterattack,
            vec![OpenSpace, HighDefensiveLine],
        ),
        (
            SituationKind::ThroughBallDefence,
            vec![AttackerFast, CoverBehind],
        ),
        (SituationKind::AttackerDribbling, vec![NoCover]),
        (SituationKind::AerialDuel, vec![CrowdedBox]),
        (SituationKind::ShotToBlock, vec![ShooterCloseRange]),
        (SituationKind::CrossIncoming, vec![]),
    ] {
        let got = TacticalState::with_tags(&tags).tags(situation);
        for t in &tags {
            assert!(got.contains(t), "{t:?} lost in {situation:?}");
        }
        assert_eq!(got.len(), tags.len(), "{situation:?}: {got:?}");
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
    assert!((off.xg_multiplier() / base.xg_multiplier() - 1.5).abs() < 1e-5);
    assert!(wide.xg_multiplier() < base.xg_multiplier());
    assert!(smothered.xg_multiplier() < base.xg_multiplier());
}
