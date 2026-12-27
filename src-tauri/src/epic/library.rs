use super::cli;
use crate::history::{self, Played};
use crate::paths::{write_file, Paths};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub store: String,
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
}

#[derive(Serialize)]
pub struct InstallSize {
    pub download: u64,
    pub disk: u64,
}

const CACHE: &str = "epic-library.json";

pub fn cached(paths: &Paths) -> Vec<Game> {
    let mut games: Vec<Game> = std::fs::read(paths.cache(CACHE))
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();
    mark(paths, &mut games);
    games
}

pub async fn refresh(paths: &Paths) -> Result<Vec<Game>, String> {
    let list: Vec<Value> = cli::json(paths, &["list", "--json"]).await?;
    let mut games: Vec<Game> = list.iter().filter_map(from_legendary).collect();
    let data = serde_json::to_vec(&games).map_err(|e| e.to_string())?;
    write_file(&paths.cache(CACHE), &data)?;
    mark(paths, &mut games);
    Ok(games)
}

pub fn forget(paths: &Paths) {
    let _ = std::fs::remove_file(paths.cache(CACHE));
}

pub fn installed(paths: &Paths) -> Value {
    std::fs::read(paths.epic().join("installed.json"))
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or(Value::Null)
}

pub fn is_installed(paths: &Paths, id: &str) -> bool {
    installed(paths).get(id).is_some()
}

pub async fn install_size(paths: &Paths, id: &str) -> Result<InstallSize, String> {
    let info: Value = cli::json(paths, &["info", id, "--json", "--platform", "Windows"]).await?;
    let read = |key: &str| info["manifest"][key].as_u64();
    match (read("download_size"), read("disk_size")) {
        (Some(download), Some(disk)) => Ok(InstallSize { download, disk }),
        _ => Err("Epic didn't say how big this game is.".into()),
    }
}

fn mark(paths: &Paths, games: &mut [Game]) {
    mark_installed(games, &installed(paths));
    let history = history::load(paths);
    for game in games {
        game.played = history.get(&game.id).cloned();
    }
}

fn mark_installed(games: &mut [Game], installed: &Value) {
    for game in games {
        game.installed = installed.get(&game.id).map(|entry| Installed {
            folder: text(&entry["install_path"]).unwrap_or_default(),
            size: entry["install_size"].as_u64().unwrap_or(0),
            version: text(&entry["version"]).unwrap_or_default(),
        });
    }
}

fn from_legendary(entry: &Value) -> Option<Game> {
    let metadata = &entry["metadata"];
    Some(Game {
        id: text(&entry["app_name"])?,
        store: "epic".into(),
        title: text(&entry["app_title"])?.trim().into(),
        developer: text(&metadata["developer"]),
        description: text(&metadata["description"]),
        cover: image(metadata, &["DieselGameBoxTall", "OfferImageTall"]),
        hero: image(metadata, &["DieselGameBox", "OfferImageWide"]),
        needs_launcher: text(&metadata["customAttributes"]["ThirdPartyManagedApp"]["value"]),
        latest_version: text(&entry["asset_infos"]["Windows"]["build_version"]),
        installed: None,
        played: None,
    })
}

fn image(metadata: &Value, kinds: &[&str]) -> Option<String> {
    let images = metadata["keyImages"].as_array()?;
    kinds
        .iter()
        .find_map(|kind| images.iter().find(|image| image["type"] == *kind))
        .and_then(|image| text(&image["url"]))
        .filter(|url| url.starts_with("https://"))
}

fn text(value: &Value) -> Option<String> {
    value.as_str().filter(|text| !text.trim().is_empty()).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_a_legendary_entry() {
        let entry = json!({
            "app_name": "Catnip", "app_title": "Borderlands 3 ",
            "asset_infos": { "Windows": { "build_version": "2.0" } },
            "metadata": {
                "developer": "Gearbox", "description": "",
                "keyImages": [
                    { "type": "Thumbnail", "url": "https://x/t.jpg" },
                    { "type": "DieselGameBoxTall", "url": "https://x/tall.jpg" }
                ],
                "customAttributes": {}
            }
        });
        let mut games = vec![from_legendary(&entry).unwrap()];
        mark_installed(
            &mut games,
            &json!({ "Catnip": { "install_path": "/g/bl3", "install_size": 5, "version": "1.0" } }),
        );
        let game = &games[0];
        assert_eq!(game.title, "Borderlands 3");
        assert_eq!(game.cover.as_deref(), Some("https://x/tall.jpg"));
        assert_eq!((&game.hero, &game.description, &game.needs_launcher), (&None, &None, &None));
        assert_eq!(game.latest_version.as_deref(), Some("2.0"));
        assert_eq!(game.installed.as_ref().unwrap().version, "1.0");
    }
}
