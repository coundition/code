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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Verdict {
    pub unsupported: bool,
    checked: u64,
}

pub type Verdicts = HashMap<String, Verdict>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum AntiCheat {
    Works,
    Refused,
    Broken,
}

#[derive(Default)]
struct AntiCheats {
    by_name: HashMap<String, AntiCheat>,
    by_steam: HashMap<String, AntiCheat>,
}

const LIST: &str = "https://raw.githubusercontent.com/AreWeAntiCheatYet/AreWeAntiCheatYet/master/games.json";
const VALVE: &str = "https://store.steampowered.com/saleaction/ajaxgetdeckappcompatibilityreport?nAppID=";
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
            tasks.spawn(async move { (is_unsupported(&client, &list, &game).await, game.id) });
        }
        for (answer, id) in tasks.join_all().await {
            let Ok(unsupported) = answer else { continue };
            let old = verdicts.insert(id, Verdict { unsupported, checked: now });
            changed |= old.is_some_and(|old| old.unsupported) != unsupported;
        }
    }
    let data = serde_json::to_vec(&verdicts).map_err(|e| e.to_string())?;
    write_file(&file(paths, store), &data)?;
    Ok(changed)
}

fn is_due(verdict: Option<&Verdict>, now: u64) -> bool {
    verdict.is_none_or(|verdict| now.abs_diff(verdict.checked) >= KEEP_SECONDS)
}

async fn is_unsupported(client: &Client, list: &AntiCheats, game: &Game) -> Result<bool, String> {
    let named = list.by_name.get(&plain(&game.title)).copied();
    if let Some(answer) = certain(named) {
        return Ok(answer);
    }
    let url = format!("https://gamesdb.gog.com/platforms/{}/external_releases/{}", game.store.id(), game.id);
    let release = get(client, &url).await?.unwrap_or_default();
    let ids = if about::is_about(&release, &game.title) { about::steam_ids(&release) } else { Vec::new() };
    let known = named.or_else(|| ids.iter().find_map(|id| list.by_steam.get(*id).copied()));
    if let Some(answer) = certain(known) {
        return Ok(answer);
    }
    for id in ids {
        let report = get(client, &format!("{VALVE}{id}")).await?.unwrap_or_default();
        if let Some(answer) = read_valve(&report) {
            return Ok(answer);
        }
    }
    Ok(known == Some(AntiCheat::Broken))
}

fn certain(anti_cheat: Option<AntiCheat>) -> Option<bool> {
    match anti_cheat? {
        AntiCheat::Works => Some(false),
        AntiCheat::Refused => Some(true),
        AntiCheat::Broken => None,
    }
}

fn read_valve(report: &Value) -> Option<bool> {
    match report["results"]["steamos_resolved_category"].as_u64()? {
        0 => None,
        category => Some(category == 1),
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
        assert_eq!(certain(named("VALORANT")), Some(true));
        assert_eq!(certain(named("Rocket League®")), Some(false));
        assert_eq!((named("PUBG"), certain(named("PUBG"))), (Some(AntiCheat::Broken), None));
        assert_eq!(named("Later"), None);
        assert_eq!(list.by_steam["252950"], AntiCheat::Works);
    }

    #[test]
    fn reads_what_valve_says_about_steamos() {
        let report = |category: Value| json!({ "success": 1, "results": { "resolved_category": 1, "steamos_resolved_category": category } });
        assert_eq!(read_valve(&report(json!(1))), Some(true));
        assert_eq!(read_valve(&report(json!(2))), Some(false));
        assert_eq!(read_valve(&report(json!(0))), None);
        assert_eq!(read_valve(&report(Value::Null)), None);
        assert_eq!(read_valve(&json!({ "success": 1, "results": [] })), None);
    }

    #[test]
    fn asks_again_after_a_week() {
        let verdict = Verdict { unsupported: true, checked: 1000 };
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
        games.iter().filter(|game| game.unsupported).for_each(|game| println!("{}", game.title));
    }
}
