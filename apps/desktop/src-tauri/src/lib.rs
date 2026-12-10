//! Football Legacy Tauri shell (desktop and Android). The UI sends typed
//! commands over Tauri IPC; the shared `GameApi` (engine + SQLite saves)
//! answers. No game logic here.

use fl_domain::contracts::{ApiError, Command, Response};
use fl_game_api::GameApi;
use fl_persistence::SaveStore;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::Manager;

struct AppState(Mutex<GameApi>);

impl AppState {
    /// `GameApi::handle` contains engine panics, so the lock should never be
    /// poisoned. If it ever is (panic elsewhere while holding it), keep serving:
    /// the engine only ever holds a fully committed state (FOO-17).
    fn lock(&self) -> MutexGuard<'_, GameApi> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// File name of the SQLite save database inside the app data directory.
/// Desktop: the OS app-data folder. Android: the app's private internal
/// storage (`/data/data/<id>/…`), which needs no storage permission and is
/// removed with the app.
const SAVE_DB_FILE: &str = "saves.sqlite";

/// Location of the save database for a given app data directory.
fn save_db_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(SAVE_DB_FILE)
}

#[tauri::command]
fn command(state: tauri::State<'_, AppState>, cmd: Command) -> Result<Response, ApiError> {
    state.lock().handle(cmd)
}

fn exported_save(state: &AppState, slot: String) -> Result<String, ApiError> {
    state
        .lock()
        .handle(Command::ExportSave { slot })?
        .export
        .ok_or_else(|| ApiError::new("save_not_found", "nothing to export"))
}

/// Opens `path` for writing and writes `json`. A `content://` URI (Android
/// save dialog) is resolved by `tauri-plugin-fs`; a plain path (desktop) is
/// opened with `std::fs`.
fn write_export(
    app: &tauri::AppHandle,
    path: tauri_plugin_fs::FilePath,
    json: &str,
) -> Result<(), ApiError> {
    use std::io::Write;
    use tauri_plugin_fs::FsExt;
    let mut file = app
        .fs()
        .open(path, export_open_options())
        .map_err(|e| ApiError::new("export_failed", e.to_string()))?;
    file.write_all(json.as_bytes())
        .and_then(|()| file.flush())
        .map_err(|e| ApiError::new("export_failed", e.to_string()))
}

/// Create the file if needed and truncate it, so replacing an export never
/// leaves the tail of the previous one.
fn export_open_options() -> tauri_plugin_fs::OpenOptions {
    let mut opts = tauri_plugin_fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    opts
}

/// Text shown to the player after an export. A desktop path is shown as is. An
/// Android `content://` URI is opaque (an id, not a name), so the requested
/// file name is shown instead; the system picker may have renamed a clash
/// (`name (1).json`), which the app cannot read back.
fn export_label(destination: &str, file_name: &str) -> String {
    if destination.starts_with("content://") {
        file_name.to_owned()
    } else {
        destination.to_owned()
    }
}

/// "Save as…": asks the engine for the exported save, lets the player pick the
/// destination with the system save dialog, and writes it from Rust. The
/// webview gets no filesystem permission. Desktop: native dialog, which asks
/// before replacing a file. Android: the system document picker
/// (`ACTION_CREATE_DOCUMENT`), which lets the player choose any folder
/// (Downloads, Drive...) and never overwrites silently (it renames a clash).
/// Returns what to show the player (see [`export_label`]), or `None` if
/// cancelled.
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
    let shown = export_label(&path.to_string(), &file_name);
    write_export(&app, path, &json)?;
    Ok(Some(shown))
}

/// Starts the app. Desktop: called by `main.rs`. Android/iOS: called by the
/// generated native project through `mobile_entry_point`.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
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
    fn export_label_hides_opaque_content_uri() {
        let uri = "content://com.android.providers.downloads.documents/document/msf%3A42";
        assert_eq!(export_label(uri, "carriere.json"), "carriere.json");
        assert_eq!(
            export_label("/home/p/carriere.json", "carriere.json"),
            "/home/p/carriere.json"
        );
    }

    #[test]
    fn save_db_lives_in_app_data_dir() {
        let dir = Path::new("/data/data/dev.footballlegacy.app");
        assert_eq!(
            save_db_path(dir),
            PathBuf::from("/data/data/dev.footballlegacy.app/saves.sqlite")
        );
    }

    #[test]
    fn export_replaces_a_longer_existing_file_without_leftovers() {
        let tmp = std::env::temp_dir().join(format!("fl-export-{}.json", std::process::id()));
        std::fs::write(&tmp, "x".repeat(100)).unwrap();
        let mut f = std::fs::OpenOptions::from(export_open_options())
            .open(&tmp)
            .unwrap();
        std::io::Write::write_all(&mut f, b"{\"a\":1}").unwrap();
        drop(f);
        assert_eq!(std::fs::read_to_string(&tmp).unwrap(), "{\"a\":1}");
        std::fs::remove_file(&tmp).unwrap();
    }
}
