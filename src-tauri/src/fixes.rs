use crate::library;
use crate::paths::{write_file, Paths};
use crate::stores::Store;
use serde::Deserialize;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Deserialize)]
struct Entry {
    umu_id: Option<String>,
    codename: Option<String>,
}

pub async fn umu_id(paths: &Paths, store: &str, id: &str) -> String {
    if let Ok(data) = fetch(store).await {
        let _ = write_file(&cache(paths, store), &data);
    }
    known_id(paths, store, id)
}

pub fn window_class(paths: &Paths, store: Store, id: &str) -> String {
    let app_id = other_store_id(paths, store, id).unwrap_or_else(|| known_id(paths, store.umu(), id).replacen("umu-", "", 1));
    format!("steam_app_{app_id}")
}

pub fn other_store_id(paths: &Paths, store: Store, id: &str) -> Option<String> {
    let game = library::load(paths, store).into_iter().find(|game| game.id == id)?;
    game.developer?.to_lowercase().starts_with("rockstar").then(|| own_id(store.umu(), id))
}

fn own_id(store: &str, id: &str) -> String {
    format!("{store}_{}", id.replace(|c: char| !c.is_ascii_alphanumeric(), "_"))
}

fn cache(paths: &Paths, store: &str) -> PathBuf {
    paths.cache(&format!("umu-{store}.json"))
}

fn known_id(paths: &Paths, store: &str, id: &str) -> String {
    let found = std::fs::read(cache(paths, store)).ok().and_then(|data| find(&data, id));
    found.unwrap_or_else(|| format!("umu-{}", own_id(store, id)))
}

async fn fetch(store: &str) -> Result<Vec<u8>, reqwest::Error> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(5)).build()?;
    let url = format!("https://umu.openwinecomponents.org/umu_api.php?store={store}");
    let data = client.get(url).send().await?.error_for_status()?.bytes().await?;
    Ok(data.to_vec())
}

fn find(data: &[u8], id: &str) -> Option<String> {
    let entries: Vec<Entry> = serde_json::from_slice(data).ok()?;
    entries
        .into_iter()
        .find(|entry| entry.codename.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(id)))
        .and_then(|entry| entry.umu_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_fix_for_a_game() {
        let data = br#"[{"umu_id":"umu-397540","codename":"Catnip"},{"umu_id":null,"codename":null}]"#;
        assert_eq!(find(data, "catnip").as_deref(), Some("umu-397540"));
        assert!(find(data, "other").is_none());
    }

    #[test]
    fn every_game_has_its_own_window_class() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().into(), tools: folder.path().into() };
        write_file(&cache(&paths, "egs"), br#"[{"umu_id":"umu-397540","codename":"Catnip"}]"#).unwrap();
        assert_eq!(window_class(&paths, Store::Epic, "Catnip"), "steam_app_397540");
        assert_eq!(window_class(&paths, Store::Epic, "a-1.b"), "steam_app_egs_a_1_b");
        assert_eq!(known_id(&paths, "gog", "1207"), "umu-gog_1207");
    }

    #[test]
    fn only_rockstar_games_lose_their_steam_number() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().into(), tools: folder.path().into() };
        let games = br#"[{"id":"Heather","store":"epic","title":"R","developer":"Rockstar Games"},{"id":"Catnip","store":"epic","title":"B","developer":"Gearbox"}]"#;
        write_file(&paths.cache("epic-library.json"), games).unwrap();
        write_file(&cache(&paths, "egs"), br#"[{"umu_id":"umu-1174180","codename":"Heather"}]"#).unwrap();
        assert_eq!(other_store_id(&paths, Store::Epic, "Heather").as_deref(), Some("egs_Heather"));
        assert_eq!(other_store_id(&paths, Store::Epic, "Catnip"), None);
        assert_eq!(known_id(&paths, "egs", "Heather"), "umu-1174180");
        assert_eq!(window_class(&paths, Store::Epic, "Heather"), "steam_app_egs_Heather");
    }
}
