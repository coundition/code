use super::library::{installed, is_installed};
use crate::dlc::Dlc;
use crate::paths::Paths;
use serde_json::Value;
use std::collections::BTreeMap;

fn owned(paths: &Paths) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(paths.epic().join("assets.json")).ok()?).ok()
}

fn read(paths: &Paths) -> Vec<(String, Dlc, Option<String>)> {
    let (here, owned) = (installed(paths), owned(paths));
    let files = std::fs::read_dir(paths.epic().join("metadata")).into_iter().flatten().flatten();
    let found = files.filter_map(|file| {
        let entry: Value = serde_json::from_slice(&std::fs::read(file.path()).ok()?).ok()?;
        let id = entry["app_name"].as_str()?;
        let game = entry["metadata"]["mainGameItem"]["releaseInfo"][0]["appId"].as_str()?;
        let still_owned = |list: &Value| list["Windows"].as_array().is_none_or(|assets| assets.iter().any(|asset| asset["app_name"] == id));
        if !owned.as_ref().is_none_or(still_owned) {
            return None;
        }
        let latest = entry["asset_infos"]["Windows"]["build_version"].as_str().map(str::to_string);
        let dlc = Dlc {
            id: id.into(),
            title: entry["app_title"].as_str()?.trim().into(),
            size: here[id]["install_size"].as_u64(),
            downloadable: latest.is_some(),
            installed: here.get(id).is_some(),
        };
        Some((game.to_string(), dlc, latest))
    });
    found.collect()
}

pub fn known(paths: &Paths) -> BTreeMap<String, Vec<Dlc>> {
    let mut games: BTreeMap<String, Vec<Dlc>> = BTreeMap::new();
    for (game, dlc, _) in read(paths) {
        games.entry(game).or_default().push(dlc);
    }
    games.values_mut().for_each(|list| list.sort_by(|a, b| a.title.cmp(&b.title)));
    games
}

pub fn outdated(paths: &Paths, game: &str) -> Vec<String> {
    let here = installed(paths);
    let wanted = |(owner, dlc, latest): &(String, Dlc, Option<String>)| {
        owner == game && dlc.installed && latest.as_deref().is_some_and(|latest| here[&dlc.id]["version"] != latest)
    };
    read(paths).into_iter().filter(wanted).map(|(_, dlc, _)| dlc.id).collect()
}

pub fn installed_for(paths: &Paths, game: &str) -> Vec<String> {
    known(paths).remove(game).unwrap_or_default().into_iter().map(|dlc| dlc.id).filter(|id| is_installed(paths, id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::write_file;
    use serde_json::json;

    fn add(paths: &Paths, id: &str, game: Option<&str>, version: Option<&str>) {
        let builds = version.map_or(json!({}), |version| json!({ "Windows": { "build_version": version } }));
        let main = game.map_or(json!({}), |game| json!({ "mainGameItem": { "releaseInfo": [{ "appId": game }] } }));
        let entry = json!({ "app_name": id, "app_title": id, "asset_infos": builds, "metadata": main });
        write_file(&paths.epic().join(format!("metadata/{id}.json")), entry.to_string().as_bytes()).unwrap();
    }

    #[test]
    fn finds_dlc_by_game_and_updates_only_what_is_installed() {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths { data: root.path().into(), tools: root.path().into() };
        add(&paths, "Game", None, Some("2"));
        add(&paths, "Story", Some("Game"), Some("2"));
        add(&paths, "Bonus", Some("Game"), Some("2"));
        add(&paths, "Coins", Some("Game"), None);
        write_file(&paths.epic().join("installed.json"), br#"{"Game": {"version": "1"}, "Story": {"version": "1", "install_size": 5}}"#).unwrap();
        let games = known(&paths);
        let found: Vec<_> = games["Game"].iter().map(|dlc| (dlc.id.as_str(), dlc.downloadable, dlc.installed, dlc.size)).collect();
        assert_eq!(found, [("Bonus", true, false, None), ("Coins", false, false, None), ("Story", true, true, Some(5))]);
        assert_eq!(games.len(), 1);
        assert_eq!(outdated(&paths, "Game"), ["Story"]);
        assert_eq!(installed_for(&paths, "Game"), ["Story"]);
    }
}
