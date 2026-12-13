//! Lot 10: senior divisions, promotion and relegation, loans and transfers.

use fl_domain::contracts::{Command, Phase};
use fl_domain::employment::*;
use fl_domain::player::Position;
use fl_domain::Attributes;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::{employment, pyramid, replay, Engine, GameState};
use std::collections::BTreeSet;

fn engine(seed: u32) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    e
}

fn set_level(s: &mut GameState, age: u8, level: f32) {
    let p = s.protagonist_mut();
    p.age = age;
    p.attributes = Attributes::uniform(level);
    p.state.form = 50.0;
    p.state.coach_confidence = 50.0;
}

/// Plays one season, then makes the character 17 so that the next season
/// starts in the senior world.
fn at_seventeen(seed: u32, level: f32) -> Engine {
    let mut e = engine(seed);
    play_season(&mut e, seed as u64, 5000);
    let s = e.state.as_mut().unwrap();
    set_level(s, 17, level);
    s.offers.clear();
    e
}

fn journal_has(s: &GameState, key: &str) -> bool {
    s.career.journal.iter().any(|j| j.key == key)
}

fn division_names(s: &GameState) -> Vec<(String, usize)> {
    std::iter::once(&s.competition)
        .chain(s.leagues.iter())
        .map(|c| (c.id.clone(), c.clubs.len()))
        .collect()
}

#[test]
fn young_careers_do_not_simulate_senior_divisions() {
    let mut e = engine(5);
    for _ in 0..3 {
        play_season(&mut e, 5, 5000);
        e.apply(&Command::StartNextSeason).unwrap();
    }
    assert!(e.state.as_ref().unwrap().leagues.is_empty());
}

#[test]
fn at_eighteen_an_unsigned_player_joins_the_senior_pyramid() {
    let mut e = at_seventeen(5, 50.0);
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.protagonist().age, 18);
    assert_eq!(s.competition.id, "national");
    assert_eq!(s.club_ref().name, "Bellerive Athletic");
    let mut ids: Vec<_> = division_names(s);
    ids.sort();
    assert_eq!(
        ids,
        vec![
            ("liga_costa_atlantica".into(), 18),
            ("ligue_deux_rives".into(), 18),
            ("ligue_pro_1".into(), 18),
            ("ligue_pro_2".into(), 18),
            ("national".into(), 18)
        ]
    );
    // Fixture ids are unique across divisions.
    let all: Vec<u32> = std::iter::once(&s.competition)
        .chain(s.leagues.iter())
        .flat_map(|c| c.fixtures.iter().map(|f| f.id))
        .collect();
    assert_eq!(all.len(), all.iter().collect::<BTreeSet<_>>().len());
    // Senior squads have senior ages.
    let pro = s.leagues.iter().find(|c| c.id == "ligue_pro_1").unwrap();
    for id in &s.club_by_id(pro.clubs[0]).squad {
        assert!(s.players[id].age >= 18);
    }
}

#[test]
fn background_divisions_are_played_and_produce_statistics() {
    let mut e = at_seventeen(5, 50.0);
    e.apply(&Command::StartNextSeason).unwrap();
    play_season(&mut e, 5, 5000);
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.phase, Phase::SeasonEnd);
    for c in &s.leagues {
        assert!(c.fixtures.iter().all(|f| f.result.is_some()), "{}", c.id);
    }
    // Statistics come from simulated matches in every division.
    let d1 = s.leagues.iter().find(|c| c.id == "ligue_pro_1").unwrap();
    let goals_table: u32 = d1
        .fixtures
        .iter()
        .map(|f| f.result.as_ref().unwrap())
        .map(|r| (r.home_goals + r.away_goals) as u32)
        .sum();
    let goals_players: u32 = d1
        .clubs
        .iter()
        .flat_map(|c| s.club_by_id(*c).squad.iter())
        .map(|id| s.players[id].season.goals)
        .sum();
    assert_eq!(goals_table, goals_players);
}

#[test]
fn promotion_and_relegation_swap_clubs_between_divisions() {
    let mut e = at_seventeen(5, 50.0);
    e.apply(&Command::StartNextSeason).unwrap();
    play_season(&mut e, 5, 5000);
    let before = e.view().unwrap();
    let table = |key: &str| {
        std::iter::once(&before.league)
            .chain(before.other_leagues.iter())
            .find(|l| l.name_key == key)
            .unwrap()
            .table
            .iter()
            .map(|r| r.club)
            .collect::<Vec<_>>()
    };
    let (d1, d2, d3) = (
        table("competition.ligue_pro_1"),
        table("competition.ligue_pro_2"),
        table("competition.national"),
    );
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    let members = |id: &str| {
        std::iter::once(&s.competition)
            .chain(s.leagues.iter())
            .find(|c| c.id == id)
            .unwrap()
            .clubs
            .clone()
    };
    let (n1, n2, n3) = (
        members("ligue_pro_1"),
        members("ligue_pro_2"),
        members("national"),
    );
    // Two clubs go up and two go down between neighbouring divisions.
    assert!(d2[..2].iter().all(|c| n1.contains(c)));
    assert!(d1[16..].iter().all(|c| !n1.contains(c) && n2.contains(c)));
    assert!(d3[..2].iter().all(|c| n2.contains(c) && !n3.contains(c)));
    assert!(d2[16..].iter().all(|c| !n2.contains(c) && n3.contains(c)));
    assert_eq!((n1.len(), n2.len(), n3.len()), (18, 18, 18));
}

#[test]
fn an_academy_contract_leads_to_the_first_team_at_eighteen() {
    let mut e = at_seventeen(3, 64.0);
    let s = e.state.as_mut().unwrap();
    s.career.agent = Some("agent_baptiste".into());
    s.phase = Phase::SeasonEnd;
    employment::season_end(s);
    let o = s
        .offers
        .iter()
        .find(|o| {
            o.offer.club_name.starts_with("Académie") || o.offer.club_name.starts_with("Pôle")
        })
        .map(|o| o.offer.clone())
        .expect("an academy offer");
    e.apply(&Command::AnswerOffer {
        offer: o.id,
        accept: true,
    })
    .unwrap();
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    let c = s.career.contract.as_ref().unwrap();
    assert_ne!(c.club, o.club);
    assert_eq!(c.club, s.club);
    assert!(pyramid::division_of(s, s.club).unwrap().tier <= 2);
    assert!(journal_has(s, "journal.first_team"));
}

/// A senior professional on a running contract, for transfer and loan tests.
fn pro_at(seed: u32, level: f32, club_name: &str, minutes: u32) -> Engine {
    let mut e = at_seventeen(seed, 50.0);
    e.apply(&Command::StartNextSeason).unwrap();
    play_season(&mut e, seed as u64, 5000);
    let s = e.state.as_mut().unwrap();
    let club = s.clubs.iter().find(|c| c.name == club_name).unwrap().id;
    let mut rng = fl_simulation::rng::Rng::stream(1, "test", &[]);
    fl_simulation::career::transfer_protagonist(s, club, &mut rng);
    s.competition = s
        .leagues
        .iter()
        .find(|c| c.clubs.contains(&club))
        .cloned()
        .unwrap_or_else(|| s.competition.clone());
    let season = s.date.season;
    s.career.contract = Some(PlayerContract {
        club,
        club_name: club_name.into(),
        terms: ContractTerms {
            role: SquadRole::Prospect,
            years: 3,
            monthly_wage: 3000,
            extension_clause: false,
        },
        start_season: season - 1,
        end_season: season + 2,
        signed_age: 17,
        agent: None,
    });
    s.career.agent = Some("agent_morel".into());
    set_level(s, 19, level);
    s.protagonist_mut().season.minutes = minutes;
    e
}

#[test]
fn a_young_pro_who_does_not_play_is_offered_a_loan() {
    let mut e = pro_at(5, 55.0, "FC Vallée-Noire", 0);
    let s = e.state.as_mut().unwrap();
    employment::season_end(s);
    let loan = s
        .offers
        .iter()
        .find(|o| o.offer.kind == OfferKind::Loan)
        .map(|o| o.offer.clone())
        .expect("loan offer");
    assert!(e
        .apply(&Command::NegotiateOffer {
            offer: loan.id,
            terms: loan.terms.clone()
        })
        .is_err());
    e.apply(&Command::AnswerOffer {
        offer: loan.id,
        accept: true,
    })
    .unwrap();
    let parent = e.state.as_ref().unwrap().club;
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.club, loan.club);
    assert_eq!(s.career.contract.as_ref().unwrap().club, parent);
    assert!(journal_has(s, "journal.loan_start"));
    // After the loan season, back to the parent club.
    play_season(&mut e, 9, 5000);
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.club, parent);
    assert!(s.career.loan.is_none());
    assert!(journal_has(s, "journal.loan_end"));
}

#[test]
fn a_standout_player_attracts_transfer_bids_from_bigger_clubs() {
    let mut e = pro_at(5, 82.0, "ES des Corneilles", 900);
    let s = e.state.as_mut().unwrap();
    employment::season_end(s);
    let my_rep = 63.0;
    let bids: Vec<_> = s
        .offers
        .iter()
        .filter(|o| o.offer.kind == OfferKind::Transfer)
        .map(|o| o.offer.clone())
        .collect();
    assert!(
        !bids.is_empty(),
        "{:?}",
        s.offers.iter().map(|o| &o.offer).collect::<Vec<_>>()
    );
    for b in &bids {
        assert!(b.transfer_fee.unwrap() >= 10_000);
        let d = fl_simulation::data::GameData::embedded()
            .clubs
            .iter()
            .find(|c| c.name == b.club_name)
            .unwrap();
        assert!(d.reputation > my_rep);
    }
    let b = bids[0].clone();
    e.apply(&Command::AnswerOffer {
        offer: b.id,
        accept: true,
    })
    .unwrap();
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.career.contract.as_ref().unwrap().club, b.club);
    assert_eq!(s.career.contract_history.len(), 1);
    assert!(journal_has(s, "journal.transfer_agreed"));
    e.apply(&Command::StartNextSeason).unwrap();
    assert_eq!(e.state.as_ref().unwrap().club, b.club);
}

#[test]
fn a_player_whose_contract_runs_out_becomes_a_free_agent() {
    let mut e = pro_at(5, 40.0, "Atlantique FC", 0);
    let s = e.state.as_mut().unwrap();
    let season = s.date.season;
    s.career.contract.as_mut().unwrap().end_season = season;
    employment::season_end(s);
    assert!(s.offers.is_empty());
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    assert!(s.career.contract.is_none());
    assert!(journal_has(s, "journal.contract_ended"));
    assert_eq!(s.competition.id, "national");
}

#[test]
fn a_long_career_with_the_pyramid_replays_identically() {
    let mut e = at_seventeen(13, 60.0);
    e.apply(&Command::StartNextSeason).unwrap();
    play_season(&mut e, 13, 5000);
    let s = e.state.clone().unwrap();
    // The setup edited the state directly, so compare two runs instead.
    let mut f = at_seventeen(13, 60.0);
    f.apply(&Command::StartNextSeason).unwrap();
    play_season(&mut f, 13, 5000);
    assert_eq!(f.state.unwrap(), s);
    // And a career driven only by commands replays from its log.
    let mut g = engine(21);
    for _ in 0..5 {
        play_season(&mut g, 21, 5000);
        g.apply(&Command::StartNextSeason).unwrap();
    }
    play_season(&mut g, 21, 5000);
    let s = g.state.clone().unwrap();
    assert!(s.protagonist().age >= 18 && !s.leagues.is_empty());
    assert_eq!(replay(&s.origin, &s.command_log).unwrap(), s);
}

#[test]
fn academies_do_not_make_offers_to_adults() {
    // Regression: an 18-year-old in senior football was "transferred" to a U16 academy.
    let mut e = at_seventeen(5, 50.0);
    e.apply(&Command::StartNextSeason).unwrap();
    play_season(&mut e, 5, 5000);
    let s = e.state.as_mut().unwrap();
    s.career.agent = Some("agent_morel".into());
    set_level(s, 18, 70.0);
    employment::season_end(s);
    assert!(!s.offers.is_empty());
    for o in &s.offers {
        assert!(
            pyramid::division_of(s, o.offer.club).is_some(),
            "{}",
            o.offer.club_name
        );
    }
}
