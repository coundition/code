use super::cli;
use crate::library::{self, Game, InstallSize, Installed};
use crate::paths::Paths;
use crate::stores::Store;
use serde_json::Value;
use std::path::{Component, Path, PathBuf};

pub async fn refresh(paths: &Paths) -> Result<(), String> {
    let list: Vec<Value> = cli::json(paths, &["list", "--json"]).await?;
    let games: Vec<Game> = list.iter().filter_map(from_legendary).collect();
    library::save(paths, Store::Epic, &games)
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

pub fn folder_name(paths: &Paths, id: &str) -> Option<String> {
    let data = std::fs::read(paths.epic().join("metadata").join(format!("{id}.json"))).ok()?;
    let game: Value = serde_json::from_slice(&data).ok()?;
    let name = text(&game["metadata"]["customAttributes"]["FolderName"]["value"]).unwrap_or_else(|| id.into()).trim().to_string();
    let inside = !name.is_empty() && Path::new(&name).components().all(|part| matches!(part, Component::Normal(_)));
    inside.then_some(name)
}

pub fn program(paths: &Paths, id: &str) -> Option<PathBuf> {
    let entry = &installed(paths)[id];
    Some(Path::new(&text(&entry["install_path"])?).join(text(&entry["executable"])?.replace('\\', "/")))
}

pub async fn install_size(paths: &Paths, id: &str) -> Result<InstallSize, String> {
    let info: Value = cli::json(paths, &["info", id, "--json", "--platform", "Windows"]).await?;
    let read = |key: &str| info["manifest"][key].as_u64();
    match (read("download_size"), read("disk_size")) {
        (Some(download), Some(disk)) => Ok(InstallSize { download, disk }),
        _ => Err("Epic didn't say how big this game is.".into()),
    }
}

pub fn mark_installed(games: &mut [Game], installed: &Value) {
    for game in games {
        game.installed = installed.get(&game.id).map(|entry| {
            let version = text(&entry["version"]).unwrap_or_default();
            Installed {
                folder: text(&entry["install_path"]).unwrap_or_default(),
                size: entry["install_size"].as_u64().unwrap_or(0),
                outdated: game.latest_version.as_ref().is_some_and(|latest| *latest != version),
                version,
                shortcut: false,
            }
        });
    }
}

fn from_legendary(entry: &Value) -> Option<Game> {
    let metadata = &entry["metadata"];
    Some(Game {
        id: text(&entry["app_name"])?,
        store: Store::Epic,
        title: text(&entry["app_title"])?.trim().into(),
        developer: text(&metadata["developer"]),
        description: text(&metadata["description"]),
        cover: image(metadata, &["DieselGameBoxTall", "OfferImageTall"]),
        hero: image(metadata, &["DieselGameBox", "OfferImageWide"]),
        needs_launcher: text(&metadata["customAttributes"]["ThirdPartyManagedApp"]["value"]),
        latest_version: text(&entry["asset_infos"]["Windows"]["build_version"]),
        installed: None,
        played: None,
        linux: Default::default(),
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
        let installed = game.installed.as_ref().unwrap();
        assert_eq!((installed.version.as_str(), installed.outdated), ("1.0", true));
    }
}
