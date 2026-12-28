use super::Answer;
use crate::about::{self, About};
use crate::epic;
use crate::gog;
use crate::library::{self, Game, InstallSize};
use crate::paths::{check_id, Paths};
use crate::personal::{self, Personal};
use crate::protondb::{self, Reports};
use crate::stores::Store;
use crate::support;
use crate::videos::Videos;
use tauri::State;

#[tauri::command]
pub fn library_cached(paths: State<Paths>) -> Vec<Game> {
    library::cached(&paths)
}

#[tauri::command]
pub async fn library_refresh(paths: State<'_, Paths>, store: Store) -> Answer<()> {
    library::refresh(&paths, store).await
}

#[tauri::command]
pub async fn library_support(paths: State<'_, Paths>, store: Store) -> Answer<bool> {
    support::check(&paths, store).await
}

#[tauri::command]
pub async fn game_about(paths: State<'_, Paths>, id: String) -> Answer<Option<About>> {
    check_id(&id)?;
    match library::cached(&paths).into_iter().find(|game| game.id == id) {
        Some(game) => about::load(&paths, &game).await,
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn game_reports(paths: State<'_, Paths>, id: String) -> Answer<Option<Reports>> {
    check_id(&id)?;
    match library::cached(&paths).into_iter().find(|game| game.id == id) {
        Some(game) => protondb::load(&paths, &game).await,
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn install_size(paths: State<'_, Paths>, id: String) -> Answer<InstallSize> {
    check_id(&id)?;
    match Store::of(&paths, &id) {
        Store::Epic => epic::library::install_size(&paths, &id).await,
        Store::Gog => gog::install::install_size(&paths, &id).await,
    }
}

#[tauri::command]
pub fn personal_get(paths: State<Paths>) -> Personal {
    personal::load(&paths)
}

#[tauri::command]
pub fn personal_save(paths: State<Paths>, personal: Personal) -> Answer<()> {
    personal::save(&paths, personal)
}

#[tauri::command]
pub async fn video_page(videos: State<'_, Videos>, id: String) -> Answer<String> {
    videos.page(&id).await
}
