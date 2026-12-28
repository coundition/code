use crate::about::{self, get};
use crate::gog::auth::client;
use crate::gog::library::text;
use crate::library::Game;
use crate::paths::{write_file, Paths};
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
    let Some(release) = get(&client, &url).await?.filter(|release| about::is_about(release, &game.title)) else {
        return Ok(None);
    };
    for id in about::steam_ids(&release) {
        let url = format!("https://store.steampowered.com/api/appdetails?appids={id}&l=english&filters=basic");
        let page = get(&client, &url).await?.unwrap_or_default();
        if !text(&page[id]["data"]["name"]).is_some_and(|name| about::same_game(&name, &game.title)) {
            continue;
        }
        let url = format!("https://www.protondb.com/api/v1/reports/summaries/{id}.json");
        let summary = get(&client, &url).await?.unwrap_or_default();
        if let Some(reports) = id.parse().ok().and_then(|id| read(id, &summary)) {
            return Ok(Some(reports));
        }
    }
    Ok(None)
}

fn read(steam_id: u32, summary: &Value) -> Option<Reports> {
    if !matches!(summary["confidence"].as_str()?, "moderate" | "good" | "strong") {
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
        assert_eq!(read(1, &json!({ "confidence": "low", "tier": "gold", "total": 3 })), None);
        assert_eq!(read(1, &json!({ "confidence": "strong", "tier": "pending", "total": 3 })), None);
        assert_eq!(read(1, &Value::Null), None);
    }
}
