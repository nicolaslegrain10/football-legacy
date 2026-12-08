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

/// One plausible player decision (simplified autopilot). At the season
/// review it signs the first open offer, preferring a loan when `loans` is
/// set, so that states with a contract, a transfer or a loan are exercised.
fn step_with(e: &mut Engine, loans: bool) -> Option<Command> {
    let v = e.view()?;
    Some(match v.phase {
        Phase::Title | Phase::Retired => return None,
        Phase::SeasonEnd => {
            let open = |o: &&fl_domain::employment::ContractOffer| {
                o.status == fl_domain::employment::OfferStatus::Open
            };
            let loan = v
                .contract
                .offers
                .iter()
                .filter(open)
                .find(|o| o.kind == fl_domain::employment::OfferKind::Loan);
            let pick =
                if loans { loan } else { None }.or_else(|| v.contract.offers.iter().find(open));
            match pick {
                Some(o) => Command::AnswerOffer {
                    offer: o.id,
                    accept: true,
                },
                None => Command::StartNextSeason,
            }
        }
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
fn autoplayed_career_is_always_valid(seed: u32, pos: Position, loans: bool) {
    let mut e = new_career(seed, pos);
    let (mut max_players, mut max_clubs, mut matches) = (0, 0, 0);
    let (mut contracts, mut loan_states, mut offers) = (0, 0, 0);
    assert_valid(&e, "new career");
    for n in 0..20_000 {
        let s = e.state.as_ref().unwrap();
        if s.date.season > 25 {
            break;
        }
        let Some(cmd) = step_with(&mut e, loans) else {
            break;
        };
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
        contracts += s.career.contract.is_some() as usize;
        loan_states += s.career.loan.is_some() as usize;
        offers += !s.offers.is_empty() as usize;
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
    eprintln!("seed {seed}: {offers} states with offers, {contracts} with a contract, {loan_states} with a loan");
    // Real states with offers and a signed contract are validated too (the
    // autopilot answers the offers); a loan career covers the loan states.
    assert!(
        offers > 0,
        "seed {seed}: no state with offers was validated"
    );
    assert!(
        contracts > 0,
        "seed {seed}: no state with a contract was validated"
    );
    if loans {
        assert!(
            loan_states > 0,
            "seed {seed}: no state with a loan was validated"
        );
    }
    // The limits keep a wide margin over real careers.
    use fl_simulation::state::limits;
    assert!(max_players * 10 < limits::PLAYERS, "{max_players} players");
    assert!(max_clubs * 10 < limits::CLUBS, "{max_clubs} clubs");
    assert!(log * 10 < limits::COMMAND_LOG, "{log} commands");
}

#[test]
fn autoplayed_striker_career_is_always_valid() {
    autoplayed_career_is_always_valid(7, Position::St, false);
}

#[test]
fn autoplayed_defender_career_is_always_valid() {
    autoplayed_career_is_always_valid(21, Position::Cb, false);
}

#[test]
fn autoplayed_goalkeeper_career_is_always_valid() {
    autoplayed_career_is_always_valid(88, Position::Gk, true);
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
    let f = s
        .competition
        .fixtures
        .first_mut()
        .expect("a real state has fixtures");
    f.away = 65000;
    assert!(s.validate().is_err(), "fixture club");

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

// ---- FOO-16 review: one refusal per rule, on real states ----

/// Plays (accepting offers, loans first) until `stop` holds on the state.
fn play_until(seed: u32, pos: Position, stop: impl Fn(&GameState) -> bool) -> GameState {
    let mut e = new_career(seed, pos);
    for _ in 0..20_000 {
        if stop(e.state.as_ref().unwrap()) {
            return e.state.unwrap();
        }
        let cmd = step_with(&mut e, true).expect("career ended before the wanted state");
        if e.apply(&cmd).is_err() {
            e.apply(&Command::AdvanceWeek).expect("stuck");
        }
    }
    panic!("wanted state never reached");
}

fn refused(s: &GameState, what: &str) {
    assert!(s.validate().is_err(), "{what}: state accepted");
}

#[test]
fn contract_and_loan_clubs_must_exist() {
    // Real states with a signed contract and with a loan are valid...
    let s = play_until(88, Position::Gk, |s| s.career.contract.is_some());
    assert!(s.validate().is_ok());
    let mut bad = s.clone();
    bad.career.contract.as_mut().unwrap().club = 65000;
    assert!(
        bad.validate().unwrap_err().contains("65000"),
        "contract club"
    );

    let s = play_until(88, Position::Gk, |s| s.career.loan.is_some());
    assert!(s.validate().is_ok());
    assert!(s.career.loan.as_ref().unwrap().season >= s.date.season);
    let mut bad = s.clone();
    bad.career.loan.as_mut().unwrap().club = 65000;
    assert!(bad.validate().unwrap_err().contains("65000"), "loan club");
    let mut bad = s.clone();
    bad.career.loan.as_mut().unwrap().parent = 65000;
    assert!(bad.validate().unwrap_err().contains("65000"), "loan parent");
}

#[test]
fn a_past_loan_may_name_a_club_that_no_longer_exists() {
    // Youth and national clubs are pruned: the history is not validated.
    let mut s = play_until(88, Position::Gk, |s| s.career.loan.is_some());
    let loan = s.career.loan.as_mut().unwrap();
    loan.club = 65000;
    loan.parent = 65001;
    s.date.season = loan.season + 1;
    assert!(s.validate().is_ok());
}

#[test]
fn a_contract_for_next_season_with_an_unknown_club_is_refused() {
    // Regression: validate() used to accept this state, and StartNextSeason
    // then panicked in `club_by_id_mut` ("club exists") and poisoned the
    // desktop mutex.
    let s = play_until(7, Position::St, |s| {
        s.phase == Phase::SeasonEnd
            && s.offers
                .iter()
                .any(|o| o.offer.kind == fl_domain::employment::OfferKind::Contract)
    });
    let mut e = Engine::from_state(s);
    let offer = e
        .view()
        .unwrap()
        .contract
        .offers
        .iter()
        .find(|o| o.kind == fl_domain::employment::OfferKind::Contract)
        .unwrap()
        .id;
    e.apply(&Command::AnswerOffer {
        offer,
        accept: true,
    })
    .unwrap();
    let mut s = e.state.unwrap();
    let c = s.career.contract.as_mut().expect("signed contract");
    assert!(c.start_season > s.date.season, "starts next season");
    c.club = 65000;
    assert!(s.validate().unwrap_err().contains("65000"));
}

#[test]
fn offers_and_national_teams_are_checked() {
    let s = play_until(88, Position::Gk, |s| !s.offers.is_empty());
    let mut bad = s.clone();
    bad.offers[0].offer.club = 65000;
    refused(&bad, "offer club");
    let mut bad = s.clone();
    let dup = bad.offers[0].clone();
    bad.offers
        .extend(vec![dup; fl_simulation::state::limits::OFFERS]);
    assert!(bad.validate().unwrap_err().contains("offers"));

    assert!(!s.international.teams.is_empty(), "teams to mutate");
    let mut bad = s.clone();
    bad.international.teams[0].club = 65000;
    refused(&bad, "national team club");
    let mut bad = s.clone();
    bad.international.current = Some(65000);
    refused(&bad, "current national team");
    let mut bad = s.clone();
    let t = bad.international.teams[0].clone();
    bad.international.teams = vec![t; fl_simulation::state::limits::NATIONAL_TEAMS + 1];
    assert!(bad.validate().unwrap_err().contains("national teams"));
}

#[test]
fn leagues_and_player_keys_are_checked() {
    let s = play_until(7, Position::St, |s| !s.leagues.is_empty());
    let mut bad = s.clone();
    bad.leagues[0].clubs.push(65000);
    refused(&bad, "league club");
    let mut bad = s.clone();
    let f = bad.leagues[0]
        .fixtures
        .first_mut()
        .expect("league fixtures");
    f.home = 65000;
    refused(&bad, "league fixture club");
    let mut bad = s.clone();
    let l = bad.leagues[0].clone();
    bad.leagues = vec![l; fl_simulation::state::limits::COMPETITIONS + 1];
    assert!(bad.validate().unwrap_err().contains("leagues"));

    // A player stored under another id.
    let mut bad = s.clone();
    let (&k, _) = bad
        .players
        .iter()
        .find(|(k, _)| **k != bad.career.player)
        .unwrap();
    let mut p = bad.players.remove(&k).unwrap();
    p.id = k + 1;
    bad.players.insert(k, p);
    assert!(bad.validate().unwrap_err().contains("another id"));
}

#[test]
fn match_in_progress_is_checked() {
    let s = play_until(7, Position::St, |s| s.session.is_some());
    assert!(s.validate().is_ok());
    let session = |s: &GameState| s.session.clone().unwrap();
    let mut bad = s.clone();
    bad.session.as_mut().unwrap().fixture.home = 65000;
    refused(&bad, "match home club");
    let mut bad = s.clone();
    bad.session.as_mut().unwrap().sides[1].club = 65000;
    refused(&bad, "match side club");
    let mut bad = s.clone();
    let line = session(&s).lines.into_iter().next().expect("lines");
    bad.session
        .as_mut()
        .unwrap()
        .lines
        .insert(4_000_000, line.1);
    assert!(bad.validate().unwrap_err().contains("4000000"), "lines");
    let mut bad = s.clone();
    bad.session.as_mut().unwrap().sides[0].bench.push(4_000_000);
    assert!(bad.validate().unwrap_err().contains("4000000"), "bench");
    let mut bad = s.clone();
    let side = &mut bad.session.as_mut().unwrap().sides[0];
    side.on_pitch[0].id = 4_000_000;
    assert!(bad.validate().unwrap_err().contains("4000000"), "on_pitch");
    let mut bad = s.clone();
    bad.session.as_mut().unwrap().protagonist = Some(4_000_000);
    assert!(
        bad.validate().unwrap_err().contains("4000000"),
        "protagonist"
    );
    let mut bad = s.clone();
    let m = bad.session.as_mut().unwrap();
    m.protagonist = None;
    m.protagonist_side = Some(fl_domain::matchday::Side::Home);
    refused(&bad, "protagonist side without protagonist");
    let mut bad = s.clone();
    let filler = session(&s).sides[0].bench.first().copied().unwrap_or(1);
    let m = bad.session.as_mut().unwrap();
    m.sides[0].bench = vec![filler; fl_simulation::state::limits::MATCH_PLAYERS + 1];
    assert!(bad.validate().unwrap_err().contains("match bench"));
    let mut bad = s.clone();
    let m = bad.session.as_mut().unwrap();
    m.sides[0].on_pitch =
        vec![m.sides[0].on_pitch[0].clone(); fl_simulation::state::limits::MATCH_PLAYERS + 1];
    assert!(bad.validate().unwrap_err().contains("match side"));
}

#[test]
fn every_collection_bound_is_enforced() {
    use fl_simulation::state::limits;
    let s = state();
    let mut bad = s.clone();
    bad.clubs[0].squad = vec![*bad.players.keys().next().unwrap(); limits::SQUAD + 1];
    assert!(bad.validate().unwrap_err().contains("squad"));
    let mut bad = s.clone();
    let j = bad.career.journal.first().cloned().expect("journal entry");
    bad.career.journal = vec![j; limits::JOURNAL + 1];
    assert!(bad.validate().unwrap_err().contains("journal"));
    let mut bad = s.clone();
    let c = bad.clubs[0].clone();
    bad.clubs = vec![c; limits::CLUBS + 1];
    assert!(bad.validate().unwrap_err().contains("clubs"));
    let mut bad = s.clone();
    let fx = bad.competition.fixtures[0].clone();
    bad.competition.fixtures = vec![fx; limits::FIXTURES + 1];
    assert!(bad.validate().unwrap_err().contains("competition"));
}

#[test]
fn remaining_bounds_and_match_rules_are_enforced() {
    use fl_simulation::state::limits;
    let s = state();

    let mut bad = s.clone();
    let p = bad.players.values().next().cloned().expect("a player");
    bad.players = (0..=limits::PLAYERS as u32)
        .map(|i| {
            let mut q = p.clone();
            q.id = i;
            (i, q)
        })
        .collect();
    assert!(bad.validate().unwrap_err().contains("players"), "players");

    let mut bad = s.clone();
    let rel = bad
        .career
        .relationships
        .values()
        .next()
        .cloned()
        .expect("a real career has relationships");
    bad.career.relationships = (0..=limits::RELATIONSHIPS as u32)
        .map(|i| (i, rel.clone()))
        .collect();
    assert!(
        bad.validate().unwrap_err().contains("relationships"),
        "relationships"
    );

    let mut bad = s.clone();
    let club = bad.competition.clubs[0];
    bad.competition.clubs = vec![club; limits::CLUBS + 1];
    let err = bad.validate().unwrap_err();
    assert!(
        err.contains("competition") && err.contains("entries"),
        "comp.clubs: {err}"
    );
}

#[test]
fn match_away_club_lines_bound_and_pending_are_enforced() {
    use fl_simulation::state::limits;
    let s = play_until(7, Position::St, |s| s.session.is_some());

    let mut bad = s.clone();
    bad.session.as_mut().unwrap().fixture.away = 65000;
    assert!(bad.validate().unwrap_err().contains("65000"), "away");

    let mut bad = s.clone();
    let m = bad.session.as_mut().unwrap();
    let line = m.lines.values().next().cloned().expect("lines");
    m.lines = (0..=limits::MATCH_PLAYERS as u32)
        .map(|i| (i, line.clone()))
        .collect();
    assert!(
        bad.validate().unwrap_err().contains("match lines"),
        "match lines"
    );

    // A real state awaiting a QTE intervention (needs auto_qte off).
    let mut e = Engine::new();
    let mut input = default_input(7, Position::St);
    input.settings.auto_qte = false;
    e.apply(&Command::NewCareer { input }).unwrap();
    let mut s = None;
    for _ in 0..2_000 {
        let st = e.state.as_ref().unwrap();
        if st.session.as_ref().is_some_and(|m| m.pending.is_some()) {
            s = Some(st.clone());
            break;
        }
        let cmd = match e.view().expect("view").phase {
            Phase::Match => Command::MatchContinue,
            _ => step_with(&mut e, false).expect("career ended"),
        };
        if e.apply(&cmd).is_err() {
            e.apply(&Command::AdvanceWeek).expect("stuck");
        }
    }
    let s = s.expect("an intervention was reached");
    assert!(s.validate().is_ok());
    let mut bad = s.clone();
    let m = bad.session.as_mut().unwrap();
    m.protagonist = None;
    m.protagonist_side = None;
    assert!(
        bad.validate().unwrap_err().contains("intervention"),
        "pending without protagonist"
    );
}
