use crate::history::{self, Played};
use crate::paths::{write_file, Paths};
use crate::shortcuts::Shortcuts;
use crate::stores::Store;
use crate::support::Linux;
use crate::{epic, gog, support};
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
    #[serde(default)]
    pub linux: Linux,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Installed {
    pub folder: String,
    pub size: u64,
    pub version: String,
    #[serde(default)]
    pub outdated: bool,
    #[serde(default)]
    pub shortcut: bool,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct InstallSize {
    pub download: u64,
    pub disk: u64,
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
    let shortcuts = Shortcuts::find();
    let verdicts = Store::ALL.map(|store| (store, support::load(paths, store)));
    for game in &mut games {
        let known = verdicts.iter().find(|(store, _)| *store == game.store);
        game.linux = known.and_then(|(_, list)| list.get(&game.id)).map(|verdict| verdict.linux).unwrap_or_default();
        game.played = history.get(&game.id).cloned();
        if let Some(installed) = &mut game.installed {
            installed.shortcut = shortcuts.as_ref().is_some_and(|shortcuts| shortcuts.exists(game.store, &game.id));
        }
    }
    games
}

pub async fn refresh(paths: &Paths, store: Store) -> Result<(), String> {
    if store.account(paths).is_none() {
        return Ok(());
    }
    let result = match store {
        Store::Epic => epic::library::refresh(paths).await,
        Store::Gog => gog::library::refresh(paths).await,
    };
    if store.account(paths).is_none() {
        forget(paths, store);
        return Ok(());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn signing_out_during_a_refresh_leaves_no_games_behind() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().into(), tools: folder.path().into() };
        write_file(&paths.epic().join("user.json"), br#"{"displayName":"Ada"}"#).unwrap();
        let script = "import os\nos.remove(os.environ['LEGENDARY_CONFIG_PATH'] + '/user.json')\nprint('[{\"app_name\":\"a\",\"app_title\":\"A\"}]')\n";
        std::fs::write(paths.legendary(), script).unwrap();
        refresh(&paths, Store::Epic).await.unwrap();
        assert!(cached(&paths).is_empty());
    }
}
