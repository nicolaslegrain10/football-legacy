//! FOO-20: the UI reads its reference data (nationalities, archetypes) from
//! the engine through `get_catalog`, without a career.

use fl_domain::contracts::Command;
use fl_game_api::GameApi;
use fl_persistence::SaveStore;

#[test]
fn get_catalog_returns_the_countries_of_the_game_data() {
    let mut api = GameApi::new(SaveStore::open_in_memory().unwrap());
    let r = api.handle(Command::GetCatalog).unwrap();
    assert!(r.view.is_none());
    let catalog = r.catalog.expect("catalog");
    let codes: Vec<&str> = catalog.countries.iter().map(|c| c.code.as_str()).collect();
    assert_eq!(
        codes,
        ["FRA", "BEL", "SUI", "CAN", "SEN", "MAR", "POR", "CIV", "ALG", "CMR"]
    );
    assert_eq!(catalog.countries[0].name_key, "country.FRA");
    assert_eq!(catalog.archetypes.len(), 8);
}

#[test]
fn get_catalog_over_json_uses_the_snake_case_command() {
    let mut api = GameApi::new(SaveStore::open_in_memory().unwrap());
    let out = api.handle_json(r#"{"type":"get_catalog"}"#);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["ok"], true, "{out}");
    assert_eq!(v["response"]["catalog"]["countries"][0]["code"], "FRA");
    assert_eq!(
        v["response"]["catalog"]["archetypes"][0]["archetypes"][0],
        "instinctive_scorer"
    );
}

#[test]
fn other_commands_do_not_send_the_catalog() {
    let mut api = GameApi::new(SaveStore::open_in_memory().unwrap());
    let r = api.handle(Command::ListSaves).unwrap();
    assert!(r.catalog.is_none());
}
