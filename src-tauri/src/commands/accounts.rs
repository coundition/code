use super::open::xdg_open;
use super::Answer;
use crate::epic;
use crate::gog;
use crate::paths::Paths;
use crate::shop;
use crate::sign_in;
use crate::stores::Store;
use std::collections::HashMap;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn accounts(paths: State<Paths>) -> HashMap<Store, String> {
    Store::ALL.into_iter().filter_map(|store| Some((store, store.account(&paths)?))).collect()
}

#[tauri::command]
pub async fn sign_in(app: AppHandle, store: Store) -> Answer<()> {
    sign_in::open_window(&app, store)
}

#[tauri::command]
pub async fn sign_in_code(app: AppHandle, store: Store, code: String) {
    sign_in::finish(&app, store, code.trim()).await
}

#[tauri::command]
pub fn sign_in_browser(store: Store) -> Answer<()> {
    xdg_open(sign_in::page(store).address)
}

#[tauri::command]
pub async fn sign_out(app: AppHandle, paths: State<'_, Paths>, store: Store) -> Answer<()> {
    match store {
        Store::Epic => epic::auth::sign_out(&paths).await,
        Store::Gog => gog::auth::sign_out(&paths),
    }?;
    shop::forget(&app, store)
}
