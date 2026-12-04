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
