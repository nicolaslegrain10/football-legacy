//! Integration tests: determinism, consistency invariants and gameplay rules.

use fl_domain::career::*;
use fl_domain::contracts::{Command, Phase};
use fl_domain::matchday::*;
use fl_domain::player::Position;
use fl_domain::Attr;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::data::GameData;
use fl_simulation::intervention::{self, quality};
use fl_simulation::match_engine::MatchSession;
use fl_simulation::{replay, Engine};
use proptest::prelude::*;

fn engine(seed: u32) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    e
}

fn manual_engine(seed: u32) -> Engine {
    let mut input = default_input(seed, Position::St);
    input.settings.auto_qte = false;
    let mut e = Engine::new();
    e.apply(&Command::NewCareer { input }).unwrap();
    e
}

#[test]
fn same_seed_same_commands_same_world() {
    let mut a = engine(99);
    let mut b = engine(99);
    play_season(&mut a, 5, 5000);
    play_season(&mut b, 5, 5000);
    assert_eq!(a.state, b.state);
    let c = engine(100);
    assert_ne!(
        a.state.as_ref().unwrap().players,
        c.state.as_ref().unwrap().players
    );
}

#[test]
fn replay_from_command_log_is_identical() {
    let mut e = engine(1234);
    play_season(&mut e, 3, 5000);
    let s = e.state.clone().unwrap();
    let r = replay(&s.origin, &s.command_log).unwrap();
    assert_eq!(s, r);
}

#[test]
fn season_invariants_hold() {
    let mut e = engine(8);
    play_season(&mut e, 8, 5000);
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.phase, Phase::SeasonEnd);
    // Every fixture played exactly once, no club twice in a week.
    assert!(s.competition.fixtures.iter().all(|f| f.result.is_some()));
    for w in 0..=s.competition.weeks_in_season {
        let mut seen = std::collections::BTreeSet::new();
        for f in s.competition.fixtures.iter().filter(|f| f.week == w) {
            assert!(seen.insert(f.home) && seen.insert(f.away));
        }
    }
    // League goals == sum of players' season goals.
    let league_goals: u32 = s
        .competition
        .fixtures
        .iter()
        .map(|f| {
            f.result
                .as_ref()
                .map(|r| (r.home_goals + r.away_goals) as u32)
                .unwrap_or(0)
        })
        .sum();
    let player_goals: u32 = s.players.values().map(|p| p.season.goals).sum();
    assert_eq!(league_goals, player_goals);
    // Attributes stay in their domain; states too.
    for p in s.players.values() {
        assert!(p.attributes.all_in_range(), "player {} out of range", p.id);
        for v in [
            p.state.fatigue,
            p.state.form,
            p.state.morale,
            p.state.coach_confidence,
        ] {
            assert!((0.0..=100.0).contains(&v));
        }
        // A squad player belongs to exactly one club.
        let n = s.clubs.iter().filter(|c| c.squad.contains(&p.id)).count();
        assert_eq!(n, 1);
    }
    // Table consistent with results.
    let v = e.view().unwrap();
    let played: u32 = v.league.table.iter().map(|r| r.played as u32).sum();
    assert_eq!(played as usize, s.competition.fixtures.len() * 2);
}

#[test]
fn three_seasons_progress_and_age() {
    let mut e = engine(21);
    let age0 = e.view().unwrap().protagonist.age;
    for i in 0..3 {
        play_season(&mut e, i, 5000);
        assert_eq!(e.view().unwrap().phase, Phase::SeasonEnd);
        if i < 2 {
            e.apply(&Command::StartNextSeason).unwrap();
        }
    }
    let v = e.view().unwrap();
    assert_eq!(v.protagonist.age, age0 + 2);
    assert_eq!(e.state.as_ref().unwrap().career.season_history.len(), 3);
}

#[test]
fn training_focus_has_observable_effect() {
    let run = |focus: TrainingFocus| {
        let mut e = engine(5);
        if e.view().unwrap().pending_event.is_some() {
            let c = e.view().unwrap().pending_event.unwrap().choices[0]
                .id
                .clone();
            e.apply(&Command::ResolveEvent { choice: c }).unwrap();
        }
        let before = e.view().unwrap().protagonist.attributes.clone();
        e.apply(&Command::SetWeekPlan {
            plan: WeekPlan {
                focus,
                intensity: Intensity::Normal,
                extra: ExtraActivity::Study,
            },
        })
        .unwrap();
        e.apply(&Command::AdvanceWeek).unwrap();
        let after = e.view().unwrap().protagonist.attributes.clone();
        (
            after.get(Attr::Finishing) - before.get(Attr::Finishing),
            after.get(Attr::Speed) - before.get(Attr::Speed),
            e,
        )
    };
    let (fin_f, spd_f, e) = run(TrainingFocus::Finishing);
    let (fin_p, spd_p, _) = run(TrainingFocus::Physical);
    assert!(
        fin_f > fin_p * 2.0,
        "finishing focus {fin_f} vs physical {fin_p}"
    );
    assert!(
        spd_p > spd_f * 2.0,
        "speed: physical {spd_p} vs finishing {spd_f}"
    );
    let report = e.view().unwrap().last_training.unwrap();
    assert!(!report.deltas.is_empty());
}

#[test]
fn narrative_choice_has_consequences() {
    let mut e = engine(77);
    let v = e.view().unwrap();
    let ev = v.pending_event.expect("first day event");
    assert_eq!(ev.id, "first_day");
    let cc_before = v.protagonist.state.coach_confidence;
    e.apply(&Command::ResolveEvent {
        choice: "ask_coach".into(),
    })
    .unwrap();
    let v = e.view().unwrap();
    assert!(v.protagonist.state.coach_confidence > cc_before);
    assert!(e
        .state
        .as_ref()
        .unwrap()
        .career
        .has_flag("knows_expectations"));
    assert!(v.last_event_outcome.is_some());
    // Cannot advance while an event is pending; can after.
    assert!(e
        .apply(&Command::ResolveEvent {
            choice: "ask_coach".into()
        })
        .is_err());
    e.apply(&Command::AdvanceWeek).unwrap();
}

#[test]
fn follow_up_events_chain_with_same_character() {
    // Find a seed where the struggling teammate event shows, help, and see the thanks.
    for seed in 0..200u32 {
        let mut e = engine(seed);
        let mut helped = None;
        for _ in 0..400 {
            let v = e.view().unwrap();
            let cmd = match v.phase {
                Phase::Week => match &v.pending_event {
                    Some(ev) if ev.id == "struggling_teammate" => {
                        helped = Some(ev.params["mate"].clone());
                        Command::ResolveEvent {
                            choice: "help".into(),
                        }
                    }
                    Some(ev) if ev.id == "struggling_teammate_thanks" => {
                        assert_eq!(Some(ev.params["mate"].clone()), helped);
                        return;
                    }
                    Some(ev) => Command::ResolveEvent {
                        choice: ev.choices.iter().find(|c| c.available).unwrap().id.clone(),
                    },
                    None => Command::AdvanceWeek,
                },
                Phase::PreMatch => Command::StartMatch,
                Phase::Match => Command::MatchSimulateRest,
                Phase::PostMatch => Command::FinishMatch,
                _ => break,
            };
            e.apply(&cmd).unwrap();
        }
    }
    panic!("no struggling_teammate chain observed in 200 seeds");
}

fn play_to_first_intervention(e: &mut Engine) -> bool {
    for _ in 0..200 {
        let v = e.view().unwrap();
        let cmd = match v.phase {
            Phase::Week => match &v.pending_event {
                Some(ev) => Command::ResolveEvent {
                    choice: ev.choices[0].id.clone(),
                },
                None => Command::AdvanceWeek,
            },
            Phase::PreMatch => Command::StartMatch,
            Phase::Match => {
                if v.live_match.as_ref().unwrap().intervention.is_some() {
                    return true;
                }
                return false;
            }
            Phase::PostMatch => Command::FinishMatch,
            _ => return false,
        };
        e.apply(&cmd).unwrap();
    }
    false
}

#[test]
fn intervention_flow_choose_qte_resolve() {
    let mut found = false;
    for seed in 0..30 {
        let mut e = manual_engine(seed);
        if !play_to_first_intervention(&mut e) {
            continue;
        }
        found = true;
        let inter = e.view().unwrap().live_match.unwrap().intervention.unwrap();
        let choice = inter.choices.iter().find(|c| c.qte.is_some()).unwrap();
        // Wrong QTE input kind is rejected.
        e.apply(&Command::MatchChoose {
            action: choice.action,
        })
        .unwrap();
        let spec = e
            .view()
            .unwrap()
            .live_match
            .unwrap()
            .intervention
            .unwrap()
            .qte
            .unwrap();
        let wrong = if spec.kind == QteKind::Power {
            QteInput::Timing { error_ms: 0 }
        } else {
            QteInput::Power { power: 0.5 }
        };
        assert!(e.apply(&Command::MatchSubmitQte { input: wrong }).is_err());
        let input = match spec.kind {
            QteKind::Timing => QteInput::Timing { error_ms: 10 },
            QteKind::Direction => QteInput::Direction {
                zone: 0,
                offset: 0.1,
            },
            QteKind::Sequence => QteInput::Sequence {
                correct: spec.sequence.len() as u8,
                total: spec.sequence.len() as u8,
                elapsed_ms: 500,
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
            QteKind::Dribble | QteKind::Pass | QteKind::Control => field_qte_perfect_input(&spec),
            _ => fl_simulation::defensive_qte::ideal_input(&spec).expect("gesture cue"),
        };
        e.apply(&Command::MatchSubmitQte { input }).unwrap();
        let m = e.view().unwrap().live_match.unwrap();
        let r = m.last_result.expect("result recorded");
        assert_eq!(r.action, choice.action);
        assert!(matches!(
            r.execution,
            ExecutionGrade::Perfect | ExecutionGrade::Good
        ));
        break;
    }
    assert!(found, "no intervention reached in 30 seeds");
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

#[test]
fn qte_quality_is_monotonic_and_bounded() {
    let spec = QteSpec {
        kind: QteKind::Timing,
        difficulty: 0.5,
        window_ms: 80,
        duration_ms: 1200,
        sequence: vec![],
        target_power: 0.6,
        drift: 0.2,
        untimed: false,
        charge_ms: 0,
        defence: None,
        cue: None,
    };
    let mut last = 2.0;
    for err in [0, 40, 80, 120, 200, 400, 2000] {
        let q = quality(&spec, &QteInput::Timing { error_ms: err }).unwrap();
        assert!((0.0..=1.0).contains(&q));
        assert!(q <= last);
        last = q;
    }
    assert!(quality(&spec, &QteInput::Power { power: 0.5 }).is_err());
    // Regression: NaN measurements must be rejected (they made saves unreadable).
    let dir = QteSpec {
        kind: QteKind::Direction,
        ..spec.clone()
    };
    assert!(quality(
        &dir,
        &QteInput::Direction {
            zone: 1,
            offset: f32::NAN
        }
    )
    .is_err());
    let pow = QteSpec {
        kind: QteKind::Power,
        ..spec
    };
    assert!(quality(
        &pow,
        &QteInput::Power {
            power: f32::INFINITY
        }
    )
    .is_err());
}

/// A perfect execution never guarantees a goal and a failed one is not
/// always a disaster (statistical check over many resolutions).
#[test]
fn qte_outcomes_are_nuanced() {
    let data = GameData::embedded();
    let e = manual_engine(3);
    let mut s = e.state.unwrap();
    // Make sure the character starts so that every sample is usable.
    {
        let me = s.career.player;
        let p = s.players.get_mut(&me).unwrap();
        p.state.form = 95.0;
        p.state.coach_confidence = 95.0;
    }
    let s = s;
    let f = s
        .competition
        .fixtures
        .iter()
        .find(|f| f.home == s.club || f.away == s.club)
        .unwrap()
        .clone();
    let home = s.club_by_id(f.home).clone();
    let away = s.club_by_id(f.away).clone();
    let mut perfect_goals = 0;
    let mut perfect_total = 0;
    let mut missed_goals = 0;
    let mut missed_total = 0;
    let mut wide_total = 0;
    for i in 0..900u64 {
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
        let side = m.protagonist_side.unwrap();
        // Force the character on the pitch.
        if !m.protagonist_on_pitch() {
            continue;
        }
        m.open_intervention(
            SituationKind::InBoxChance,
            side,
            &s.players,
            None,
            &data.balancing,
        );
        intervention::choose(&mut m, ActionKind::FirstTimeShot, &s.players).unwrap();
        let window = m
            .pending
            .as_ref()
            .and_then(|p| p.view.qte.as_ref())
            .map(|q| q.window_ms as i32)
            .unwrap();
        // Three cases: a clean contact; a contact missed by ~3 windows that
        // still ends in the frame (aim 0.5 drifts to 0.86); and a contact so
        // late that the ball leaves the frame (aim 0.15 drifts to -0.57).
        let (err, aim_x) = match i % 3 {
            0 => (0, 0.15),
            1 => (3 * window, 0.5),
            _ => (5000, 0.15),
        };
        // FOO-6: the first-time shot is a contact QTE (timing + side aimed).
        intervention::submit(
            &mut m,
            &QteInput::Contact {
                error_ms: err,
                aim_x,
            },
            &s.players,
        )
        .unwrap();
        let r = m.last_result.clone().unwrap();
        // Regression: the outcome shown to the player must match the recorded event.
        let ev = m
            .events
            .iter()
            .rev()
            .find(|e| e.player == Some(s.career.player) && e.by_protagonist)
            .unwrap();
        let expected = match ev.kind {
            MatchEventKind::Goal => OutcomeKind::Goal,
            MatchEventKind::ShotSaved => OutcomeKind::Saved,
            MatchEventKind::ShotBlocked => OutcomeKind::Blocked,
            _ => OutcomeKind::Wide,
        };
        assert_eq!(r.outcome, expected, "outcome/event mismatch");
        match i % 3 {
            0 => {
                perfect_total += 1;
                perfect_goals += (r.outcome == OutcomeKind::Goal) as u32;
            }
            1 => {
                missed_total += 1;
                missed_goals += (r.outcome == OutcomeKind::Goal) as u32;
            }
            _ => {
                // Off the frame: never a goal, never saved, always wide.
                wide_total += 1;
                assert_eq!(
                    r.outcome,
                    OutcomeKind::Wide,
                    "off-frame contact must be wide"
                );
            }
        }
    }
    assert!(
        perfect_total > 200 && missed_total > 200,
        "not enough samples"
    );
    let pr = perfect_goals as f32 / perfect_total as f32;
    let mr = missed_goals as f32 / missed_total.max(1) as f32;
    assert!(pr < 0.9, "perfect QTE converts {pr}");
    assert!(wide_total > 200, "not enough off-frame samples");
    assert!(missed_goals > 0, "an in-frame miss can still score");
    assert!(
        pr > mr * 1.5,
        "execution must matter: perfect {pr} vs missed {mr}"
    );
}

#[test]
fn simulate_rest_completes_match_without_penalising_heavily() {
    let mut e = manual_engine(12);
    if play_to_first_intervention(&mut e) {
        e.apply(&Command::MatchSimulateRest).unwrap();
        assert_eq!(e.view().unwrap().phase, Phase::PostMatch);
        let r = e.view().unwrap().last_report.unwrap();
        assert!(!r.interventions.is_empty());
    }
}

#[test]
fn commands_rejected_in_wrong_phase() {
    let mut e = engine(1);
    assert!(e.apply(&Command::StartMatch).is_err());
    assert!(e.apply(&Command::FinishMatch).is_err());
    assert!(e
        .apply(&Command::MatchChoose {
            action: ActionKind::Shoot
        })
        .is_err());
    assert!(e.apply(&Command::StartNextSeason).is_err());
    let mut fresh = Engine::new();
    assert!(fresh.apply(&Command::AdvanceWeek).is_err());
}

#[test]
fn invalid_career_input_rejected() {
    let mut input = default_input(1, Position::St);
    input.first_name = "   ".into();
    assert!(Engine::new().apply(&Command::NewCareer { input }).is_err());
    let mut input = default_input(1, Position::St);
    input.secondary_position = Some(Position::St);
    assert!(Engine::new().apply(&Command::NewCareer { input }).is_err());
    let mut input = default_input(1, Position::St);
    input.hometown = "x".repeat(500);
    assert!(Engine::new().apply(&Command::NewCareer { input }).is_err());
}

#[test]
fn ratings_are_clamped() {
    // Regression: extreme stat lines produced ratings above 10 before clamping.
    let l = PlayerLine {
        goals: 6,
        assists: 3,
        shots: 8,
        shots_on_target: 8,
        minutes: 70,
        ..Default::default()
    };
    let r = fl_simulation::match_engine::rating(&l, 9, 0, Some(Position::St));
    assert!(r <= 10.0);
}

#[test]
fn a_substitute_who_comes_on_gets_a_qte_when_his_target_is_at_least_one() {
    // Since FOO-5 the engine plans about one QTE per 9 minutes on the pitch:
    // a match without QTE means the character stayed on the bench or came on
    // for the last few minutes (target 0). Never while he plays for longer.
    let e = engine(7);
    let mut s = e.state.unwrap();
    let me = s.career.player;
    {
        let p = s.players.get_mut(&me).unwrap();
        p.state.form = 5.0;
        p.state.coach_confidence = 5.0;
    }
    let mut settings = s.career.settings.clone();
    settings.auto_qte = true;
    let f = s
        .competition
        .fixtures
        .iter()
        .find(|f| f.home == s.club || f.away == s.club)
        .unwrap()
        .clone();
    let home = s.club_by_id(f.home).clone();
    let away = s.club_by_id(f.away).clone();
    let (mut appearances, mut with_target, mut benched) = (0, 0, 0);
    for seed in 0..40u64 {
        let mut m = MatchSession::new(seed, &f, &home, &away, &s.players, Some(me), &settings, 35);
        m.run(&s.players);
        let minutes = m
            .report()
            .lines
            .iter()
            .find(|l| l.player == me)
            .map(|l| l.minutes)
            .unwrap_or(0);
        if minutes == 0 {
            benched += 1;
            assert_eq!(m.qte_played, 0);
            continue;
        }
        appearances += 1;
        if m.qte_target() >= 1 {
            with_target += 1;
            assert!(
                m.qte_played >= 1,
                "seed {seed}: {minutes} min on the pitch, target {}, no QTE",
                m.qte_target()
            );
        }
    }
    assert!(benched > 0, "no match from the bench sampled");
    assert!(appearances > 0, "no appearance sampled");
    assert!(with_target > 0, "no appearance with a target sampled");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, failure_persistence: None, ..ProptestConfig::default() })]
    #[test]
    fn match_statistics_are_coherent(seed in 0u64..100_000) {
        let e = engine((seed % 1000) as u32);
        let s = e.state.unwrap();
        let f = s.competition.fixtures[(seed % 12) as usize].clone();
        let home = s.club_by_id(f.home).clone();
        let away = s.club_by_id(f.away).clone();
        let mut m = MatchSession::new(seed, &f, &home, &away, &s.players, None, &Default::default(), 35);
        m.run(&s.players);
        let r = m.report();
        for (side, st, goals) in [(Side::Home, &r.home_stats, r.home_goals), (Side::Away, &r.away_stats, r.away_goals)] {
            prop_assert!(st.shots_on_target <= st.shots);
            prop_assert!(goals as u32 <= st.shots_on_target);
            prop_assert!(st.passes_completed <= st.passes);
            prop_assert!(st.duels_won <= st.duels);
            let lines_goals: u32 = r.lines.iter().filter(|l| l.side == Some(side)).map(|l| l.goals as u32).sum();
            prop_assert_eq!(lines_goals, goals as u32);
            let ev_goals = r.events.iter().filter(|e| e.side == side && matches!(e.kind, MatchEventKind::Goal | MatchEventKind::PenaltyGoal)).count() as u32;
            prop_assert_eq!(ev_goals, goals as u32);
            let saves_opp = if side == Side::Home { r.away_stats.saves } else { r.home_stats.saves };
            prop_assert!(st.shots_on_target >= goals as u32 + saves_opp.saturating_sub(st.shots_on_target));
        }
        for l in &r.lines {
            prop_assert!(l.minutes <= 70);
            prop_assert!((3.0..=10.0).contains(&l.rating));
            prop_assert!(l.shots_on_target <= l.shots);
            prop_assert!(l.goals <= l.shots_on_target);
        }
        // No player appears for both teams.
        let h: Vec<_> = r.lines.iter().filter(|l| l.side == Some(Side::Home)).map(|l| l.player).collect();
        prop_assert!(r.lines.iter().filter(|l| l.side == Some(Side::Away)).all(|l| !h.contains(&l.player)));
    }
}

#[test]
fn form_and_coach_trust_decide_the_starting_place() {
    let e = engine(55);
    let mut s = e.state.unwrap();
    let me = s.career.player;
    let club = s.club_ref().clone();
    let mut rng = fl_simulation::rng::Rng::new(1);
    {
        let p = s.players.get_mut(&me).unwrap();
        p.state.form = 95.0;
        p.state.coach_confidence = 95.0;
        p.state.fatigue = 10.0;
    }
    let (xi, _) = fl_simulation::match_engine::select_lineup(&club, &s.players, &mut rng);
    assert!(
        xi.iter().any(|(id, _)| *id == me),
        "in-form player must start"
    );
    assert_eq!(fl_simulation::career::squad_status(&s).unwrap().rank, 1);
    {
        let p = s.players.get_mut(&me).unwrap();
        p.state.form = 5.0;
        p.state.coach_confidence = 5.0;
        p.state.fatigue = 90.0;
    }
    let (xi, _) = fl_simulation::match_engine::select_lineup(&club, &s.players, &mut rng);
    assert!(
        !xi.iter().any(|(id, _)| *id == me),
        "out-of-form, exhausted player is dropped"
    );
    let st = fl_simulation::career::squad_status(&s).unwrap();
    assert!(st.rank > 1);
    assert!(matches!(
        st.key.as_str(),
        "status.rotation" | "status.backup"
    ));
    assert!(st.main_rival.is_some());
}

#[test]
fn new_career_has_an_established_position_rival() {
    let e = engine(9);
    let s = e.state.unwrap();
    let me = s.protagonist();
    let rival_conf = s
        .club_ref()
        .squad
        .iter()
        .map(|id| &s.players[id])
        .filter(|p| p.id != me.id && p.position == me.position)
        .map(|p| p.state.coach_confidence)
        .fold(0.0f32, f32::max);
    assert!(rival_conf > me.state.coach_confidence);
}

fn resolve_first(e: &mut Engine) {
    if let Some(ev) = e.view().unwrap().pending_event {
        let c = ev.choices.iter().find(|c| c.available).unwrap().id.clone();
        e.apply(&Command::ResolveEvent { choice: c }).unwrap();
    }
}

#[test]
fn advance_until_next_match_equals_week_by_week() {
    use fl_domain::contracts::AdvanceTarget;
    for seed in [3u32, 14, 27] {
        let mut a = engine(seed);
        let mut b = engine(seed);
        resolve_first(&mut a);
        resolve_first(&mut b);
        a.apply(&Command::AdvanceUntil {
            target: AdvanceTarget::NextMatch,
        })
        .unwrap();
        loop {
            b.apply(&Command::AdvanceWeek).unwrap();
            let v = b.view().unwrap();
            if v.phase != Phase::Week
                || v.pending_event.is_some()
                || v.protagonist.state.injury_weeks > 0
            {
                break;
            }
        }
        let mut sa = a.state.clone().unwrap();
        let mut sb = b.state.clone().unwrap();
        sa.command_log.clear();
        sb.command_log.clear();
        assert_eq!(sa, sb, "seed {seed}");
        // And the multi-week command replays deterministically.
        let s = a.state.unwrap();
        assert_eq!(replay(&s.origin, &s.command_log).unwrap(), s);
    }
}

#[test]
fn advance_until_season_end_plays_everything_and_stops_on_events() {
    use fl_domain::contracts::AdvanceTarget;
    let mut e = engine(31);
    let mut stops = 0;
    for _ in 0..40 {
        resolve_first(&mut e);
        if e.view().unwrap().phase == Phase::SeasonEnd {
            break;
        }
        e.apply(&Command::AdvanceUntil {
            target: AdvanceTarget::SeasonEnd,
        })
        .unwrap();
        stops += 1;
    }
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.phase, Phase::SeasonEnd);
    assert!(s.competition.fixtures.iter().all(|f| f.result.is_some()));
    assert!(
        stops >= 2,
        "narrative events should interrupt the fast-forward"
    );
    // Rejected in a wrong phase.
    assert!(e
        .apply(&Command::AdvanceUntil {
            target: AdvanceTarget::NextMatch
        })
        .is_err());
}

#[test]
fn match_reactive_events_respect_their_conditions() {
    // Whenever a match-reactive event fires, its trigger must be the match just played.
    let mut seen = 0;
    for seed in 0..60u32 {
        let mut e = engine(seed);
        for _ in 0..400 {
            let v = e.view().unwrap();
            if let Some(ev) = &v.pending_event {
                if matches!(
                    ev.id.as_str(),
                    "heavy_defeat" | "decisive_goal" | "yellow_card_talk"
                ) {
                    seen += 1;
                    let s = e.state.as_ref().unwrap();
                    let r = s.last_report.as_ref().expect("a match was played");
                    assert!(s.date.week - r.week <= 1, "{} fired too late", ev.id);
                    let home = r.home == s.club;
                    let gd = if home {
                        r.home_goals as i32 - r.away_goals as i32
                    } else {
                        r.away_goals as i32 - r.home_goals as i32
                    };
                    let me = r.lines.iter().find(|l| l.player == s.career.player);
                    match ev.id.as_str() {
                        "heavy_defeat" => assert!(gd <= -3),
                        "decisive_goal" => assert!(gd > 0 && me.map(|l| l.goals).unwrap_or(0) >= 1),
                        _ => assert!(me.map(|l| l.yellow_cards).unwrap_or(0) >= 1),
                    }
                }
            }
            let cmd = match v.phase {
                Phase::Week => match &v.pending_event {
                    Some(ev) => Command::ResolveEvent {
                        choice: ev.choices.iter().find(|c| c.available).unwrap().id.clone(),
                    },
                    None => Command::AdvanceWeek,
                },
                Phase::PreMatch => Command::StartMatch,
                Phase::Match => Command::MatchSimulateRest,
                Phase::PostMatch => Command::FinishMatch,
                _ => break,
            };
            e.apply(&cmd).unwrap();
        }
    }
    assert!(seen > 0, "no match-reactive event observed");
}

fn engine_at(seed: u32, pos: Position) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, pos),
    })
    .unwrap();
    e
}

#[test]
fn defenders_and_keepers_get_coherent_interventions() {
    for pos in [Position::Cb, Position::Fb, Position::Gk] {
        let mut defensive_seen = 0;
        let mut my_saves = 0;
        for seed in 0..12u32 {
            let mut e = engine_at(seed, pos);
            for _ in 0..400 {
                let v = e.view().unwrap();
                let cmd = match v.phase {
                    Phase::Week => match &v.pending_event {
                        Some(ev) => Command::ResolveEvent {
                            choice: ev.choices.iter().find(|c| c.available).unwrap().id.clone(),
                        },
                        None => Command::AdvanceWeek,
                    },
                    Phase::PreMatch => Command::StartMatch,
                    Phase::Match => Command::MatchSimulateRest,
                    Phase::PostMatch => {
                        let r = v.last_report.unwrap();
                        defensive_seen += r
                            .interventions
                            .iter()
                            .filter(|i| i.situation.is_defensive())
                            .count();
                        my_saves += r
                            .lines
                            .iter()
                            .filter(|l| l.player == v.protagonist.id)
                            .map(|l| l.saves as u32)
                            .sum::<u32>();
                        // Stats coherence with the character involved.
                        for (side, st, goals) in [
                            (Side::Home, &r.home_stats, r.home_goals),
                            (Side::Away, &r.away_stats, r.away_goals),
                        ] {
                            let ev_goals = r
                                .events
                                .iter()
                                .filter(|e| {
                                    e.side == side
                                        && matches!(
                                            e.kind,
                                            MatchEventKind::Goal | MatchEventKind::PenaltyGoal
                                        )
                                })
                                .count();
                            assert_eq!(ev_goals, goals as usize);
                            let line_goals: u32 = r
                                .lines
                                .iter()
                                .filter(|l| l.side == Some(side))
                                .map(|l| l.goals as u32)
                                .sum();
                            assert_eq!(line_goals, goals as u32);
                            assert!(st.shots_on_target <= st.shots);
                            assert!(st.duels_won <= st.duels);
                        }
                        Command::FinishMatch
                    }
                    _ => break,
                };
                e.apply(&cmd).unwrap();
            }
        }
        assert!(
            defensive_seen > 10,
            "{pos:?}: only {defensive_seen} defensive interventions"
        );
        if pos == Position::Gk {
            assert!(my_saves > 5, "keeper made {my_saves} saves");
        }
    }
}

#[test]
fn a_benched_outfield_character_never_goes_in_goal() {
    // Regression: keeper rotation once swapped a benched striker into goal.
    for seed in 0..25u32 {
        let mut e = engine(seed);
        play_season(&mut e, seed as u64, 5000);
        let s = e.state.as_ref().unwrap();
        if let Some(r) = &s.last_report {
            if let Some(l) = r.lines.iter().find(|l| l.player == s.career.player) {
                assert_ne!(l.position, Some(Position::Gk));
            }
        }
    }
}

#[test]
fn joining_an_academy_moves_the_character_to_a_new_league() {
    let mut e = engine(42);
    play_season(&mut e, 1, 5000);
    let old_club = e.state.as_ref().unwrap().club;
    e.state.as_mut().unwrap().career.set_flag("academy_join");
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    assert_ne!(s.club, old_club);
    assert_eq!(s.competition.id, "academy_u16");
    assert_eq!(s.competition.half_length_minutes, 40);
    // Club teams only: national teams (lot 12) are separate entries.
    let club_teams = s
        .clubs
        .iter()
        .filter(|c| !s.international.teams.iter().any(|t| t.club == c.id))
        .count();
    assert_eq!(club_teams, 8);
    assert!(s.career.has_flag("academy_joined"));
    assert!(s.club_ref().squad.contains(&s.career.player));
    assert!(!s.club_by_id(old_club).squad.contains(&s.career.player));
    for p in s.players.values() {
        assert_eq!(
            s.clubs.iter().filter(|c| c.squad.contains(&p.id)).count(),
            1,
            "player {} in several squads",
            p.id
        );
    }
    // The new season is fully playable and coherent.
    play_season(&mut e, 2, 5000);
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.phase, Phase::SeasonEnd);
    assert!(s.competition.fixtures.iter().all(|f| f.result.is_some()));
    let league_goals: u32 = s
        .competition
        .fixtures
        .iter()
        .map(|f| {
            f.result
                .as_ref()
                .map(|r| (r.home_goals + r.away_goals) as u32)
                .unwrap_or(0)
        })
        .sum();
    let player_goals: u32 = s
        .players
        .values()
        .filter(|p| {
            p.club
                .map(|c| s.competition.clubs.contains(&c))
                .unwrap_or(false)
        })
        .map(|p| p.season.goals)
        .sum();
    assert_eq!(league_goals, player_goals);
    // Next season stays in the academy league.
    e.apply(&Command::StartNextSeason).unwrap();
    assert_eq!(e.state.as_ref().unwrap().competition.id, "academy_u16");
    let st = e.state.clone().unwrap();
    let mut flags = st.career.flags.clone();
    flags.sort();
    assert_eq!(flags.iter().filter(|f| *f == "academy_joined").count(), 1);
}

#[test]
fn academy_trial_depends_on_the_player() {
    let base = engine(5).state.unwrap();
    let mut strong = base.clone();
    let mut weak = base;
    let me = strong.career.player;
    for a in fl_domain::Attr::ALL {
        strong.players.get_mut(&me).unwrap().attributes.set(a, 80.0);
        weak.players.get_mut(&me).unwrap().attributes.set(a, 25.0);
    }
    assert!(fl_simulation::career::academy_trial(&mut strong, 0.0));
    assert!(strong.career.has_flag("academy_admitted"));
    assert!(!fl_simulation::career::academy_trial(&mut weak, 2.0));
    assert!(weak.career.has_flag("academy_rejected"));
}

#[test]
fn weekly_progress_is_recorded_for_charts() {
    let mut e = engine(66);
    play_season(&mut e, 66, 5000);
    let s = e.state.as_ref().unwrap();
    let weeks = s.competition.weeks_in_season as usize - 1;
    assert_eq!(s.career.progress.len(), weeks);
    let pos_keys = s.protagonist().position.key_attributes().len();
    assert!(s
        .career
        .progress
        .iter()
        .all(|p| p.attributes.len() == pos_keys));
    assert_eq!(e.view().unwrap().progress.len(), weeks);
}

/// FOO-49: the live feed is a sliding window; `feed_offset` is the absolute
/// index of its first event, so the UI can follow events across views.
#[test]
fn live_feed_exposes_its_window_offset() {
    let mut slid = false;
    for seed in 0..10 {
        let mut e = manual_engine(seed);
        for _ in 0..200 {
            let v = e.view().unwrap();
            if let Some(m) = v.live_match.as_ref() {
                assert!(m.feed.len() <= 40);
                assert!(m.feed_offset == 0 || m.feed.len() == 40);
                slid |= m.feed_offset > 0;
            }
            let cmd = match v.phase {
                Phase::Week => match &v.pending_event {
                    Some(ev) => Command::ResolveEvent {
                        choice: ev.choices[0].id.clone(),
                    },
                    None => Command::AdvanceWeek,
                },
                Phase::PreMatch => Command::StartMatch,
                Phase::Match => Command::MatchSimulateRest,
                Phase::PostMatch => {
                    break;
                }
                _ => break,
            };
            e.apply(&cmd).unwrap();
        }
    }
    assert!(slid, "no match produced more than 40 events in 10 seeds");
}
