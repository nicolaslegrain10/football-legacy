//! FOO-10: real division sizes, real cities with fictional identities,
//! calendars that fit the season, and migration of worlds built with the
//! former 6-club divisions.

use fl_domain::contracts::Command;
use fl_domain::player::Position;
use fl_simulation::autoplay::default_input;
use fl_simulation::calendar::{generate, match_pace, season_pace, REFERENCE_SEASON_WEEKS};
use fl_simulation::data::GameData;
use fl_simulation::pyramid;
use fl_simulation::Engine;
use std::collections::{BTreeMap, BTreeSet};

fn senior() -> Vec<&'static fl_simulation::data::CompetitionDef> {
    GameData::embedded()
        .competitions
        .iter()
        .filter(|c| c.tier > 0)
        .collect()
}

#[test]
fn every_senior_division_has_its_real_size_and_a_sourced_reference_season() {
    let data = GameData::embedded();
    assert_eq!(senior().len(), 5);
    for d in senior() {
        assert_eq!(d.clubs.len(), d.official_size as usize, "{}", d.id);
        assert!((18..=20).contains(&d.clubs.len()), "{}", d.id);
        assert_eq!(d.reference_season, "2026/27", "{}", d.id);
        let src = d.source.as_deref().expect("competition source");
        assert!(data.sources.iter().any(|s| s.id == src), "{}", d.id);
    }
    assert!(data.validate().is_empty(), "{:?}", data.validate());
}

#[test]
fn senior_clubs_have_real_cities_unique_identities_and_no_official_name() {
    let data = GameData::embedded();
    let mut names = BTreeSet::new();
    let mut keys = BTreeSet::new();
    let mut by_city: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for d in senior() {
        for key in &d.clubs {
            let c = data.clubs.iter().find(|c| &c.key == key).unwrap();
            assert!(!c.city.is_empty() && c.source.is_some(), "{key}");
            assert!(names.insert(c.name.to_lowercase()), "name {}", c.name);
            assert!(keys.insert(key.clone()), "key {key}");
            *by_city.entry((&c.country, &c.city)).or_default() += 1;
            assert!(
                !data
                    .excluded_names
                    .iter()
                    .any(|n| fl_simulation::data::normalize_name(n)
                        == fl_simulation::data::normalize_name(&c.name)),
                "{} reuses an official name",
                c.name
            );
        }
    }
    assert_eq!(keys.len(), 90);
    // Several clubs in the same city are supported (capital cities, Madeira...).
    assert!(by_city[&("FRA", "Paris")] >= 3);
    assert!(by_city[&("POR", "Lisbon")] >= 3);
    assert!(by_city.values().filter(|n| **n > 1).count() >= 6);
}

#[test]
fn every_division_calendar_fits_the_season_without_overflow() {
    for d in senior() {
        let ids: Vec<u16> = (1..=d.clubs.len() as u16).collect();
        let c = generate(d, &ids, 1);
        let n = ids.len();
        assert_eq!(c.fixtures.len(), n * (n - 1), "{}", d.id);
        assert!(c.weeks_in_season <= 52, "{}: {}", d.id, c.weeks_in_season);
        assert!(c.fixtures.iter().all(|f| f.week < c.weeks_in_season));
        for club in &ids {
            let home = c.fixtures.iter().filter(|f| f.home == *club).count();
            let away = c.fixtures.iter().filter(|f| f.away == *club).count();
            assert_eq!((home, away), (n - 1, n - 1), "{} club {club}", d.id);
        }
        let mut weeks: BTreeMap<u8, BTreeSet<u16>> = BTreeMap::new();
        for f in &c.fixtures {
            let seen = weeks.entry(f.week).or_default();
            assert!(seen.insert(f.home) && seen.insert(f.away), "{}", d.id);
        }
    }
}

#[test]
fn no_club_match_falls_in_an_international_window() {
    // Regression (FOO-10 review 2): week 7 was a match day for all 18 clubs of
    // every senior division, so `open_window` was never reached for a senior.
    let reserved = fl_simulation::calendar::reserved_weeks();
    assert!(reserved.contains(&fl_simulation::international::window_week()));
    for d in &GameData::embedded().competitions {
        let n = d.clubs.len() as u16;
        let ids: Vec<u16> = (1..=n).collect();
        let c = generate(d, &ids, 1);
        assert!(!c.fixtures.is_empty(), "{}", d.id);
        for f in &c.fixtures {
            assert!(
                !reserved.contains(&f.week),
                "{}: match in reserved week {}",
                d.id,
                f.week
            );
        }
        // The season length the validation and the pace rely on is the real one.
        assert_eq!(
            fl_simulation::calendar::season_weeks(d, &reserved),
            c.weeks_in_season,
            "{}",
            d.id
        );
    }
}

#[test]
fn a_long_season_does_not_yield_more_than_a_short_one() {
    assert_eq!(season_pace(REFERENCE_SEASON_WEEKS), 1.0);
    assert_eq!(season_pace(11), 1.0);
    let long = season_pace(37);
    assert!((long * 37.0 - REFERENCE_SEASON_WEEKS as f32).abs() < 1e-3);
    // Per match: 34 match days bring what 10 did.
    assert_eq!(match_pace(11), 1.0);
    assert!((match_pace(37) * 34.0 - 10.0).abs() < 1e-3);
}

fn world() -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(11, Position::St),
    })
    .unwrap();
    e
}

#[test]
fn a_world_built_with_six_club_divisions_is_completed_on_migration() {
    let mut e = world();
    let s = e.state.as_mut().unwrap();
    pyramid::ensure_clubs(s);
    // The former world: the first six clubs of each division, with one club promoted
    // and one relegated between the first two divisions.
    let data_ids = |s: &mut fl_simulation::GameState, id: &str| {
        let d = pyramid::def(id).unwrap();
        fl_simulation::career::ensure_competition_clubs(
            s,
            d,
            &mut fl_simulation::rng::Rng::stream(1, "t", &[]),
        )
    };
    let mut old: BTreeMap<String, Vec<u16>> = BTreeMap::new();
    for d in senior() {
        let ids = data_ids(s, &d.id);
        old.insert(d.id.clone(), ids[..6].to_vec());
    }
    // Swap: the sixth club of the first division went down, the first club of
    // the second division went up.
    let up = data_ids(s, "ligue_pro_2")[0];
    let down = data_ids(s, "ligue_pro_1")[5];
    let first = old.get_mut("ligue_pro_1").unwrap();
    first.pop();
    first.push(up);
    let second = old.get_mut("ligue_pro_2").unwrap();
    second.remove(0);
    second.push(down);
    let kept = old.clone();
    pyramid::top_up_divisions(s, &mut old);
    let mut all = BTreeSet::new();
    for d in senior() {
        let m = &old[&d.id];
        assert_eq!(m.len(), d.official_size as usize, "{}", d.id);
        assert!(m.starts_with(&kept[&d.id]), "old clubs keep their place");
        for c in m {
            assert!(all.insert(*c), "club {c} in two divisions");
        }
    }
    assert_eq!(all.len(), 90);
    // Idempotent once complete.
    let mut again = old.clone();
    pyramid::top_up_divisions(s, &mut again);
    assert_eq!(again, old);
}

#[test]
fn clubs_of_an_older_data_set_take_the_new_city_and_colours() {
    let mut e = world();
    let s = e.state.as_mut().unwrap();
    pyramid::ensure_clubs(s);
    let name = "Union Ferrandière";
    let c = s.clubs.iter_mut().find(|c| c.name == name).unwrap();
    c.city = "La Ferrandière".into();
    c.primary_color = "#000000".into();
    pyramid::ensure_clubs(s);
    let c = s.clubs.iter().find(|c| c.name == name).unwrap();
    let def = GameData::embedded()
        .clubs
        .iter()
        .find(|d| d.name == name)
        .unwrap();
    assert_eq!(c.city, def.city);
    assert_eq!(c.primary_color, def.primary_color);
}

#[test]
fn validation_rejects_wrong_sizes_missing_sources_and_official_names() {
    let good = GameData::embedded().clone();

    let mut d = good.clone();
    let comp = d
        .competitions
        .iter_mut()
        .find(|c| c.id == "ligue_pro_1")
        .unwrap();
    comp.clubs.pop();
    assert!(d.validate().iter().any(|p| p.contains("reference season")));

    let mut d = good.clone();
    d.clubs
        .iter_mut()
        .find(|c| c.key == "etoile_lutece")
        .unwrap()
        .source = None;
    assert!(d.validate().iter().any(|p| p.contains("city source")));

    let mut d = good.clone();
    d.clubs
        .iter_mut()
        .find(|c| c.key == "etoile_lutece")
        .unwrap()
        .name = "Paris Saint-Germain".into();
    assert!(d
        .validate()
        .iter()
        .any(|p| p.contains("official club name")));

    let mut d = good.clone();
    let name = d
        .clubs
        .iter()
        .find(|c| c.key == "stade_calanques")
        .unwrap()
        .name
        .clone();
    d.clubs
        .iter_mut()
        .find(|c| c.key == "cercle_du_rocher")
        .unwrap()
        .name = name.to_uppercase();
    assert!(d.validate().iter().any(|p| p.contains("too close")));

    let mut d = good.clone();
    let colors = {
        let c = d.clubs.iter().find(|c| c.key == "stade_calanques").unwrap();
        (c.primary_color.clone(), c.secondary_color.clone())
    };
    let c = d
        .clubs
        .iter_mut()
        .find(|c| c.key == "cercle_du_rocher")
        .unwrap();
    (c.primary_color, c.secondary_color) = colors;
    assert!(d.validate().iter().any(|p| p.contains("colour scheme")));

    let mut d = good;
    let comp = d
        .competitions
        .iter_mut()
        .find(|c| c.id == "ligue_pro_1")
        .unwrap();
    comp.rest_weeks_after_round = 30;
    assert!(d.validate().iter().any(|p| p.contains("weeks")));
}

#[test]
fn a_full_season_of_the_top_division_is_simulable() {
    let mut e = world();
    let s = e.state.as_mut().unwrap();
    pyramid::ensure_clubs(s);
    let d = pyramid::def("ligue_pro_1").unwrap();
    let ids = fl_simulation::career::ensure_competition_clubs(
        s,
        d,
        &mut fl_simulation::rng::Rng::stream(1, "t", &[]),
    );
    let c = generate(d, &ids, 1);
    assert_eq!(c.fixtures.len(), 18 * 17);
    assert_eq!(c.weeks_in_season, 37);
}

#[test]
fn official_name_comparison_ignores_accents_case_and_punctuation() {
    // Regression (FOO-10 review): "AS Saint-Etienne" passed against "AS Saint-Étienne".
    use fl_simulation::data::normalize_name as n;
    assert_eq!(n("AS Saint-Étienne"), n("AS Saint-Etienne"));
    assert_eq!(
        n("Sporting Clube de Portugal"),
        n("sporting clube de  portugal")
    );
    assert_ne!(n("AS Saint-Étienne"), n("AS Saint-Étienne B"));
}
#[test]
fn a_match_brings_the_same_experience_whatever_the_competition_of_the_character() {
    // Regression (FOO-10 review 2): the experience pace of a background senior
    // match came from the character's competition: x3.39 while he was in a
    // youth league.
    let mut e = world();
    let s = e.state.as_mut().unwrap();
    pyramid::ensure_clubs(s);
    let d = pyramid::def("ligue_pro_1").unwrap();
    let ids = fl_simulation::career::ensure_competition_clubs(
        s,
        d,
        &mut fl_simulation::rng::Rng::stream(1, "t", &[]),
    );
    let league = generate(d, &ids, 100_000);
    let fixture = league.fixtures[0].id;
    assert_eq!(league.weeks_in_season, 37);
    s.leagues = vec![league];
    let mut youth = s.clone();
    let mut senior_hero = s.clone();
    assert_eq!(youth.competition.weeks_in_season, 11);
    senior_hero.competition.weeks_in_season = 37;
    for st in [&mut youth, &mut senior_hero] {
        fl_simulation::career::simulate_fixtures_where(st, |f| f.id == fixture);
    }
    let before = s.players.clone();
    let gained = |st: &fl_simulation::GameState| -> f32 {
        st.players
            .values()
            .map(|p| {
                let b = &before[&p.id];
                fl_domain::attributes::Attr::ALL
                    .iter()
                    .map(|a| p.attributes.get(*a) - b.attributes.get(*a))
                    .sum::<f32>()
            })
            .sum()
    };
    assert!(gained(&youth) > 0.1, "the match must teach something");
    assert_eq!(gained(&youth), gained(&senior_hero));
}

#[test]
fn a_season_record_stores_the_pace_of_the_season_it_was_played_in() {
    // Regression (FOO-10 review 2): replacing the stored value by 1.0 left the
    // whole suite green.
    let mut e = world();
    fl_simulation::autoplay::play_season(&mut e, 11, 5000);
    let s = e.state.as_mut().unwrap();
    assert_eq!(s.competition.weeks_in_season, 11);
    assert_eq!(s.career.season_history.last().unwrap().match_pace, 1.0);
    s.protagonist_mut().age = 17;
    s.offers.clear();
    e.apply(&Command::StartNextSeason).unwrap();
    fl_simulation::autoplay::play_season(&mut e, 11, 5000);
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.competition.weeks_in_season, 37);
    let last = s.career.season_history.last().unwrap();
    assert!(
        (last.match_pace - 10.0 / 34.0).abs() < 1e-4,
        "{}",
        last.match_pace
    );
}
#[test]
fn what_a_match_tells_the_coach_follows_the_pace_of_the_season() {
    // FOO-10 (review 2): coach confidence moved by a full step after each of the
    // 34 match days, so the character (and the squad) reached it saturated: the
    // character started 0.79 of his appearances instead of 0.50-0.70.
    let mut e = world();
    let s = e.state.as_mut().unwrap();
    pyramid::ensure_clubs(s);
    let d = pyramid::def("ligue_pro_1").unwrap();
    let ids = fl_simulation::career::ensure_competition_clubs(
        s,
        d,
        &mut fl_simulation::rng::Rng::stream(1, "t", &[]),
    );
    let league = generate(d, &ids, 100_000);
    let fixture = league.fixtures[0].id;
    s.leagues = vec![league];
    let before = s.players.clone();
    let mut short = s.clone();
    short.leagues[0].weeks_in_season = 13;
    let mut long = s.clone();
    for st in [&mut short, &mut long] {
        fl_simulation::career::simulate_fixtures_where(st, |f| f.id == fixture);
    }
    let moved = |st: &fl_simulation::GameState| -> f32 {
        st.players
            .values()
            .map(|p| (p.state.coach_confidence - before[&p.id].state.coach_confidence).abs())
            .sum()
    };
    assert!(
        moved(&short) > 1.0,
        "the match must move the coach's opinion"
    );
    let ratio = moved(&long) / moved(&short);
    assert!(
        (ratio - match_pace(37)).abs() < 0.02,
        "ratio {ratio}, expected {}",
        match_pace(37)
    );
}

#[test]
fn what_a_match_tells_the_coach_of_the_character_follows_the_pace_of_the_season() {
    // FOO-10 (review 3): the character's own coach confidence was updated by a
    // full step whatever the season length; removing the pace from that line
    // left the suite green (the test above only watches the other players).
    let mut e = world();
    let s = e.state.as_mut().unwrap();
    let me = s.protagonist().id;
    s.protagonist_mut().state.coach_confidence = 50.0;
    let fixture = s
        .competition
        .fixtures
        .iter()
        .find(|f| f.home == s.club || f.away == s.club)
        .expect("a fixture of the character's club")
        .clone();
    let home = s.club_by_id(fixture.home).clone();
    let away = s.club_by_id(fixture.away).clone();
    let half = s.competition.half_length_minutes;
    let mut report =
        fl_simulation::quick_match::simulate(s.seed, &fixture, &home, &away, &s.players, half);
    // The character plays the whole match and is rated well above the coach's bar.
    report.lines.retain(|l| l.player != me);
    let mut line = report.lines[0].clone();
    line.player = me;
    line.rating = 8.4;
    line.minutes = (half * 2) as _;
    report.lines.push(line);
    let step = |weeks: u8| -> f32 {
        let mut st = s.clone();
        st.competition.weeks_in_season = weeks;
        fl_simulation::career::apply_report(&mut st, &report, true);
        st.players[&me].state.coach_confidence - 50.0
    };
    let (short, long) = (step(13), step(37));
    assert!(short.abs() > 0.3, "the match must move the coach's opinion");
    assert!(
        (long / short - match_pace(37)).abs() < 0.02,
        "{long} / {short}, expected {}",
        match_pace(37)
    );
}
