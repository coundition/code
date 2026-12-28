use crate::about::{self, get};
use crate::gog::auth::client;
use crate::gog::library::text;
use crate::library::Game;
use crate::paths::{write_file, Paths};
use reqwest::{Client, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Platinum,
    Gold,
    Silver,
    Bronze,
    Borked,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reports {
    pub steam_id: u32,
    pub tier: Tier,
    pub total: u64,
}

pub async fn load(paths: &Paths, game: &Game) -> Result<Option<Reports>, String> {
    let file = paths.cache(&format!("protondb/{}-{}.json", game.store.id(), game.id));
    let saved: Option<Option<Reports>> = std::fs::read(&file).ok().and_then(|data| serde_json::from_slice(&data).ok());
    if let (Some(reports), true) = (&saved, about::is_fresh(&file)) {
        return Ok(reports.clone());
    }
    match fetch(game).await {
        Ok(reports) => {
            let data = serde_json::to_vec(&reports).map_err(|e| e.to_string())?;
            write_file(&file, &data)?;
            Ok(reports)
        }
        Err(error) => saved.ok_or(error),
    }
}

async fn fetch(game: &Game) -> Result<Option<Reports>, String> {
    let client = client()?;
    let url = format!("https://gamesdb.gog.com/platforms/{}/external_releases/{}", game.store.id(), game.id);
    let release = get(&client, &url).await?.filter(|release| about::is_about(release, &game.title)).unwrap_or_default();
    let mut on_steam = false;
    for id in about::steam_ids(&release) {
        let page = steam_page(&client, id).await?;
        if !text(&page["name"]).is_some_and(|name| about::same_game(&name, &game.title)) {
            continue;
        }
        on_steam = true;
        if let Some(reports) = ask(&client, id).await? {
            return Ok(Some(reports));
        }
    }
    if on_steam {
        return Ok(None);
    }
    let title = text(&release["title"]["*"]).unwrap_or_else(|| game.title.clone());
    let url = Url::parse_with_params("https://store.steampowered.com/api/storesearch/?cc=us&l=english", [("term", bare(&title))]);
    let results = get(&client, url.map_err(|e| e.to_string())?.as_str()).await?.unwrap_or_default();
    let Some(id) = only_match(&results, &title) else {
        return Ok(None);
    };
    let page = steam_page(&client, &id).await?;
    let makers = makers(&release["game"]).into_iter().chain(game.developer.clone()).collect::<Vec<_>>();
    if page["type"] == "game" && shares_a_maker(&page, &makers) {
        return ask(&client, &id).await;
    }
    Ok(None)
}

async fn steam_page(client: &Client, id: &str) -> Result<Value, String> {
    let url = format!("https://store.steampowered.com/api/appdetails?appids={id}&l=english&filters=basic,developers,publishers");
    Ok(get(client, &url).await?.map(|mut answer| answer[id]["data"].take()).unwrap_or_default())
}

async fn ask(client: &Client, id: &str) -> Result<Option<Reports>, String> {
    let url = format!("https://www.protondb.com/api/v1/reports/summaries/{id}.json");
    let summary = get(client, &url).await?.unwrap_or_default();
    Ok(id.parse().ok().and_then(|id| read(id, &summary)))
}

fn bare(title: &str) -> String {
    title.replace(['™', '®', '©'], "").trim().to_string()
}

fn only_match(results: &Value, title: &str) -> Option<String> {
    let items = results["items"].as_array()?;
    let mut same = items.iter().filter(|item| item["name"].as_str().is_some_and(|name| bare(name) == bare(title)));
    let id = same.next()?["id"].as_u64()?;
    same.next().is_none().then(|| id.to_string())
}

fn makers(page: &Value) -> Vec<String> {
    let names = ["developers", "publishers"].into_iter().flat_map(|key| page[key].as_array().into_iter().flatten());
    names.filter_map(|maker| text(maker).or(text(&maker["name"]))).collect()
}

fn shares_a_maker(page: &Value, known: &[String]) -> bool {
    makers(page).iter().any(|maker| known.iter().any(|name| about::same_game(maker, name)))
}

fn read(steam_id: u32, summary: &Value) -> Option<Reports> {
    if !matches!(summary["confidence"].as_str()?, "low" | "moderate" | "good" | "strong") {
        return None;
    }
    Some(Reports { steam_id, tier: Tier::deserialize(&summary["tier"]).ok()?, total: summary["total"].as_u64()? })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_what_players_report() {
        let summary = json!({ "confidence": "strong", "tier": "gold", "total": 2839, "trendingTier": "platinum" });
        assert_eq!(read(1091500, &summary), Some(Reports { steam_id: 1091500, tier: Tier::Gold, total: 2839 }));
    }

    #[test]
    fn ignores_games_with_too_few_reports() {
        assert_eq!(read(1, &json!({ "confidence": "inadequate", "tier": "gold", "total": 1 })), None);
        assert_eq!(read(1, &json!({ "confidence": "strong", "tier": "pending", "total": 3 })), None);
        assert_eq!(read(1, &Value::Null), None);
    }

    #[test]
    fn finds_a_game_on_steam_by_its_name() {
        let results = json!({ "items": [{ "id": 1, "name": "REMATCH" }, { "id": 2, "name": "REmatch" }, { "id": 3, "name": "REMATCH Demo" }] });
        assert_eq!(only_match(&results, "REMATCH™").as_deref(), Some("1"));
        assert_eq!(only_match(&results, "Rematch"), None);
        let twice = json!({ "items": [{ "id": 1, "name": "Skybound" }, { "id": 2, "name": "Skybound" }] });
        assert_eq!(only_match(&twice, "Skybound"), None);
    }

    #[test]
    fn refuses_a_game_from_somebody_else() {
        let page = json!({ "developers": ["Nadeo"], "publishers": ["Ubisoft"] });
        assert!(shares_a_maker(&page, &["Ubisoft Entertainment".into()]));
        assert!(!shares_a_maker(&page, &["Epic Dev Test Account".into()]));
        assert_eq!(makers(&json!({ "developers": [{ "name": "Nadeo" }] })), ["Nadeo"]);
    }
}
