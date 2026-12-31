use crate::library;
use crate::paths::Paths;
use crate::stores::Store;
use crate::{epic, gog};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dlc {
    pub id: String,
    pub title: String,
    pub size: Option<u64>,
    pub downloadable: bool,
    #[serde(default)]
    pub installed: bool,
}

pub fn known(paths: &Paths) -> BTreeMap<String, Vec<Dlc>> {
    let mut found = epic::dlc::known(paths);
    for game in library::load(paths, Store::Gog) {
        let list = gog::dlc::known(paths, &game.id);
        if !list.is_empty() {
            found.insert(game.id, list);
        }
    }
    found
}

pub async fn refresh(paths: &Paths, id: &str) -> Result<Vec<Dlc>, String> {
    match Store::of(paths, id) {
        Store::Epic => Ok(epic::dlc::known(paths).remove(id).unwrap_or_default()),
        Store::Gog => gog::dlc::refresh(paths, id).await,
    }
}
