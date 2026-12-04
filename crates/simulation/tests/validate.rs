//! FOO-16: `GameState::validate` accepts every state a real career produces
//! and refuses the incoherent ones.

use fl_domain::contracts::{Command, Phase};
use fl_domain::player::Position;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::{Engine, GameState};

fn new_career(seed: u32, pos: Position) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, pos),
    })
    .unwrap();
    e
}

fn assert_valid(e: &Engine, ctx: &str) {
    let s = e.state.as_ref().unwrap();
    if let Err(err) = s.validate() {
        panic!("{ctx}: real state refused: {err}");
    }
}

/// One plausible player decision (simplified autopilot).
fn step(e: &mut Engine) -> Option<Command> {
    let v = e.view()?;
    Some(match v.phase {
        Phase::Title | Phase::Retired => return None,
        Phase::SeasonEnd => Command::StartNextSeason,
        Phase::Week => match &v.pending_event {
            Some(ev) => Command::ResolveEvent {
                choice: ev
                    .choices
                    .iter()
                    .find(|c| c.available)
                    .unwrap_or(&ev.choices[0])
                    .id
                    .clone(),
            },
            None => Command::AdvanceWeek,
        },
        Phase::PreMatch => Command::StartMatch,
        Phase::Match => Command::MatchSimulateRest,
        Phase::PostMatch => Command::FinishMatch,
    })
}

/// Plays a whole career (25 seasons) and validates the state after every
/// command: weeks, events, matches in progress, season ends, transfers.
fn autoplayed_career_is_always_valid(seed: u32, pos: Position) {
    let mut e = new_career(seed, pos);
    let (mut max_players, mut max_clubs, mut matches) = (0, 0, 0);
    assert_valid(&e, "new career");
    for n in 0..20_000 {
        let s = e.state.as_ref().unwrap();
        if s.date.season > 25 {
            break;
        }
        let Some(cmd) = step(&mut e) else { break };
        let label = format!("seed {seed}, command {n} ({cmd:?})");
        if e.apply(&cmd).is_err() {
            e.apply(&Command::AdvanceWeek)
                .unwrap_or_else(|err| panic!("{label}: stuck: {err:?}"));
        }
        assert_valid(&e, &label);
        let s = e.state.as_ref().unwrap();
        if s.session.is_some() {
            matches += 1;
        }
        max_players = max_players.max(s.players.len());
        max_clubs = max_clubs.max(s.clubs.len());
    }
    let s = e.state.as_ref().unwrap();
    let seasons = s.date.season;
    let log = s.command_log.len();
    eprintln!("seed {seed}: season {seasons}, {matches} match states, {max_players} players, {max_clubs} clubs, {log} commands");
    assert!(
        seasons >= 15,
        "career too short to be meaningful: {seasons}"
    );
    assert!(matches >= 50, "too few match states checked: {matches}");
    // The limits keep a wide margin over real careers.
    use fl_simulation::state::limits;
    assert!(max_players * 10 < limits::PLAYERS, "{max_players} players");
    assert!(max_clubs * 10 < limits::CLUBS, "{max_clubs} clubs");
    assert!(log * 10 < limits::COMMAND_LOG, "{log} commands");
}

#[test]
fn autoplayed_striker_career_is_always_valid() {
    autoplayed_career_is_always_valid(7, Position::St);
}

#[test]
fn autoplayed_defender_career_is_always_valid() {
    autoplayed_career_is_always_valid(21, Position::Cb);
}

#[test]
fn autoplayed_goalkeeper_career_is_always_valid() {
    autoplayed_career_is_always_valid(88, Position::Gk);
}

fn state() -> GameState {
    let mut e = new_career(7, Position::St);
    play_season(&mut e, 7, 30);
    e.state.unwrap()
}

#[test]
fn missing_protagonist_is_refused() {
    let mut s = state();
    s.players.remove(&s.career.player);
    assert!(s.validate().unwrap_err().contains("protagonist"));
}

#[test]
fn unknown_current_club_is_refused() {
    let mut s = state();
    s.club = 65000;
    assert!(s.validate().unwrap_err().contains("65000"));
}

#[test]
fn unknown_clubs_anywhere_are_refused() {
    let base = state();
    let mut s = base.clone();
    let me = s.career.player;
    s.players.get_mut(&me).unwrap().club = Some(65000);
    assert!(s.validate().is_err(), "player club");

    let mut s = base.clone();
    s.competition.clubs.push(65000);
    assert!(s.validate().is_err(), "competition club");

    let mut s = base.clone();
    if let Some(f) = s.competition.fixtures.first_mut() {
        f.away = 65000;
        assert!(s.validate().is_err(), "fixture club");
    }

    let mut s = base.clone();
    let dup = s.clubs[0].clone();
    s.clubs.push(dup);
    assert!(s.validate().unwrap_err().contains("duplicate"));
}

#[test]
fn unknown_squad_player_and_stale_next_id_are_refused() {
    let base = state();
    let mut s = base.clone();
    s.clubs[0].squad.push(4_000_000);
    assert!(s.validate().unwrap_err().contains("4000000"));

    let mut s = base.clone();
    s.next_player_id = 0;
    assert!(s.validate().unwrap_err().contains("next_player_id"));
}

#[test]
fn oversized_collections_are_refused() {
    let mut s = state();
    let filler = s
        .command_log
        .first()
        .cloned()
        .unwrap_or(Command::AdvanceWeek);
    s.command_log = vec![filler; fl_simulation::state::limits::COMMAND_LOG + 1];
    assert!(s.validate().unwrap_err().contains("command log"));
}
