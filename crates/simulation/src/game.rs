//! Command handling and view projection. The only entry point used by the UI
//! layers (Tauri, dev bridge, CLI).

use crate::career;
use crate::data::GameData;
use crate::intervention;
use crate::state::GameState;
use crate::worldgen;
use fl_domain::career::NewCareerInput;
use fl_domain::contracts::*;
use fl_domain::player::Player;
use fl_domain::world::GameDate;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The engine works on the game data it is given (FOO-20). `Engine::new()`
/// keeps building an engine on the embedded data set; `Engine::with_data`
/// injects another one (data pack, test data).
#[derive(Clone)]
pub struct Engine {
    pub state: Option<GameState>,
    data: Arc<GameData>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::with_data(GameData::shared())
    }
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Engine")
            .field("state", &self.state)
            .field("data_version", &self.data.version)
            .finish()
    }
}

fn err(code: &str, msg: impl Into<String>) -> ApiError {
    ApiError::new(code, msg)
}

impl Engine {
    /// Engine on the embedded data set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Engine on an injected data set (FOO-20).
    pub fn with_data(data: Arc<GameData>) -> Self {
        Self { state: None, data }
    }

    /// Resume a career on the embedded data set.
    pub fn from_state(state: GameState) -> Self {
        Self::from_state_with_data(state, GameData::shared())
    }

    /// Resume a career on an injected data set.
    pub fn from_state_with_data(state: GameState, data: Arc<GameData>) -> Self {
        Self {
            state: Some(state),
            data,
        }
    }

    /// Game data used by this engine.
    pub fn data(&self) -> &GameData {
        &self.data
    }

    /// Shared handle on this engine's game data (to resume a career on it).
    pub fn shared_data(&self) -> Arc<GameData> {
        Arc::clone(&self.data)
    }

    /// Reference data for the UI (nationalities, archetypes per position),
    /// available without a career (FOO-20).
    pub fn catalog(&self) -> Catalog {
        Catalog {
            countries: self
                .data
                .countries
                .iter()
                .map(|c| CountryView {
                    code: c.code.clone(),
                    name_key: c.name_key.clone(),
                })
                .collect(),
            archetypes: worldgen::POSITIONS
                .iter()
                .map(|&position| PositionArchetypes {
                    position,
                    archetypes: worldgen::archetypes_for(position).to_vec(),
                })
                .collect(),
        }
    }

    /// Apply a gameplay command. Persistence commands are handled by the API layer.
    pub fn apply(&mut self, cmd: &Command) -> Result<(), ApiError> {
        match cmd {
            Command::GetView | Command::GetCatalog => return Ok(()),
            Command::NewCareer { input } => {
                let s =
                    worldgen::new_career(input, &self.data).map_err(|e| err("invalid_input", e))?;
                self.state = Some(s);
                return Ok(());
            }
            Command::ListSaves
            | Command::ListHallOfFame
            | Command::Save { .. }
            | Command::Suspend
            | Command::Load { .. }
            | Command::DeleteSave { .. } => {
                return Err(err(
                    "unsupported",
                    "persistence commands are handled by the API layer",
                ));
            }
            _ => {}
        }
        self.transact(cmd, |s| dispatch(s, cmd))
    }

    /// Run a state-changing command as a transaction (FOO-17): the handler works
    /// on a copy of the state, and the copy replaces the current state only if
    /// the handler succeeds. On error, or if the handler panics, the state and
    /// the command log are left exactly as they were, so `replay(origin, log)`
    /// always rebuilds the current state.
    fn transact(
        &mut self,
        cmd: &Command,
        handler: impl FnOnce(&mut GameState) -> Result<(), String>,
    ) -> Result<(), ApiError> {
        let mut next = self
            .state
            .as_ref()
            .ok_or_else(|| err("no_career", "no career loaded"))?
            .clone();
        handler(&mut next).map_err(|e| err("rejected", e))?;
        #[cfg(any(test, feature = "fault-injection"))]
        crate::fault::before_commit(cmd);
        next.command_log.push(cmd.clone());
        self.state = Some(next);
        Ok(())
    }

    pub fn view(&self) -> Option<GameView> {
        self.state.as_ref().map(|s| view_with(s, &self.data))
    }
}

/// Route a state-changing command to its handler. Handlers may leave `s`
/// half-modified when they fail: `Engine::transact` discards it.
fn dispatch(s: &mut GameState, cmd: &Command) -> Result<(), String> {
    match cmd {
        Command::SetWeekPlan { plan } => {
            if s.phase != Phase::Week {
                Err("the plan can only change in the weekly hub".into())
            } else {
                s.career.plan = plan.clone();
                Ok(())
            }
        }
        Command::ResolveEvent { choice } => crate::narrative::resolve(s, choice),
        Command::AdvanceWeek => career::advance_week(s),
        Command::AdvanceUntil { target } => career::advance_until(s, *target),
        Command::StartMatch => career::start_match(s),
        Command::MatchChoose { action } => {
            match_cmd(s, |m, p| intervention::choose(m, *action, p).map(|_| ()))
        }
        Command::MatchSubmitQte { input } => match_cmd(s, |m, p| intervention::submit(m, input, p)),
        Command::MatchContinue => match_cmd(s, |m, _| {
            if m.pending.is_some() {
                Err("an intervention is pending".into())
            } else {
                Ok(())
            }
        }),
        Command::MatchSimulateRest => match_cmd(s, |m, p| {
            m.settings.auto_qte = true;
            if m.pending.is_some() {
                intervention::auto_resolve(m, p);
            }
            Ok(())
        }),
        Command::FinishMatch => career::finish_match_day(s),
        Command::NegotiateOffer { offer, terms } => crate::employment::negotiate(s, *offer, terms),
        Command::AnswerOffer { offer, accept } => crate::employment::answer(s, *offer, *accept),
        Command::AnswerSponsor { offer, accept } => crate::life::answer_sponsor(s, *offer, *accept),
        Command::SetLifestyle { lifestyle } => crate::life::set_lifestyle(s, *lifestyle),
        Command::ChangePosition { position } => crate::legacy::change_position(s, *position),
        Command::Retire => crate::legacy::retire(s),
        Command::StartNextSeason => career::start_next_season(s),
        Command::UpdateSettings { settings } => {
            s.career.settings = settings.clone();
            if let Some(m) = s.session.as_mut() {
                let auto = m.settings.auto_qte;
                m.settings = settings.clone();
                m.settings.auto_qte = auto || settings.auto_qte;
            }
            Ok(())
        }
        _ => unreachable!("handled above"),
    }
}

/// Run a match command, then simulate forward until the next intervention.
fn match_cmd(
    s: &mut GameState,
    f: impl FnOnce(
        &mut crate::match_engine::MatchSession,
        &crate::match_engine::Players,
    ) -> Result<(), String>,
) -> Result<(), String> {
    if s.phase != Phase::Match {
        return Err("no match in progress".into());
    }
    let players = s.players.clone();
    let m = s.session.as_mut().ok_or("missing session")?;
    f(m, &players)?;
    if m.pending.is_none() {
        m.run(&players);
    }
    career::after_match_step(s);
    Ok(())
}

/// The serde tag of a command (`{"type": …}`), for logs and fault injection.
pub fn command_tag(cmd: &Command) -> String {
    serde_json::to_value(cmd)
        .ok()
        .and_then(|v| v.get("type").and_then(|t| t.as_str()).map(String::from))
        .unwrap_or_else(|| "unknown".to_string())
}

/// Re-create a career from its creation input and command log.
pub fn replay(origin: &NewCareerInput, commands: &[Command]) -> Result<GameState, ApiError> {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: origin.clone(),
    })?;
    for c in commands {
        e.apply(c)?;
    }
    Ok(e.state.expect("career created"))
}

fn card(s: &GameState, p: &Player) -> PlayerCard {
    PlayerCard {
        id: p.id,
        name: p.full_name(),
        age: p.age,
        position: p.position,
        shirt_number: p.shirt_number,
        overall: p.overall().round(),
        form: p.state.form.round(),
        is_protagonist: p.id == s.career.player,
        affinity: s
            .career
            .relationships
            .get(&p.id)
            .map(|r| r.affinity.round()),
        available: p.is_available(),
        season: p.season.clone(),
    }
}

fn potential_estimate(s: &GameState) -> PotentialEstimate {
    // Scouts' estimate: fuzzy, wider when the player is young and unknown.
    let p = s.protagonist();
    let stars = |v: f32| ((v - 40.0) / 10.0).clamp(0.5, 5.0);
    let spread = 7.0 - (p.state.experience / 40.0).min(4.0);
    // Deterministic bias per career so the estimate does not leak exact potential.
    let bias = ((s.seed % 7) as f32 - 3.0) * 0.8;
    let center = p.potential + bias;
    PotentialEstimate {
        low: (stars(center - spread) * 2.0).round() / 2.0,
        high: (stars(center + spread) * 2.0).round() / 2.0,
    }
}

/// View of a state on the given data set.
pub fn view_with(s: &GameState, data: &GameData) -> GameView {
    let p = s.protagonist();
    let club_view = |c: &fl_domain::world::Club| ClubView {
        id: c.id,
        name: c.name.clone(),
        short_name: c.short_name.clone(),
        city: c.city.clone(),
        primary_color: c.primary_color.clone(),
        secondary_color: c.secondary_color.clone(),
        reputation: c.reputation,
        coach: c.coach.clone(),
    };
    let mut squad: Vec<PlayerCard> = s
        .club_ref()
        .squad
        .iter()
        .filter_map(|id| s.players.get(id))
        .map(|x| card(s, x))
        .collect();
    squad.sort_by(|a, b| {
        position_order(a.position)
            .cmp(&position_order(b.position))
            .then(b.overall.total_cmp(&a.overall))
    });
    let mut names: BTreeMap<_, _> = BTreeMap::new();
    for c in &s.clubs {
        for id in &c.squad {
            if let Some(pl) = s.players.get(id) {
                names.insert(*id, pl.full_name());
            }
        }
    }
    let momentum_hint = if s.career.momentum > 1.3 {
        "momentum.spurt"
    } else if s.career.momentum < 0.7 {
        "momentum.plateau"
    } else {
        "momentum.steady"
    };
    let live_match = s
        .session
        .as_ref()
        .filter(|_| matches!(s.phase, Phase::Match | Phase::PostMatch))
        .map(|m| {
            let feed_from = m.events.len().saturating_sub(40);
            MatchView {
                fixture: m.fixture.clone(),
                minute: m.minute().min(m.total_minutes),
                total_minutes: m.total_minutes,
                home_goals: m.goals[0],
                away_goals: m.goals[1],
                protagonist_side: m
                    .protagonist_side
                    .unwrap_or(fl_domain::matchday::Side::Home),
                protagonist_on_pitch: m.protagonist_on_pitch(),
                feed: m.events[feed_from..].to_vec(),
                feed_offset: feed_from as u32,
                home_stats: m.sides[0].stats.clone(),
                away_stats: m.sides[1].stats.clone(),
                intervention: m.pending.as_ref().map(|x| x.view.clone()),
                last_result: m.last_result.clone(),
                finished: m.finished,
                lineup: m.lineup.clone(),
                qte_played: m.qte_played,
                qte_target: m.qte_target(),
            }
        });
    GameView {
        phase: s.phase,
        date: GameDate {
            season: s.date.season,
            week: s.date.week,
        },
        weeks_in_season: s.competition.weeks_in_season,
        engine_version: s.engine_version.clone(),
        data_version: s.data_version.clone(),
        protagonist: ProtagonistView {
            id: p.id,
            first_name: p.first_name.clone(),
            last_name: p.last_name.clone(),
            age: p.age,
            nationality: p.nationality.clone(),
            hometown: s.career.hometown.clone(),
            position: p.position,
            secondary_position: p.secondary_position,
            foot: p.foot,
            shirt_number: p.shirt_number,
            archetype: s.career.archetype,
            attributes: p.attributes.clone(),
            overall: p.overall(),
            potential: potential_estimate(s),
            state: p.state.clone(),
            personality: p.personality.clone(),
            season: p.season.clone(),
            career: s.career.career_totals.clone(),
            school: s.career.school,
            family: s.career.family,
            momentum_hint: momentum_hint.into(),
        },
        club: club_view(s.club_ref()),
        clubs: s.clubs.iter().map(club_view).collect(),
        squad,
        players: names,
        league: league_view(&s.competition, data),
        plan: s.career.plan.clone(),
        last_training: s.last_training.clone(),
        pending_event: crate::narrative::view(s),
        last_event_outcome: s.narrative.last_outcome.clone(),
        next_fixture: s
            .session
            .as_ref()
            .map(|m| m.fixture.clone())
            .or_else(|| career::next_fixture(s)),
        lineup: s.lineup.clone(),
        live_match,
        last_report: s.last_report.clone(),
        journal: s.career.journal.iter().rev().take(60).cloned().collect(),
        objectives: career::objectives(s),
        squad_status: career::squad_status(s),
        progress: s.career.progress.clone(),
        season_summary: s.season_summary.clone(),
        settings: s.career.settings.clone(),
        contract: crate::employment::view(s),
        international: crate::international::view(s),
        life: crate::life::view(s),
        biography: crate::legacy::biography(s),
        position_options: crate::legacy::position_options(s),
        retirement: crate::legacy::retirement_view(s),
        career_table: crate::career_table::career_table(s),
        report_milestones: crate::career_table::report_milestones(s),
        match_team: s
            .session
            .as_ref()
            .map(|_| s.international.current.unwrap_or(s.club)),
        other_leagues: {
            // The character's country first, then the leagues abroad.
            let home = crate::pyramid::home_country(s);
            let mut v: Vec<LeagueView> = s.leagues.iter().map(|c| league_view(c, data)).collect();
            v.sort_by(|a, b| {
                (a.country != home)
                    .cmp(&(b.country != home))
                    .then(a.country.cmp(&b.country))
                    .then(a.tier.cmp(&b.tier))
            });
            v
        },
    }
}

fn league_view(c: &fl_domain::world::Competition, data: &GameData) -> LeagueView {
    let d = data.competition_def(&c.id);
    LeagueView {
        name_key: c.name_key.clone(),
        tier: d.tier,
        country: d.country.clone(),
        promoted: d.promoted,
        relegated: d.relegated,
        table: crate::calendar::table(c, d.points_win, d.points_draw),
        fixtures: c.fixtures.clone(),
    }
}

fn position_order(p: fl_domain::player::Position) -> u8 {
    use fl_domain::player::Position::*;
    match p {
        Gk => 0,
        Cb => 1,
        Fb => 2,
        Dm => 3,
        Cm => 4,
        Am => 5,
        W => 6,
        St => 7,
    }
}

#[cfg(test)]
mod tests {
    //! FOO-17: commands are all-or-nothing, and replay always rebuilds the state.
    use super::*;
    use crate::autoplay::default_input;
    use crate::fault::{self, Fault};
    use fl_domain::contracts::AdvanceTarget;
    use fl_domain::player::Position;
    use proptest::prelude::*;

    /// A career in the weekly hub with no pending event.
    fn hub(seed: u32) -> Engine {
        let mut e = Engine::new();
        e.apply(&Command::NewCareer {
            input: default_input(seed, Position::St),
        })
        .unwrap();
        resolve_events(&mut e);
        e
    }

    fn resolve_events(e: &mut Engine) {
        while let Some(ev) = e.view().unwrap().pending_event {
            let choice = ev.choices.iter().find(|c| c.available).unwrap().id.clone();
            e.apply(&Command::ResolveEvent { choice }).unwrap();
        }
    }

    fn assert_replays(e: &Engine) {
        let s = e.state.as_ref().unwrap();
        assert_eq!(&replay(&s.origin, &s.command_log).unwrap(), s);
    }

    #[test]
    fn a_valid_command_advances_and_is_logged() {
        let mut e = hub(3);
        let before = e.state.clone().unwrap();
        e.apply(&Command::AdvanceWeek).unwrap();
        let s = e.state.as_ref().unwrap();
        assert_ne!(s.date, before.date, "one week has passed");
        assert_eq!(s.command_log.len(), before.command_log.len() + 1);
        assert_eq!(s.command_log.last(), Some(&Command::AdvanceWeek));
        assert_replays(&e);
    }

    #[test]
    fn a_handler_failing_after_a_modification_changes_nothing() {
        let mut e = hub(3);
        let before = e.state.clone();
        let r = e.transact(&Command::AdvanceWeek, |s| {
            career::advance_week(s)?;
            s.career.plan.focus = fl_domain::career::TrainingFocus::Mental;
            Err("injected failure after a modification".into())
        });
        assert_eq!(r.unwrap_err().code, "rejected");
        assert_eq!(e.state, before);
        assert_replays(&e);
    }

    #[test]
    fn advance_until_failing_at_the_third_step_is_rolled_back() {
        let cmd = Command::AdvanceUntil {
            target: AdvanceTarget::SeasonEnd,
        };
        fault::arm(Fault::FailAdvanceStep(2));
        // A career whose advance reaches its third step (an early event or
        // injury stops it sooner), where the handler alone really does modify
        // the state before failing.
        let (mut e, before) = (0..64)
            .find_map(|seed| {
                let e = hub(seed);
                let before = e.state.clone().unwrap();
                let mut partial = before.clone();
                let direct = dispatch(&mut partial, &cmd);
                (direct == Err("injected failure at advance step 2".into())
                    && partial.date != before.date)
                    .then_some((e, before))
            })
            .expect("a career that advances at least three steps");
        // Through the engine, nothing is kept.
        let r = e.apply(&cmd);
        fault::disarm();
        let err = r.unwrap_err();
        assert_eq!(err.code, "rejected");
        assert_eq!(e.state.as_ref(), Some(&before));
        assert!(!e.state.as_ref().unwrap().command_log.contains(&cmd));
        assert_replays(&e);
        // The same command succeeds once the fault is gone, and is logged.
        e.apply(&cmd).unwrap();
        assert_eq!(e.state.as_ref().unwrap().command_log.last(), Some(&cmd));
        assert_replays(&e);
    }

    #[test]
    fn a_panic_inside_a_command_leaves_the_last_sane_state() {
        let mut e = hub(4);
        let before = e.state.clone();
        fault::arm(Fault::PanicOn("advance_week".into()));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            e.apply(&Command::AdvanceWeek)
        }));
        fault::disarm();
        assert!(r.is_err(), "the engine panicked");
        assert_eq!(e.state, before);
        e.apply(&Command::AdvanceWeek).unwrap();
        assert_replays(&e);
    }

    fn command(i: u8, e: &Engine) -> Command {
        let v = e.view().unwrap();
        match i % 12 {
            0 | 1 => Command::AdvanceWeek,
            2 => Command::AdvanceUntil {
                target: AdvanceTarget::NextMatch,
            },
            3 => Command::AdvanceUntil {
                target: AdvanceTarget::NextEvent,
            },
            4 => Command::StartMatch,
            5 => Command::MatchSimulateRest,
            6 => Command::FinishMatch,
            7 => Command::ResolveEvent {
                choice: v
                    .pending_event
                    .and_then(|ev| ev.choices.into_iter().find(|c| c.available))
                    .map(|c| c.id)
                    .unwrap_or_else(|| "no_such_choice".into()),
            },
            8 => Command::ResolveEvent {
                choice: "no_such_choice".into(),
            },
            9 => Command::Retire,
            10 => Command::StartNextSeason,
            _ => Command::MatchContinue,
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 12, failure_persistence: None, ..ProptestConfig::default() })]
        /// Random command sequences, rejected and faulted ones included: the
        /// log always replays to the current state, and a failed command
        /// leaves the state untouched.
        #[test]
        fn replay_of_the_log_always_equals_the_state(
            seed in 0u32..1000,
            steps in proptest::collection::vec((any::<u8>(), proptest::option::of(0usize..4)), 1..24),
        ) {
            let mut e = hub(seed);
            for (i, fail_at) in steps {
                let cmd = command(i, &e);
                let before = e.state.clone();
                if let Some(n) = fail_at {
                    fault::arm(Fault::FailAdvanceStep(n));
                }
                let r = e.apply(&cmd);
                fault::disarm();
                if r.is_err() {
                    prop_assert_eq!(&e.state, &before);
                }
            }
            let s = e.state.as_ref().unwrap();
            prop_assert_eq!(&replay(&s.origin, &s.command_log).unwrap(), s);
        }
    }
}
