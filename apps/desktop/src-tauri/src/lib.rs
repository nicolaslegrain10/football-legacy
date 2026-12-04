//! Football Legacy Tauri shell (desktop and Android). The UI sends typed
//! commands over Tauri IPC; the shared `GameApi` (engine + SQLite saves)
//! answers. No game logic here.

use fl_domain::contracts::{ApiError, Command, Response};
use fl_game_api::GameApi;
use fl_persistence::SaveStore;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::Manager;

struct AppState(Mutex<GameApi>);

/// File name of the SQLite save database inside the app data directory.
/// Desktop: the OS app-data folder. Android: the app's private internal
/// storage (`/data/data/<id>/…`), which needs no storage permission and is
/// removed with the app.
const SAVE_DB_FILE: &str = "saves.sqlite";

/// Location of the save database for a given app data directory.
fn save_db_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(SAVE_DB_FILE)
}

/// Reduces a UI-provided file name to a single safe path component
/// (no directory separators, no `..`, no control characters), ending in
/// `.json`. Used where Rust picks the directory itself (mobile export).
#[cfg_attr(not(mobile), allow(dead_code))]
fn sanitize_export_file_name(file_name: &str) -> String {
    let base: String = file_name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let base = base.trim().trim_matches('.').to_string();
    let base = if base.is_empty() {
        "football-legacy-save".to_string()
    } else {
        base
    };
    if base.to_ascii_lowercase().ends_with(".json") {
        base
    } else {
        format!("{base}.json")
    }
}

#[tauri::command]
fn command(state: tauri::State<'_, AppState>, cmd: Command) -> Result<Response, ApiError> {
    let mut api = state
        .0
        .lock()
        .map_err(|_| ApiError::new("internal", "engine lock poisoned"))?;
    api.handle(cmd)
}

fn exported_save(state: &AppState, slot: String) -> Result<String, ApiError> {
    let mut api = state
        .0
        .lock()
        .map_err(|_| ApiError::new("internal", "engine lock poisoned"))?;
    api.handle(Command::ExportSave { slot })?
        .export
        .ok_or_else(|| ApiError::new("save_not_found", "nothing to export"))
}

/// "Save as…": asks the engine for the exported save, lets the player pick a
/// file with the native dialog, and writes it from Rust. The webview gets no
/// filesystem permission. Returns the chosen path, or `None` if cancelled.
#[cfg(desktop)]
#[tauri::command]
async fn export_save_as(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    slot: String,
    file_name: String,
) -> Result<Option<String>, ApiError> {
    use tauri_plugin_dialog::DialogExt;
    let json = exported_save(&state, slot)?;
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

/// Mobile "Save as…": the Android save dialog returns a `content://` URI that
/// cannot be written with `std::fs`, so the export goes to an `exports`
/// folder inside the app data directory. Returns the written path.
#[cfg(mobile)]
#[tauri::command]
async fn export_save_as(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    slot: String,
    file_name: String,
) -> Result<Option<String>, ApiError> {
    let json = exported_save(&state, slot)?;
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| ApiError::new("export_failed", e.to_string()))?
        .join("exports");
    std::fs::create_dir_all(&dir).map_err(|e| ApiError::new("export_failed", e.to_string()))?;
    let path = dir.join(sanitize_export_file_name(&file_name));
    std::fs::write(&path, json).map_err(|e| ApiError::new("export_failed", e.to_string()))?;
    Ok(Some(path.display().to_string()))
}

/// Starts the app. Desktop: called by `main.rs`. Android/iOS: called by the
/// generated native project through `mobile_entry_point`.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let store = SaveStore::open(&save_db_path(&dir))?;
            app.manage(AppState(Mutex::new(GameApi::new(store))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![command, export_save_as])
        .run(tauri::generate_context!())
        .expect("error while running Football Legacy");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_db_lives_in_app_data_dir() {
        let dir = Path::new("/data/data/dev.footballlegacy.app");
        assert_eq!(
            save_db_path(dir),
            PathBuf::from("/data/data/dev.footballlegacy.app/saves.sqlite")
        );
    }

    #[test]
    fn export_name_keeps_simple_names() {
        assert_eq!(
            sanitize_export_file_name("carriere-2026.json"),
            "carriere-2026.json"
        );
        assert_eq!(sanitize_export_file_name("Ma carrière"), "Ma carrière.json");
    }

    #[test]
    fn export_name_cannot_escape_the_directory() {
        for evil in ["../../etc/passwd", "a/b\\c.json", "..", "/", "\u{0}x"] {
            let name = sanitize_export_file_name(evil);
            assert!(!name.contains('/') && !name.contains('\\'), "{name}");
            assert!(!name.starts_with('.'), "{name}");
            assert!(!name.contains('\u{0}'), "{name}");
            assert!(name.ends_with(".json"), "{name}");
        }
        assert_eq!(sanitize_export_file_name(".."), "football-legacy-save.json");
    }
}
