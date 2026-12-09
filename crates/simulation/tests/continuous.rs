//! Lot 16: regressions found by the continuous-improvement audit.

use fl_domain::contracts::Command;
use fl_domain::player::Position;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::data::GameData;
use fl_simulation::Engine;

fn senior_career(seed: u32, seasons: usize) -> (Engine, std::collections::BTreeMap<String, u16>) {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    play_season(&mut e, seed as u64, 5000);
    // Jump to the end of the youth years.
    e.state.as_mut().unwrap().protagonist_mut().age = 18;
    e.state.as_mut().unwrap().offers.clear();
    e.apply(&Command::StartNextSeason).unwrap();
    let start = e.state.as_ref().unwrap().narrative.counts.clone();
    for s in 0..seasons {
        play_season(&mut e, seed as u64 + s as u64, 5000);
        e.state.as_mut().unwrap().offers.clear();
        e.apply(&Command::StartNextSeason).unwrap();
    }
    let end = e.state.as_ref().unwrap().narrative.counts.clone();
    let delta = end
        .into_iter()
        .map(|(k, v)| {
            let d = v - start.get(&k).copied().unwrap_or(0);
            (k, d)
        })
        .filter(|(_, d)| *d > 0)
        .collect();
    (e, delta)
}

#[test]
fn events_written_for_teenagers_never_reach_adults() {
    // Regression: a 25-year-old pro was told a scout "works for an academy",
    // or got advice from "a U17 player on his way to an academy".
    let youth_only: Vec<String> = GameData::embedded()
        .events
        .iter()
        .filter(|e| e.tags.iter().any(|t| t == "youth_only"))
        .map(|e| e.id.clone())
        .collect();
    assert!(youth_only.len() >= 4);
    for seed in [3, 9] {
        let (_, fired) = senior_career(seed, 5);
        for id in &youth_only {
            if id == "rival_banter" {
                continue; // allowed up to 21
            }
            assert!(
                !fired.contains_key(id),
                "{id} fired for an adult (seed {seed})"
            );
        }
    }
}

#[test]
fn youth_clubs_leave_the_world_once_the_character_is_a_senior() {
    let (e, _) = senior_career(5, 1);
    let s = e.state.as_ref().unwrap();
    assert!(s.protagonist().age >= 19);
    let data = GameData::embedded();
    let youth: Vec<&str> = data
        .competitions
        .iter()
        .filter(|c| c.tier == 0)
        .flat_map(|c| c.clubs.iter())
        .filter_map(|k| data.clubs.iter().find(|c| &c.key == k))
        .map(|c| c.name.as_str())
        .collect();
    assert!(s.clubs.iter().all(|c| !youth.contains(&c.name.as_str())));
    // Every remaining club reference points to an existing club.
    for p in s.players.values() {
        if let Some(c) = p.club {
            assert!(
                s.clubs.iter().any(|x| x.id == c),
                "{} -> {c}",
                p.full_name()
            );
        }
    }
    // Teammates the character knew are still there.
    assert!(s
        .career
        .relationships
        .keys()
        .all(|id| s.players.contains_key(id)));
}

// ---------------------------------------------------------------------------
// FOO-33: every event declares its ages.
// ---------------------------------------------------------------------------

fn career_at_age(seed: u32, age: u8) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    e.state.as_mut().unwrap().protagonist_mut().age = age;
    e
}

#[test]
fn every_event_declares_an_age_range_or_any_age() {
    let data = GameData::embedded();
    for e in &data.events {
        let bounded = e
            .conditions
            .iter()
            .any(|c| matches!(c, fl_simulation::narrative::Condition::AgeBetween { .. }));
        assert!(
            bounded || e.tags.iter().any(|t| t == "any_age"),
            "{}: event '{}' has no age range",
            e.source,
            e.id
        );
        assert!(!e.source.is_empty(), "event '{}' has no source file", e.id);
    }
    assert!(data.validate().is_empty(), "{:?}", data.validate());
}

#[test]
fn validation_rejects_an_event_without_age_and_names_its_file() {
    let data = GameData::embedded();
    let mut events = data.events.clone();
    let e = events
        .iter_mut()
        .find(|e| e.id == "older_player_advice")
        .unwrap();
    e.conditions.clear();
    e.tags.clear();
    let problems = fl_simulation::narrative::validate_events(&events);
    assert!(
        problems.iter().any(|p| p.contains("youth_life.json")
            && p.contains("'older_player_advice'")
            && p.contains("age_between")
            && p.contains("any_age")),
        "{problems:?}"
    );
}

#[test]
fn older_player_advice_can_fire_at_fifteen_but_not_at_thirty() {
    for seed in [1, 4, 8] {
        let e = career_at_age(seed, 15);
        assert!(
            fl_simulation::narrative::can_fire(e.state.as_ref().unwrap(), "older_player_advice"),
            "seed {seed}"
        );
        let e = career_at_age(seed, 30);
        let s = e.state.as_ref().unwrap();
        assert!(!fl_simulation::narrative::can_fire(
            s,
            "older_player_advice"
        ));
        assert!(!fl_simulation::narrative::can_fire(s, "scout_in_stands"));
    }
}

#[test]
fn a_thirty_year_old_never_gets_a_youth_event() {
    let youth: Vec<&str> = GameData::embedded()
        .events
        .iter()
        .filter(|e| {
            e.tags.iter().any(|t| t == "youth_only")
                || e.conditions.iter().any(|c| {
                    matches!(c, fl_simulation::narrative::Condition::AgeBetween { max, .. } if *max <= 18)
                })
        })
        .map(|e| e.id.as_str())
        .collect();
    assert!(youth.contains(&"older_player_advice") && youth.contains(&"scout_in_stands"));
    let mut seasons = 0;
    for seed in [2, 6, 11] {
        let mut e = career_at_age(seed, 30);
        e.state.as_mut().unwrap().narrative.active = None;
        let start = e.state.as_ref().unwrap().narrative.counts.clone();
        for s in 0..3u64 {
            play_season(&mut e, seed as u64 * 10 + s, 5000);
            seasons += 1;
            e.state.as_mut().unwrap().offers.clear();
            if e.apply(&Command::StartNextSeason).is_err() {
                break;
            }
        }
        let end = &e.state.as_ref().unwrap().narrative.counts;
        for id in &youth {
            let d = end.get(*id).copied().unwrap_or(0) - start.get(*id).copied().unwrap_or(0);
            assert_eq!(d, 0, "{id} fired for a 30-year-old (seed {seed})");
        }
    }
    assert!(seasons >= 6);
}
