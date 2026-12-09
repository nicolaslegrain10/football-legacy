//! FOO-17: a panic inside the engine never makes the API unavailable.
//! The panic is injected with the `fault-injection` feature of `fl-simulation`
//! (dev-dependency only).

use fl_domain::contracts::{AdvanceTarget, Command, Phase};
use fl_domain::player::Position;
use fl_game_api::GameApi;
use fl_persistence::{SaveStore, AUTOSAVE_SLOT};
use fl_simulation::autoplay::default_input;
use fl_simulation::fault::{self, Fault};
use std::sync::Mutex;

fn career() -> GameApi {
    career_with_seed(3)
}

fn career_with_seed(seed: u32) -> GameApi {
    let mut api = GameApi::new(SaveStore::open_in_memory().unwrap());
    api.handle(Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    resolve_pending_events(&mut api);
    assert_eq!(api.engine().view().unwrap().phase, Phase::Week);
    api
}

fn resolve_pending_events(api: &mut GameApi) {
    while let Some(ev) = api.engine().view().unwrap().pending_event {
        let choice = ev.choices.iter().find(|c| c.available).unwrap().id.clone();
        api.handle(Command::ResolveEvent { choice }).unwrap();
    }
}

#[test]
fn a_panic_over_ipc_returns_internal_and_the_next_command_is_served() {
    // Like the Tauri shell: the API lives behind a mutex.
    let api = Mutex::new(career());
    let before = api.lock().unwrap().engine().state.clone();
    fault::arm(Fault::PanicOn("advance_week".into()));
    let err = api
        .lock()
        .unwrap()
        .handle(Command::AdvanceWeek)
        .unwrap_err();
    fault::disarm();
    assert_eq!(err.code, "internal");
    assert!(err.message.contains("advance_week"), "{}", err.message);
    assert!(!api.is_poisoned(), "no `engine lock poisoned`");
    let r = api.lock().unwrap().handle(Command::GetView).unwrap();
    let state = api.lock().unwrap().engine().state.clone();
    assert_eq!(state, before, "last sane state");
    assert_eq!(r.view.unwrap().date, before.unwrap().date);
    // The game goes on normally.
    api.lock().unwrap().handle(Command::AdvanceWeek).unwrap();
}

#[test]
fn a_panic_over_the_http_bridge_returns_internal_and_get_view_works() {
    let mut api = career();
    // Same path as the bridge envelope (`json!` then text), so floats compare equal.
    let view = serde_json::to_value(api.engine().view()).unwrap();
    let view: serde_json::Value = serde_json::from_str(&view.to_string()).unwrap();
    fault::arm(Fault::PanicOn("advance_until".into()));
    let out = api.handle_json(r#"{"type":"advance_until","target":"next_match"}"#);
    fault::disarm();
    let out: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(out["ok"], false);
    assert_eq!(out["error"]["code"], "internal");
    let out: serde_json::Value =
        serde_json::from_str(&api.handle_json(r#"{"type":"get_view"}"#)).unwrap();
    assert_eq!(out["ok"], true);
    assert_eq!(out["response"]["view"], view);
}

#[test]
fn a_rejected_command_is_not_logged_nor_autosaved() {
    let cmd = Command::AdvanceUntil {
        target: AdvanceTarget::SeasonEnd,
    };
    // Each save of the autosave slot adds one backup: a signal that changes
    // on every save, unlike the derived listing.
    let backups = |api: &GameApi| api.store().backup_count(AUTOSAVE_SLOT).unwrap();
    // A career whose advance reaches its third step (an early event or injury
    // stops it sooner), so two weeks really are simulated before the failure.
    fault::arm(Fault::FailAdvanceStep(2));
    let (mut api, err) = (0..64)
        .find_map(|seed| {
            let mut api = career_with_seed(seed);
            api.handle(Command::AdvanceWeek).unwrap();
            resolve_pending_events(&mut api);
            let (b, before) = (backups(&api), api.engine().state.clone());
            let err = api.handle(cmd.clone()).err()?;
            // Same state and same backups: this is the rejected run.
            assert_eq!(api.engine().state, before);
            assert_eq!(backups(&api), b, "no autosave after a rejected command");
            Some((api, err))
        })
        .expect("a career that advances at least three steps");
    fault::disarm();
    assert_eq!(err.code, "rejected");
    // The autosave signal does move on a successful command.
    let b = backups(&api);
    api.handle(Command::AdvanceWeek).unwrap();
    assert_eq!(backups(&api), b + 1, "a successful command autosaves");
    let s = api.engine().state.clone().unwrap();
    assert!(!s.command_log.contains(&cmd));
    assert_eq!(fl_simulation::replay(&s.origin, &s.command_log).unwrap(), s);
    let saves = api.handle(Command::ListSaves).unwrap().saves.unwrap();
    assert!(saves.iter().any(|s| s.slot == AUTOSAVE_SLOT));
}
