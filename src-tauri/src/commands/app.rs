use super::Answer;
use crate::background::{self, TrayGame};
use crate::compat;
use crate::network;
use crate::paths::Paths;
use crate::settings::{self, Settings};
use crate::storage;
use crate::system;
use std::path::PathBuf;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn is_online() -> bool {
    network::is_online().await
}

#[tauri::command]
pub fn system_details() -> String {
    system::details()
}

#[tauri::command]
pub fn settings_get(paths: State<Paths>) -> Settings {
    settings::load(&paths)
}

#[tauri::command]
pub fn settings_save(app: AppHandle, paths: State<Paths>, settings: Settings) -> Answer<()> {
    settings::save(&paths, &settings)?;
    background::show_tray(&app, settings.keep_running);
    Ok(())
}

#[tauri::command]
pub fn play_tools() -> compat::PlayTools {
    compat::found()
}

#[tauri::command]
pub async fn storage_usage(paths: State<'_, Paths>) -> Answer<storage::Usage> {
    Ok(storage::usage(&paths))
}

#[tauri::command]
pub fn delete_logs(paths: State<Paths>) -> Answer<()> {
    storage::delete_logs(&paths)
}

#[tauri::command]
pub fn disk_space(folder: PathBuf) -> Option<settings::Disk> {
    settings::disk_space(&folder)
}

#[tauri::command]
pub fn show_window(app: AppHandle) {
    background::show(&app);
}

#[tauri::command]
pub fn quit(app: AppHandle, stop_downloads: bool) {
    background::quit(&app, stop_downloads);
}

#[tauri::command]
pub fn set_tray_download(app: AppHandle, current: String) -> Answer<()> {
    background::set_tray_download(&app, current).map_err(|e| format!("Couldn't update the tray menu: {e}"))
}

#[tauri::command]
pub fn set_tray_games(app: AppHandle, games: Option<Vec<TrayGame>>) -> Answer<()> {
    background::set_tray_games(&app, games).map_err(|e| format!("Couldn't update the tray menu: {e}"))
}
