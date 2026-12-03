//! Football Legacy desktop shell. The UI sends typed commands over Tauri IPC;
//! the shared `GameApi` (engine + SQLite saves) answers. No game logic here.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use fl_domain::contracts::{ApiError, Command, Response};
use fl_game_api::GameApi;
use fl_persistence::SaveStore;
use std::sync::Mutex;
use tauri::Manager;

struct AppState(Mutex<GameApi>);

#[tauri::command]
fn command(state: tauri::State<'_, AppState>, cmd: Command) -> Result<Response, ApiError> {
    let mut api = state
        .0
        .lock()
        .map_err(|_| ApiError::new("internal", "engine lock poisoned"))?;
    api.handle(cmd)
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let store = SaveStore::open(&dir.join("saves.sqlite"))?;
            app.manage(AppState(Mutex::new(GameApi::new(store))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![command])
        .run(tauri::generate_context!())
        .expect("error while running Football Legacy");
}
