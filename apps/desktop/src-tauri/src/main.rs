//! Desktop entry point. The app itself lives in `lib.rs` so the same code is
//! also built as the Android/iOS library (`tauri::mobile_entry_point`).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    fl_desktop_lib::run();
}
