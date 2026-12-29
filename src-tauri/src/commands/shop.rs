use super::open::xdg_open;
use super::Answer;
use crate::shop::{self, Area, Section, Step};
use crate::stores::Store;
use tauri::AppHandle;

fn answer(result: tauri::Result<()>) -> Answer<()> {
    result.map_err(|e| format!("Couldn't show the store: {e}"))
}

#[tauri::command]
pub fn shop_open(app: AppHandle, store: Store, section: Section, area: Area, go: bool) -> Answer<()> {
    answer(shop::open(&app, store, section, area, go))
}

#[tauri::command]
pub fn shop_prepare(app: AppHandle, store: Store) -> Answer<()> {
    answer(shop::prepare(&app, store))
}

#[tauri::command]
pub fn shop_resize(app: AppHandle, store: Store, area: Area) -> Answer<()> {
    answer(shop::resize(&app, store, area))
}

#[tauri::command]
pub fn shop_hide(app: AppHandle, store: Store) -> Answer<()> {
    answer(shop::hide(&app, store))
}

#[tauri::command]
pub fn shop_close(app: AppHandle, store: Store) -> Answer<()> {
    answer(shop::close(&app, store))
}

#[tauri::command]
pub fn shop_step(app: AppHandle, store: Store, step: Step) -> Answer<()> {
    answer(shop::step(&app, store, step))
}

#[tauri::command]
pub fn shop_browser(app: AppHandle, store: Store) -> Answer<()> {
    shop::current(&app, store).map_or(Ok(()), |url| xdg_open(url.as_str()))
}
