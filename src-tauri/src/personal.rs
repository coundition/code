use crate::paths::{write_file, Paths};
use crate::settings::{self, Settings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Personal {
    pub games: BTreeMap<String, Choices>,
    pub collections: Vec<Collection>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choices {
    pub favourite: bool,
    pub hidden: bool,
    pub preferred: bool,
    pub proton: Option<String>,
    pub overlay: Option<bool>,
    pub game_mode: Option<bool>,
    pub cloud_saves: Option<bool>,
    pub opengl: bool,
    pub auto_update: bool,
    pub launch_options: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
    pub games: Vec<String>,
}

pub fn load(paths: &Paths) -> Personal {
    std::fs::read(paths.personal())
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

pub fn save(paths: &Paths, mut personal: Personal) -> Result<(), String> {
    personal.games.retain(|_, choices| *choices != Choices::default());
    let data = serde_json::to_vec_pretty(&personal).map_err(|e| e.to_string())?;
    write_file(&paths.personal(), &data)
}

pub fn for_game(paths: &Paths, id: &str) -> (Settings, Choices) {
    let mut settings = settings::load(paths);
    let choices = load(paths).games.remove(id).unwrap_or_default();
    if let Some(proton) = &choices.proton {
        settings.proton = Some(proton.clone()).filter(|name| !name.is_empty());
    }
    settings.overlay = choices.overlay.unwrap_or(settings.overlay);
    settings.game_mode = choices.game_mode.unwrap_or(settings.game_mode);
    settings.cloud_saves = choices.cloud_saves.unwrap_or(settings.cloud_saves);
    (settings, choices)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(folder: &tempfile::TempDir) -> Paths {
        Paths { data: folder.path().into(), tools: folder.path().into() }
    }

    #[test]
    fn keeps_choices_and_drops_games_without_any() {
        let folder = tempfile::tempdir().unwrap();
        let paths = paths(&folder);
        let favourite = Choices { favourite: true, ..Choices::default() };
        let collection = Collection { id: "1".into(), name: "With friends".into(), games: vec!["a".into()] };
        let games = BTreeMap::from([("a".to_string(), favourite.clone()), ("b".to_string(), Choices::default())]);
        save(&paths, Personal { games, collections: vec![collection.clone()] }).unwrap();
        assert_eq!(load(&paths), Personal { games: BTreeMap::from([("a".into(), favourite)]), collections: vec![collection] });
    }

    #[test]
    fn a_game_can_differ_from_the_settings() {
        let folder = tempfile::tempdir().unwrap();
        let paths = paths(&folder);
        settings::save(&paths, &Settings { proton: Some("GE".into()), overlay: true, ..Settings::default() }).unwrap();
        let own = Choices { proton: Some(String::new()), overlay: Some(false), ..Choices::default() };
        let other = Choices { proton: Some("Old".into()), game_mode: Some(true), ..Choices::default() };
        save(&paths, Personal { games: BTreeMap::from([("a".into(), own), ("b".into(), other)]), ..Personal::default() }).unwrap();
        let read = |id: &str| {
            let (found, _) = for_game(&paths, id);
            (found.proton, found.overlay, found.game_mode)
        };
        assert_eq!(read("a"), (None, false, false));
        assert_eq!(read("b"), (Some("Old".into()), true, true));
        assert_eq!(read("c"), (Some("GE".into()), true, false));
    }
}
