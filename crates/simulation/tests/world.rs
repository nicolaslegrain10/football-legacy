//! Lot 11: countries, simulation levels, retirements and youth intake.

use fl_domain::contracts::Command;
use fl_domain::employment::*;
use fl_domain::player::Position;
use fl_domain::world::Fixture;
use fl_domain::Attributes;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::worldgen::SQUAD_TEMPLATE;
use fl_simulation::{lifecycle, pyramid, quick_match, Engine, GameState};

fn engine(seed: u32) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    e
}

/// A career that has just entered senior football (age 18).
fn senior(seed: u32) -> Engine {
    let mut e = engine(seed);
    play_season(&mut e, seed as u64, 5000);
    let s = e.state.as_mut().unwrap();
    s.protagonist_mut().age = 17;
    s.offers.clear();
    e.apply(&Command::StartNextSeason).unwrap();
    e
}

fn club_id(s: &GameState, name: &str) -> fl_domain::ClubId {
    s.clubs.iter().find(|c| c.name == name).unwrap().id
}

#[test]
fn a_statistical_match_is_consistent_with_its_goal_events() {
    let e = senior(4);
    let s = e.state.as_ref().unwrap();
    let home = s.club_by_id(club_id(s, "SC Ribeira Funda")).clone();
    let away = s.club_by_id(club_id(s, "FC Lagoa Azul")).clone();
    for id in 0..200u32 {
        let f = Fixture {
            id: 900_000 + id,
            week: 2,
            home: home.id,
            away: away.id,
            result: None,
        };
        let r = quick_match::simulate(s.seed, &f, &home, &away, &s.players, 45);
        let goals = |side| r.events.iter().filter(|e| e.side == side).count() as u8;
        assert_eq!(goals(fl_domain::matchday::Side::Home), r.home_goals);
        assert_eq!(goals(fl_domain::matchday::Side::Away), r.away_goals);
        let line_goals: u8 = r.lines.iter().map(|l| l.goals).sum();
        let line_assists: u8 = r.lines.iter().map(|l| l.assists).sum();
        assert_eq!(line_goals, r.home_goals + r.away_goals);
        assert!(line_assists <= line_goals);
        assert_eq!(r.lines.len(), 22);
        assert!(r
            .lines
            .iter()
            .all(|l| l.minutes == 90 && (4.0..=10.0).contains(&l.rating)));
        // Same inputs, same match.
        assert_eq!(
            r,
            quick_match::simulate(s.seed, &f, &home, &away, &s.players, 45)
        );
    }
}

#[test]
fn the_stronger_side_wins_more_statistical_matches() {
    let e = senior(4);
    let s = e.state.as_ref().unwrap();
    let strong = s.club_by_id(club_id(s, "SC Ribeira Funda")).clone();
    let weak = s.club_by_id(club_id(s, "Bellerive Athletic")).clone();
    let (mut w, mut l, mut goals) = (0, 0, 0u32);
    for id in 0..400u32 {
        let f = Fixture {
            id: 800_000 + id,
            week: 2,
            home: weak.id,
            away: strong.id,
            result: None,
        };
        let r = quick_match::simulate(s.seed, &f, &weak, &strong, &s.players, 45);
        goals += (r.home_goals + r.away_goals) as u32;
        if r.away_goals > r.home_goals {
            w += 1;
        } else if r.away_goals < r.home_goals {
            l += 1;
        }
    }
    assert!(w > 3 * l, "strong {w} wins, {l} losses");
    let per_match = goals as f32 / 400.0;
    assert!((1.5..5.0).contains(&per_match), "{per_match}");
}

#[test]
fn leagues_abroad_are_played_and_their_players_are_mostly_local() {
    let mut e = senior(4);
    play_season(&mut e, 4, 5000);
    let s = e.state.as_ref().unwrap();
    let por = s
        .leagues
        .iter()
        .find(|c| c.id == "liga_costa_atlantica")
        .unwrap();
    assert!(por.fixtures.iter().all(|f| f.result.is_some()));
    let scored: u32 = por
        .fixtures
        .iter()
        .map(|f| f.result.as_ref().unwrap())
        .map(|r| (r.home_goals + r.away_goals) as u32)
        .sum();
    let players: Vec<_> = por
        .clubs
        .iter()
        .flat_map(|c| s.club_by_id(*c).squad.iter())
        .map(|id| &s.players[id])
        .collect();
    assert_eq!(scored, players.iter().map(|p| p.season.goals).sum::<u32>());
    let local = players.iter().filter(|p| p.nationality == "POR").count();
    assert!(local * 10 >= players.len() * 7, "{local}/{}", players.len());
}

#[test]
fn signing_abroad_moves_the_character_and_his_new_country_gets_the_detail() {
    let mut e = senior(4);
    play_season(&mut e, 4, 5000);
    let s = e.state.as_mut().unwrap();
    let club = club_id(s, "KV Scheldeboord");
    let season = s.date.season;
    s.career.contract = Some(PlayerContract {
        club,
        club_name: "KV Scheldeboord".into(),
        terms: ContractTerms {
            role: SquadRole::Rotation,
            years: 2,
            monthly_wage: 4000,
            extension_clause: false,
        },
        start_season: season + 1,
        end_season: season + 2,
        signed_age: 18,
        agent: None,
    });
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.club, club);
    assert_eq!(s.competition.id, "ligue_deux_rives");
    assert_eq!(pyramid::home_country(s), "BEL");
    play_season(&mut e, 4, 5000);
    let s = e.state.as_ref().unwrap();
    // French divisions keep playing (now at the statistical level).
    for c in &s.leagues {
        assert!(c.fixtures.iter().all(|f| f.result.is_some()), "{}", c.id);
    }
}

#[test]
fn without_a_connected_agent_no_club_abroad_calls() {
    for agent in [None, Some("agent_roux"), Some("agent_baptiste")] {
        let mut e = senior(4);
        play_season(&mut e, 4, 5000);
        let s = e.state.as_mut().unwrap();
        s.career.agent = agent.map(str::to_string);
        s.protagonist_mut().attributes = Attributes::uniform(85.0);
        fl_simulation::employment::season_end(s);
        for o in &s.offers {
            let c = pyramid::division_of(s, o.offer.club).map(|d| d.country.clone());
            assert_ne!(c.as_deref(), Some("POR"));
            assert_ne!(c.as_deref(), Some("BEL"));
        }
    }
}

#[test]
fn veterans_retire_and_academies_refill_the_squads() {
    let mut e = senior(6);
    let mut retired = 0;
    for _ in 0..6 {
        play_season(&mut e, 6, 5000);
        let s = e.state.as_mut().unwrap();
        s.offers.clear();
        e.apply(&Command::StartNextSeason).unwrap();
        let s = e.state.as_ref().unwrap();
        retired += s
            .career
            .journal
            .iter()
            .filter(|j| j.key == "journal.teammate_retired")
            .count();
        let me = s.career.player;
        for c in &s.clubs {
            if pyramid::division_of(s, c.id).is_none() {
                continue;
            }
            for (pos, n) in SQUAD_TEMPLATE {
                let have = c
                    .squad
                    .iter()
                    .filter(|id| **id != me && s.players[*id].position == *pos)
                    .count();
                assert!(have >= *n as usize - 1, "{} {pos:?}: {have}", c.name);
            }
            for id in &c.squad {
                let p = &s.players[id];
                assert!(!p.retired);
                assert!(p.age <= 37 || *id == me, "{} is {}", p.full_name(), p.age);
            }
        }
        // Retired strangers are dropped; the ones the character knows stay.
        assert!(s
            .players
            .values()
            .filter(|p| p.retired)
            .all(|p| s.career.relationships.contains_key(&p.id)));
    }
    let _ = retired;
    assert_eq!(lifecycle::retirement_chance(32), 0.0);
    assert_eq!(lifecycle::retirement_chance(38), 1.0);
}
