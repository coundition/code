use crate::history::{self, Played};
use crate::paths::{write_file, Paths};
use crate::stores::Store;
use crate::{epic, gog};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub store: Store,
    pub title: String,
    pub developer: Option<String>,
    pub description: Option<String>,
    pub cover: Option<String>,
    pub hero: Option<String>,
    pub needs_launcher: Option<String>,
    pub latest_version: Option<String>,
    pub installed: Option<Installed>,
    pub played: Option<Played>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Installed {
    pub folder: String,
    pub size: u64,
    pub version: String,
    #[serde(default)]
    pub outdated: bool,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct InstallSize {
    pub download: u64,
    pub disk: u64,
}

#[derive(Serialize)]
pub struct Refreshed {
    games: Vec<Game>,
    problems: Vec<String>,
}

fn cache_name(store: Store) -> String {
    format!("{}-library.json", store.id())
}

pub fn load(paths: &Paths, store: Store) -> Vec<Game> {
    std::fs::read(paths.cache(&cache_name(store)))
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

pub fn save(paths: &Paths, store: Store, games: &[Game]) -> Result<(), String> {
    let data = serde_json::to_vec(games).map_err(|e| e.to_string())?;
    write_file(&paths.cache(&cache_name(store)), &data)
}

pub fn forget(paths: &Paths, store: Store) {
    let _ = std::fs::remove_file(paths.cache(&cache_name(store)));
}

pub fn cached(paths: &Paths) -> Vec<Game> {
    let mut epic_games = load(paths, Store::Epic);
    let mut gog_games = load(paths, Store::Gog);
    epic::library::mark_installed(&mut epic_games, &epic::library::installed(paths));
    gog::library::mark_installed(&mut gog_games, &gog::library::installed(paths));
    let history = history::load(paths);
    let mut games = [epic_games, gog_games].concat();
    for game in &mut games {
        game.played = history.get(&game.id).cloned();
    }
    games
}

pub async fn refresh(paths: &Paths) -> Refreshed {
    let signed_in = |store: Store| store.account(paths).is_some();
    let epic = async { if signed_in(Store::Epic) { epic::library::refresh(paths).await } else { Ok(()) } };
    let gog = async { if signed_in(Store::Gog) { gog::library::refresh(paths).await } else { Ok(()) } };
    let (epic, gog) = tokio::join!(epic, gog);
    Refreshed { games: cached(paths), problems: [epic, gog].into_iter().filter_map(Result::err).collect() }
}
