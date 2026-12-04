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

/// "Save as…": asks the engine for the exported save, lets the player pick a
/// file with the native dialog, and writes it from Rust. The webview gets no
/// filesystem permission. Returns the chosen path, or `None` if cancelled.
#[tauri::command]
async fn export_save_as(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    slot: String,
    file_name: String,
) -> Result<Option<String>, ApiError> {
    use tauri_plugin_dialog::DialogExt;
    let json = {
        let mut api = state
            .0
            .lock()
            .map_err(|_| ApiError::new("internal", "engine lock poisoned"))?;
        api.handle(Command::ExportSave { slot })?
            .export
            .ok_or_else(|| ApiError::new("save_not_found", "nothing to export"))?
    };
    let Some(path) = app
        .dialog()
        .file()
        .set_file_name(&file_name)
        .add_filter("JSON", &["json"])
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = path
        .into_path()
        .map_err(|e| ApiError::new("export_failed", e.to_string()))?;
    std::fs::write(&path, json).map_err(|e| ApiError::new("export_failed", e.to_string()))?;
    Ok(Some(path.display().to_string()))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let store = SaveStore::open(&dir.join("saves.sqlite"))?;
            app.manage(AppState(Mutex::new(GameApi::new(store))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![command, export_save_as])
        .run(tauri::generate_context!())
        .expect("error while running Football Legacy");
}
