use crate::about::{self, get};
use crate::gog::auth::client;
use crate::library::{self, Game};
use crate::paths::{write_file, Paths};
use crate::stores::Store;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::task::JoinSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Linux {
    #[default]
    Works,
    OfflineOnly,
    Unsupported,
    Blocked,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    pub linux: Linux,
    checked: u64,
}

pub type Verdicts = HashMap<String, Verdict>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum AntiCheat {
    Works,
    Refused,
    Broken,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Valve {
    Works,
    AntiCheat,
    Refuses,
}

#[derive(Default)]
struct AntiCheats {
    by_name: HashMap<String, AntiCheat>,
    by_steam: HashMap<String, AntiCheat>,
}

const LIST: &str = "https://raw.githubusercontent.com/AreWeAntiCheatYet/AreWeAntiCheatYet/master/games.json";
const VALVE: &str = "https://store.steampowered.com/saleaction/ajaxgetdeckappcompatibilityreport?nAppID=";
const STEAM_SINGLE_PLAYER: u64 = 2;
const KEEP_SECONDS: u64 = 7 * 24 * 60 * 60;
const AT_ONCE: usize = 8;

fn file(paths: &Paths, store: Store) -> std::path::PathBuf {
    paths.cache(&format!("{}-support.json", store.id()))
}

pub fn load(paths: &Paths, store: Store) -> Verdicts {
    std::fs::read(file(paths, store)).ok().and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default()
}

pub async fn check(paths: &Paths, store: Store) -> Result<bool, String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs());
    let mut verdicts = load(paths, store);
    let due: Vec<Game> = library::load(paths, store).into_iter().filter(|game| is_due(verdicts.get(&game.id), now)).collect();
    if due.is_empty() {
        return Ok(false);
    }
    let client = client()?;
    let list = get(&client, LIST).await?.ok_or("The anti-cheat list is gone.")?;
    let list = Arc::new(read_list(&list));
    let mut changed = false;
    for group in due.chunks(AT_ONCE) {
        let mut tasks = JoinSet::new();
        for game in group.iter().cloned() {
            let (client, list) = (client.clone(), list.clone());
            tasks.spawn(async move { (judge(&client, &list, &game).await, game.id) });
        }
        for (answer, id) in tasks.join_all().await {
            let Ok(linux) = answer else { continue };
            let old = verdicts.insert(id, Verdict { linux, checked: now });
            changed |= old.map(|old| old.linux).unwrap_or_default() != linux;
        }
    }
    let data = serde_json::to_vec(&verdicts).map_err(|e| e.to_string())?;
    write_file(&file(paths, store), &data)?;
    Ok(changed)
}

fn is_due(verdict: Option<&Verdict>, now: u64) -> bool {
    verdict.is_none_or(|verdict| now.abs_diff(verdict.checked) >= KEEP_SECONDS)
}

async fn judge(client: &Client, list: &AntiCheats, game: &Game) -> Result<Linux, String> {
    let named = list.by_name.get(&plain(&game.title)).copied();
    if named == Some(AntiCheat::Works) {
        return Ok(Linux::Works);
    }
    let url = format!("https://gamesdb.gog.com/platforms/{}/external_releases/{}", game.store.id(), game.id);
    let release = get(client, &url).await?.filter(|release| about::is_about(release, &game.title)).unwrap_or_default();
    let ids = about::steam_ids(&release);
    let mut known = named.or_else(|| ids.iter().find_map(|id| list.by_steam.get(*id).copied()));
    if matches!(known, None | Some(AntiCheat::Broken)) {
        for id in &ids {
            let report = get(client, &format!("{VALVE}{id}")).await?.unwrap_or_default();
            match read_valve(&report) {
                Some(Valve::Works) => return Ok(Linux::Works),
                Some(Valve::Refuses) => return Ok(Linux::Unsupported),
                Some(Valve::AntiCheat) => known = Some(AntiCheat::Refused),
                None => continue,
            }
            break;
        }
    }
    if matches!(known, None | Some(AntiCheat::Works)) {
        return Ok(Linux::Works);
    }
    let alone = plays_alone(client, &release, &ids).await?;
    Ok(if alone { Linux::OfflineOnly } else { Linux::Blocked })
}

async fn plays_alone(client: &Client, release: &Value, ids: &[&str]) -> Result<bool, String> {
    for id in ids {
        let url = format!("https://store.steampowered.com/api/appdetails?appids={id}&l=english&filters=categories");
        let page = get(client, &url).await?.unwrap_or_default();
        if let Some(kinds) = page[*id]["data"]["categories"].as_array() {
            return Ok(kinds.iter().any(|kind| kind["id"] == STEAM_SINGLE_PLAYER));
        }
    }
    let mut modes = release["game"]["game_modes"].as_array().into_iter().flatten();
    Ok(modes.any(|mode| mode["slug"] == "single-player"))
}

fn read_valve(report: &Value) -> Option<Valve> {
    let results = &report["results"];
    match results["steamos_resolved_category"].as_u64()? {
        0 => None,
        1 => {
            let mut reasons = results["steamos_resolved_items"].as_array().into_iter().flatten();
            let anti_cheat = reasons.any(|reason| reason["loc_token"].as_str().is_some_and(|text| text.contains("AntiCheat")));
            Some(if anti_cheat { Valve::AntiCheat } else { Valve::Refuses })
        }
        _ => Some(Valve::Works),
    }
}

fn read_list(list: &Value) -> AntiCheats {
    let mut found = AntiCheats::default();
    for entry in list.as_array().into_iter().flatten() {
        let state = match entry["status"].as_str() {
            Some("Supported" | "Running") => AntiCheat::Works,
            Some("Denied") => AntiCheat::Refused,
            Some("Broken") => AntiCheat::Broken,
            _ => continue,
        };
        if let Some(name) = entry["name"].as_str().map(plain).filter(|name| !name.is_empty()) {
            found.by_name.insert(name, state);
        }
        if let Some(id) = entry["storeIds"]["steam"].as_str() {
            found.by_steam.insert(id.into(), state);
        }
    }
    found
}

fn plain(title: &str) -> String {
    title.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_the_anti_cheat_list() {
        let list = read_list(&json!([
            { "name": "Valorant", "status": "Denied", "storeIds": {} },
            { "name": "Rocket League", "status": "Supported", "storeIds": { "steam": "252950" } },
            { "name": "PUBG", "status": "Broken", "storeIds": { "steam": "578080" } },
            { "name": "Later", "status": "Planned", "storeIds": {} }
        ]));
        let named = |title: &str| list.by_name.get(&plain(title)).copied();
        assert_eq!(named("VALORANT"), Some(AntiCheat::Refused));
        assert_eq!(named("Rocket League®"), Some(AntiCheat::Works));
        assert_eq!(named("PUBG"), Some(AntiCheat::Broken));
        assert_eq!(named("Later"), None);
        assert_eq!(list.by_steam["252950"], AntiCheat::Works);
    }

    #[test]
    fn reads_what_valve_says_about_steamos() {
        let report = |category: Value| json!({ "results": { "resolved_category": 1, "steamos_resolved_category": category, "steamos_resolved_items": [] } });
        let mut anti_cheat = report(json!(1));
        anti_cheat["results"]["steamos_resolved_items"] = json!([{ "loc_token": "#SteamOS_TestResult_UnsupportedAntiCheat_Other" }]);
        assert_eq!(read_valve(&anti_cheat), Some(Valve::AntiCheat));
        assert_eq!(read_valve(&report(json!(1))), Some(Valve::Refuses));
        assert_eq!(read_valve(&report(json!(2))), Some(Valve::Works));
        assert_eq!(read_valve(&report(json!(0))), None);
        assert_eq!(read_valve(&report(Value::Null)), None);
        assert_eq!(read_valve(&json!({ "success": 1, "results": [] })), None);
    }

    #[test]
    fn asks_again_after_a_week() {
        let verdict = Verdict { linux: Linux::Blocked, checked: 1000 };
        assert!(is_due(None, 1000));
        assert!(!is_due(Some(&verdict), 1000 + KEEP_SECONDS - 1));
        assert!(is_due(Some(&verdict), 1000 + KEEP_SECONDS));
    }

    #[tokio::test]
    #[ignore = "asks the real services"]
    async fn checks_a_real_library() {
        let paths = Paths { data: std::env::var("COUNDITION_DATA").unwrap().into(), tools: "/".into() };
        for store in Store::ALL {
            println!("changed: {:?}", check(&paths, store).await);
            println!("again: {:?}", check(&paths, store).await);
        }
        let games = library::cached(&paths);
        println!("{} games", games.len());
        games.iter().filter(|game| game.linux != Linux::Works).for_each(|game| println!("{} {:?}", game.title, game.linux));
    }
}
