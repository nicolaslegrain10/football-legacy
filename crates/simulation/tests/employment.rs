//! Lot 9: first professional contract, agents, negotiation.

use fl_domain::contracts::{Command, Phase};
use fl_domain::employment::*;
use fl_domain::player::Position;
use fl_domain::Attributes;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::{employment, replay, Engine, GameState};

fn engine(seed: u32, pos: Position) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, pos),
    })
    .unwrap();
    e
}

/// One season played, then the character is made `age` years old with a
/// uniform level, and the season review is computed again.
fn review_at(seed: u32, pos: Position, age: u8, level: f32, agent: Option<&str>) -> Engine {
    let mut e = engine(seed, pos);
    play_season(&mut e, seed as u64, 5000);
    let s = e.state.as_mut().unwrap();
    assert_eq!(s.phase, Phase::SeasonEnd);
    set_level(s, age, level);
    s.career.agent = agent.map(str::to_string);
    employment::season_end(s);
    e
}

fn set_level(s: &mut GameState, age: u8, level: f32) {
    let p = s.protagonist_mut();
    p.age = age;
    p.attributes = Attributes::uniform(level);
    p.state.form = 50.0;
    p.state.coach_confidence = 50.0;
}

fn offers(e: &Engine) -> Vec<ContractOffer> {
    e.view().unwrap().contract.offers
}

fn journal_has(e: &Engine, key: &str) -> bool {
    e.state
        .as_ref()
        .unwrap()
        .career
        .journal
        .iter()
        .any(|j| j.key == key)
}

#[test]
fn no_professional_offer_before_seventeen() {
    let e = review_at(3, Position::St, 16, 80.0, Some("agent_morel"));
    assert!(offers(&e).is_empty());
}

#[test]
fn an_amateur_without_agent_or_scouts_gets_no_offer() {
    let e = review_at(3, Position::St, 17, 70.0, None);
    // Bellerive is an amateur club and nobody represents the character.
    assert!(offers(&e).is_empty());
}

#[test]
fn an_agent_network_brings_outside_offers_for_a_good_player() {
    let small = review_at(3, Position::St, 17, 62.0, Some("agent_roux"));
    let big = review_at(3, Position::St, 17, 62.0, Some("agent_morel"));
    assert_eq!(offers(&small).len(), 1);
    assert!(offers(&big).len() >= 2, "{:?}", offers(&big));
    assert!(offers(&big).iter().all(|o| !o.from_current_club));
    assert!(journal_has(&big, "journal.contract_offers"));
}

#[test]
fn a_weak_player_gets_nothing_even_with_an_agent() {
    let e = review_at(3, Position::St, 17, 35.0, Some("agent_morel"));
    assert!(offers(&e).is_empty());
}

#[test]
fn better_players_get_better_roles_and_wages() {
    let mid = review_at(5, Position::St, 17, 58.0, Some("agent_baptiste"));
    let top = review_at(5, Position::St, 17, 72.0, Some("agent_baptiste"));
    let first = |e: &Engine| offers(e)[0].clone();
    let (m, t) = (first(&mid), first(&top));
    assert_eq!(m.club, t.club, "same club approached");
    assert!(t.terms.role >= m.terms.role);
    assert!(t.terms.monthly_wage > m.terms.monthly_wage);
    // Fictional but plausible first salaries.
    for o in [m, t] {
        assert!((800..=12_000).contains(&o.terms.monthly_wage), "{o:?}");
        assert!((1..=4).contains(&o.terms.years));
        assert_eq!(o.status, OfferStatus::Open);
    }
}

#[test]
fn a_goalkeeper_of_the_same_level_is_also_offered_a_contract() {
    let gk = review_at(3, Position::Gk, 17, 62.0, Some("agent_morel"));
    assert!(!offers(&gk).is_empty());
}

#[test]
fn modest_demands_are_signed_and_close_every_other_offer() {
    let mut e = review_at(3, Position::St, 17, 64.0, Some("agent_morel"));
    let all = offers(&e);
    assert!(all.len() >= 2);
    let first = all[0].clone();
    let mut ask = first.terms.clone();
    ask.monthly_wage += 50;
    e.apply(&Command::NegotiateOffer {
        offer: first.id,
        terms: ask.clone(),
    })
    .unwrap();
    let v = e.view().unwrap();
    let c = v.contract.current.clone().expect("signed");
    assert_eq!(c.terms, ask);
    assert_eq!(c.club, first.club);
    assert_eq!(c.start_season, v.date.season + 1);
    assert_eq!(c.end_season, v.date.season + ask.years as u16);
    let statuses: Vec<_> = v.contract.offers.iter().map(|o| o.status).collect();
    assert_eq!(
        statuses
            .iter()
            .filter(|s| **s == OfferStatus::Signed)
            .count(),
        1
    );
    assert!(statuses
        .iter()
        .all(|s| matches!(s, OfferStatus::Signed | OfferStatus::Superseded)));
    // No second contract can be signed.
    let other = all[1].id;
    assert!(e
        .apply(&Command::AnswerOffer {
            offer: other,
            accept: true
        })
        .is_err());
}

#[test]
fn absurd_demands_end_the_talks_within_the_round_limit() {
    let mut e = review_at(3, Position::St, 17, 62.0, Some("agent_roux"));
    let o = offers(&e)[0].clone();
    let ask = ContractTerms {
        role: SquadRole::Starter,
        years: 1,
        monthly_wage: 500_000,
        extension_clause: true,
    };
    let mut rounds = 0;
    while offers(&e)[0].status == OfferStatus::Open && !offers(&e)[0].final_offer {
        e.apply(&Command::NegotiateOffer {
            offer: o.id,
            terms: ask.clone(),
        })
        .unwrap();
        rounds += 1;
        assert!(rounds <= o.max_rounds);
    }
    let after = offers(&e)[0].clone();
    assert!(e.view().unwrap().contract.current.is_none());
    assert!(matches!(
        after.status,
        OfferStatus::Withdrawn | OfferStatus::Open
    ));
}

#[test]
fn counter_offers_move_towards_the_demand_and_stay_within_the_club_limits() {
    let mut e = review_at(5, Position::St, 17, 66.0, Some("agent_kessler"));
    let o = offers(&e)[0].clone();
    let ask = ContractTerms {
        monthly_wage: o.terms.monthly_wage * 2,
        ..o.terms.clone()
    };
    e.apply(&Command::NegotiateOffer {
        offer: o.id,
        terms: ask.clone(),
    })
    .unwrap();
    let c = offers(&e)[0].clone();
    assert_eq!(c.status, OfferStatus::Open);
    assert!(c.terms.monthly_wage > o.terms.monthly_wage);
    assert!(c.terms.monthly_wage < ask.monthly_wage);
    // Accepting the club's own counter always signs.
    e.apply(&Command::AnswerOffer {
        offer: o.id,
        accept: true,
    })
    .unwrap();
    assert_eq!(e.view().unwrap().contract.current.unwrap().terms, c.terms);
}

#[test]
fn negotiation_is_deterministic_and_replayable() {
    let run = || {
        let mut e = review_at(7, Position::St, 17, 65.0, Some("agent_kessler"));
        let o = offers(&e)[0].clone();
        let ask = ContractTerms {
            role: SquadRole::Starter,
            years: 2,
            monthly_wage: o.terms.monthly_wage * 3 / 2,
            extension_clause: true,
        };
        e.apply(&Command::NegotiateOffer {
            offer: o.id,
            terms: ask,
        })
        .unwrap();
        e
    };
    assert_eq!(run().state, run().state);
    // Commands are logged, so a replay of an untouched career matches.
    let mut e = engine(11, Position::St);
    play_season(&mut e, 11, 5000);
    let s = e.state.clone().unwrap();
    assert_eq!(replay(&s.origin, &s.command_log).unwrap(), s);
}

#[test]
fn offers_cannot_be_handled_outside_the_season_review() {
    let mut e = engine(3, Position::St);
    assert!(e
        .apply(&Command::AnswerOffer {
            offer: 1,
            accept: true
        })
        .is_err());
}

#[test]
fn signing_elsewhere_moves_the_character_at_the_new_season() {
    let mut e = review_at(3, Position::St, 17, 64.0, Some("agent_morel"));
    let o = offers(&e)[0].clone();
    e.apply(&Command::AnswerOffer {
        offer: o.id,
        accept: true,
    })
    .unwrap();
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    // At 18, a contract signed with an academy is taken over by its senior club.
    let c = s.career.contract.clone().unwrap();
    assert_eq!(s.club, c.club);
    if c.club != o.club {
        assert!(journal_has(&e, "journal.first_team"));
    }
    assert!(s.club_ref().squad.contains(&s.career.player));
    assert!(s.competition.clubs.contains(&s.club));
    assert!(s
        .clubs
        .iter()
        .filter(|x| x.id != s.club)
        .all(|x| !x.squad.contains(&s.career.player)));
    assert!(s.offers.is_empty());
    assert!(journal_has(&e, "journal.joined_club"));
    // The promised role sets a minimum of trust from the coach.
    assert!(s.protagonist().state.coach_confidence >= 42.0);
}

#[test]
fn unanswered_offers_expire_with_the_new_season() {
    let mut e = review_at(3, Position::St, 17, 64.0, Some("agent_morel"));
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    assert!(s.career.contract.is_none());
    assert!(s.offers.is_empty());
    // Unsigned at 18: the youth player moves up to his club's senior team.
    assert_eq!(s.club_ref().name, "Bellerive Athletic");
    assert!(journal_has(&e, "journal.senior_football"));
}

#[test]
fn an_academy_releases_a_player_far_below_its_level() {
    let mut e = review_at(3, Position::St, 17, 64.0, Some("agent_morel"));
    let s = e.state.as_mut().unwrap();
    let academy = s
        .clubs
        .iter()
        .find(|c| c.name == "Académie Racing Côte-d'Opale")
        .unwrap()
        .id;
    let mut rng = fl_simulation::rng::Rng::stream(1, "test", &[]);
    fl_simulation::career::transfer_protagonist(s, academy, &mut rng);
    set_level(s, 17, 30.0);
    employment::season_end(s);
    assert!(offers(&e).is_empty());
    assert!(journal_has(&e, "journal.released"));
    assert!(e.state.as_ref().unwrap().career.has_flag("released"));
}

#[test]
fn the_extension_clause_is_triggered_when_the_player_is_still_wanted() {
    let mut e = review_at(3, Position::St, 17, 70.0, Some("agent_morel"));
    let o = offers(&e)[0].clone();
    let ask = ContractTerms {
        years: 2,
        extension_clause: true,
        ..o.terms.clone()
    };
    e.apply(&Command::NegotiateOffer {
        offer: o.id,
        terms: ask,
    })
    .unwrap();
    let signed = e.view().unwrap().contract.current.expect("signed");
    assert!(signed.terms.extension_clause);
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_mut().unwrap();
    s.date.season = signed.end_season;
    s.phase = Phase::SeasonEnd;
    set_level(s, 19, 90.0);
    employment::season_end(s);
    let c = e.view().unwrap().contract.current.unwrap();
    assert_eq!(c.end_season, signed.end_season + 1);
    assert!(!c.terms.extension_clause);
    assert!(offers(&e).is_empty());
}

#[test]
fn saves_from_before_lot_9_still_load() {
    let mut e = engine(3, Position::St);
    play_season(&mut e, 3, 5000);
    let mut json: serde_json::Value = serde_json::to_value(e.state.as_ref().unwrap()).unwrap();
    json.as_object_mut().unwrap().remove("offers");
    let career = json["career"].as_object_mut().unwrap();
    for k in ["contract", "agent", "contract_history"] {
        career.remove(k);
    }
    let s: GameState = serde_json::from_value(json).unwrap();
    assert!(s.career.contract.is_none() && s.career.agent.is_none() && s.offers.is_empty());
}

#[test]
fn hiring_an_agent_through_the_event_is_recorded() {
    let mut e = engine(3, Position::St);
    let s = e.state.as_mut().unwrap();
    s.narrative.active = None;
    s.protagonist_mut().age = 16;
    s.date.week = 3;
    assert!(fl_simulation::narrative::trigger(s, "agent_approach"));
    let v = e.view().unwrap();
    let ev = v.pending_event.unwrap();
    assert_eq!(ev.params["agent_baptiste"], "Samuel Baptiste");
    // Prestige agents only follow academy players.
    assert!(
        !ev.choices
            .iter()
            .find(|c| c.id == "prestige")
            .unwrap()
            .available
    );
    e.apply(&Command::ResolveEvent {
        choice: "playing_time".into(),
    })
    .unwrap();
    let v = e.view().unwrap();
    assert_eq!(v.contract.agent.unwrap().id, "agent_baptiste");
    assert!(journal_has(&e, "journal.agent_hired"));
}
