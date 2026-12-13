//! FOO-20: game data injected into the engine, data folders loaded by
//! manifest, `countries.json` loaded and validated.

use fl_domain::contracts::Command;
use fl_domain::player::{Archetype, Position};
use fl_simulation::autoplay::default_input;
use fl_simulation::data::{CountryDef, GameData, Manifest};
use fl_simulation::Engine;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn game_data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game-data")
}

/// Fresh copy of `game-data/` (without localization) in a temporary folder.
fn copy_game_data(tag: &str) -> PathBuf {
    let dst = std::env::temp_dir().join(format!("fl-foo20-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dst);
    let src = game_data_dir();
    let manifest: Manifest =
        serde_json::from_str(&std::fs::read_to_string(src.join(Manifest::FILE)).unwrap()).unwrap();
    for f in manifest.files().into_iter().chain([Manifest::FILE]) {
        let to = dst.join(f);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(src.join(f), to).unwrap();
    }
    dst
}

fn new_career(e: &mut Engine) {
    e.apply(&Command::NewCareer {
        input: default_input(7, Position::St),
    })
    .unwrap();
}

#[test]
fn data_folder_loads_the_same_data_set_as_the_embedded_one() {
    let d = GameData::from_dir(&game_data_dir()).expect("game-data is valid");
    let e = GameData::embedded();
    assert_eq!(d.version, e.version);
    assert_eq!(d.clubs.len(), e.clubs.len());
    assert_eq!(d.competitions.len(), e.competitions.len());
    assert_eq!(d.competition.id, e.competition.id);
    assert_eq!(d.events.len(), e.events.len());
    assert_eq!(d.countries.len(), e.countries.len());
}

#[test]
fn manifest_lists_every_data_file() {
    // RG3: validate-data covers every data file (localization has its own test;
    // `art` is UI-only and validated by apps/desktop/src/ui/artManifest.test.ts, FOO-11).
    let dir = game_data_dir();
    let manifest: Manifest =
        serde_json::from_str(&std::fs::read_to_string(dir.join(Manifest::FILE)).unwrap()).unwrap();
    let listed: std::collections::BTreeSet<String> =
        manifest.files().into_iter().map(String::from).collect();
    let mut on_disk = std::collections::BTreeSet::new();
    for kind in std::fs::read_dir(&dir).unwrap() {
        let kind = kind.unwrap();
        if !kind.file_type().unwrap().is_dir()
            || kind.file_name() == "localization"
            || kind.file_name() == "art"
        {
            continue;
        }
        for f in std::fs::read_dir(kind.path()).unwrap() {
            let f = f.unwrap().file_name().into_string().unwrap();
            if f.ends_with(".json") {
                on_disk.insert(format!("{}/{f}", kind.file_name().to_string_lossy()));
            }
        }
    }
    assert_eq!(listed, on_disk);
}

#[test]
fn embedded_data_loads_and_validates_countries() {
    let d = GameData::embedded();
    let codes: Vec<&str> = d.countries.iter().map(|c| c.code.as_str()).collect();
    assert_eq!(
        codes,
        ["FRA", "BEL", "SUI", "CAN", "SEN", "MAR", "POR", "CIV", "ALG", "CMR"]
    );
    assert!(d.validate().is_empty());
}

#[test]
fn additional_pack_with_a_new_competition_is_valid_without_code_change() {
    let dir = copy_game_data("pack");
    std::fs::write(
        dir.join("clubs/pack.json"),
        r##"{ "version": 1, "clubs": [
          { "key": "pack_a", "name": "FC Pack A", "short_name": "PKA", "city": "Aval",
            "primary_color": "#112233", "secondary_color": "#ffffff", "reputation": 30,
            "facilities": 30, "squad_level": 30,
            "coach": { "name": "A. Coach", "philosophy": "possession", "formation": "f433",
                       "quality": 40, "youth_trust": 50 } },
          { "key": "pack_b", "name": "FC Pack B", "short_name": "PKB", "city": "Amont",
            "primary_color": "#332211", "secondary_color": "#000000", "reputation": 30,
            "facilities": 30, "squad_level": 30,
            "coach": { "name": "B. Coach", "philosophy": "possession", "formation": "f433",
                       "quality": 40, "youth_trust": 50 } }
        ] }"##,
    )
    .unwrap();
    std::fs::write(
        dir.join("competitions/pack_cup.json"),
        r#"{ "version": 1, "id": "pack_cup", "name_key": "competition.pack_cup",
             "age_category": "U16", "rounds": 2, "first_match_week": 3,
             "rest_weeks_after_round": 2, "half_length_minutes": 40,
             "points_win": 3, "points_draw": 1, "clubs": ["pack_a", "pack_b"] }"#,
    )
    .unwrap();
    let path = dir.join(Manifest::FILE);
    let mut m: Manifest = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    m.clubs.push("clubs/pack.json".into());
    m.competitions.push("competitions/pack_cup.json".into());
    std::fs::write(&path, serde_json::to_string_pretty(&m).unwrap()).unwrap();

    let d = GameData::from_dir(&dir).expect("pack is valid");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(d.competitions.iter().any(|c| c.id == "pack_cup"));
    assert_ne!(d.version, GameData::embedded().version);
    // The engine runs on the pack.
    let mut e = Engine::with_data(Arc::new(d));
    new_career(&mut e);
    assert!(e.view().is_some());
}

#[test]
fn unknown_country_code_fails_citing_the_file_and_the_code() {
    let dir = copy_game_data("bad-country");
    let path = dir.join("countries/countries.json");
    let json = std::fs::read_to_string(&path)
        .unwrap()
        .replace(r#""code": "CMR""#, r#""code": "XYZ""#);
    std::fs::write(&path, json).unwrap();
    let err = GameData::from_dir(&dir).expect_err("XYZ is unknown");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(err.contains("countries/countries.json"), "{err}");
    assert!(err.contains("'XYZ'"), "{err}");
}

#[test]
fn the_international_window_must_fall_inside_the_calendar() {
    // Regression (FOO-10 review 3): window_week 255 made the calendars loop forever.
    for week in [0u8, 53, 255] {
        let mut d = GameData::embedded().clone();
        d.international.window_week = week;
        let p = d.validate().join("\n");
        assert!(
            p.contains(&format!("window_week {week} is outside the calendar")),
            "{week}: {p}"
        );
    }
}

#[test]
fn country_used_by_a_club_must_be_declared() {
    let mut d = GameData::embedded().clone();
    d.countries.retain(|c| c.code != "POR");
    let p = d.validate().join("\n");
    assert!(
        p.contains("country 'POR' missing from countries/countries.json"),
        "{p}"
    );
}

#[test]
fn malformed_and_duplicate_country_codes_are_rejected() {
    let mut d = GameData::embedded().clone();
    d.countries.push(CountryDef {
        code: "fra".into(),
        name_key: "country.fra".into(),
    });
    d.countries.push(d.countries[0].clone());
    let p = d.validate().join("\n");
    assert!(p.contains("invalid country code 'fra'"), "{p}");
    assert!(p.contains("country 'FRA' defined twice"), "{p}");
}

#[test]
fn engine_uses_the_injected_data_not_the_embedded_one() {
    // Minimal in-memory variation of the data set: fewer countries and a
    // renamed club of the starting competition.
    let mut d = GameData::embedded().clone();
    d.countries
        .retain(|c| ["FRA", "BEL", "POR"].contains(&c.code.as_str()));
    let key = d.competition.clubs[0].clone();
    let club = d.clubs.iter_mut().find(|c| c.key == key).unwrap();
    club.name = "Injected FC".into();
    assert!(d.validate().is_empty(), "{:?}", d.validate());

    let mut e = Engine::with_data(Arc::new(d));
    let catalog = e.catalog();
    let codes: Vec<&str> = catalog.countries.iter().map(|c| c.code.as_str()).collect();
    assert_eq!(codes, ["FRA", "BEL", "POR"]);
    new_career(&mut e);
    let v = e.view().unwrap();
    assert!(v.clubs.iter().any(|c| c.name == "Injected FC"));

    // The default engine still runs on the embedded data.
    let mut default = Engine::new();
    new_career(&mut default);
    let v = default.view().unwrap();
    assert!(!v.clubs.iter().any(|c| c.name == "Injected FC"));
    assert_eq!(default.catalog().countries.len(), 10);
}

#[test]
fn catalog_lists_archetypes_per_position() {
    let c = Engine::new().catalog();
    assert_eq!(c.archetypes.len(), 8);
    assert_eq!(c.archetypes[0].position, Position::St);
    assert_eq!(c.archetypes[0].archetypes[0], Archetype::InstinctiveScorer);
    let gk = c
        .archetypes
        .iter()
        .find(|p| p.position == Position::Gk)
        .unwrap();
    assert_eq!(
        gk.archetypes,
        [Archetype::ShotStopper, Archetype::SweeperKeeper]
    );
}

#[test]
fn get_catalog_is_a_read_only_command() {
    let mut e = Engine::new();
    e.apply(&Command::GetCatalog).unwrap();
    assert!(e.state.is_none());
}
