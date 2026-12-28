use crate::gog::auth::client;
use crate::gog::library::text;
use crate::html::{self, Block};
use crate::library::Game;
use crate::paths::{write_file, Paths};
use crate::stores::Store;
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct About {
    pub summary: Option<String>,
    pub details: Vec<Block>,
    pub genres: Vec<String>,
    pub modes: Vec<String>,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub released: Option<String>,
    pub pictures: Vec<Picture>,
    pub videos: Vec<Video>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    pub small: String,
    pub large: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Video {
    pub id: String,
    pub name: Option<String>,
}

const KEEP: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const UNREACHABLE: &str = "Couldn't load the details of this game. Check your connection and try again.";
const PICTURES: usize = 12;
const VIDEOS: usize = 2;

pub async fn load(paths: &Paths, game: &Game) -> Result<Option<About>, String> {
    let file = paths.cache(&format!("about/{}-{}.json", game.store.id(), game.id));
    let saved = std::fs::read(&file).ok().and_then(|data| serde_json::from_slice(&data).ok());
    if let (Some(about), true) = (&saved, is_fresh(&file)) {
        return Ok(Option::clone(about));
    }
    match fetch(game).await {
        Ok(about) => {
            let data = serde_json::to_vec(&about).map_err(|e| e.to_string())?;
            write_file(&file, &data)?;
            Ok(about)
        }
        Err(error) => saved.ok_or(error),
    }
}

pub fn is_fresh(file: &Path) -> bool {
    let age = file.metadata().and_then(|info| info.modified()).ok().and_then(|time| time.elapsed().ok());
    age.is_some_and(|age| age < KEEP)
}

pub async fn get(client: &Client, url: &str) -> Result<Option<Value>, String> {
    let answer = client.get(url).send().await.map_err(|_| UNREACHABLE)?;
    if answer.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let answer = answer.error_for_status().map_err(|_| UNREACHABLE)?;
    answer.json().await.map(Some).map_err(|_| UNREACHABLE.into())
}

async fn fetch(game: &Game) -> Result<Option<About>, String> {
    let client = client()?;
    let url = format!("https://gamesdb.gog.com/platforms/{}/external_releases/{}", game.store.id(), game.id);
    let Some(release) = get(&client, &url).await? else {
        return Ok(None);
    };
    let Some(mut about) = read(&release, &game.title) else {
        return Ok(None);
    };
    match game.store {
        Store::Gog => {
            let url = format!("https://api.gog.com/products/{}?expand=description&locale=en-US", game.id);
            if let Some(product) = get(&client, &url).await? {
                about.details = html::blocks(product["description"]["full"].as_str().unwrap_or_default());
            }
        }
        Store::Epic => {
            let mut others = false;
            for id in steam_ids(&release) {
                let url = format!("https://store.steampowered.com/api/appdetails?appids={id}&l=english");
                let answer = get(&client, &url).await?.unwrap_or_default();
                let page = &answer[id]["data"];
                let Some(name) = text(&page["name"]) else {
                    continue;
                };
                if same_game(&name, &game.title) {
                    about.details = html::blocks(page["about_the_game"].as_str().unwrap_or_default());
                    return Ok(Some(about));
                }
                others = true;
            }
            if others {
                return Ok(None);
            }
        }
    }
    Ok(Some(about))
}

pub fn steam_ids(release: &Value) -> Vec<&str> {
    let releases = release["game"]["releases"].as_array().into_iter().flatten();
    releases
        .filter(|other| other["platform_id"] == "steam")
        .filter_map(|other| other["external_id"].as_str())
        .filter(|id| id.chars().all(|c| c.is_ascii_digit()))
        .take(3)
        .collect()
}

pub fn same_game(a: &str, b: &str) -> bool {
    let plain = |title: &str| title.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let (a, b) = (plain(a), plain(b));
    !a.is_empty() && !b.is_empty() && (a.starts_with(&b) || b.starts_with(&a))
}

pub fn is_about(release: &Value, title: &str) -> bool {
    let titles = [&release["title"], &release["game"]["title"]].into_iter().flat_map(|names| [&names["*"], &names["en-US"]]);
    titles.filter_map(text).any(|name| same_game(&name, title))
}

fn read(release: &Value, title: &str) -> Option<About> {
    if !is_about(release, title) {
        return None;
    }
    let game = &release["game"];
    let list = |key: &str| game[key].as_array().into_iter().flatten();
    let names = |key: &str| list(key).filter_map(|entry| text(&entry["name"]).or(text(&entry["name"]["*"]))).collect::<Vec<_>>();
    let (genres, developers, publishers) = (names("genres"), names("developers"), names("publishers"));
    if genres.is_empty() && developers.is_empty() && publishers.is_empty() {
        return None;
    }
    Some(About {
        summary: text(&game["summary"]["*"]).map(|summary| html::blocks(&summary)).map(|blocks| {
            blocks.into_iter().map(|block| block.text).collect::<Vec<_>>().join(" ")
        }),
        details: Vec::new(),
        genres,
        modes: names("game_modes"),
        developers,
        publishers,
        released: text(&game["first_release_date"]).and_then(|date| Some(date.get(..10)?.to_string())),
        pictures: list("screenshots").filter_map(|picture| read_picture(&picture["url_format"])).take(PICTURES).collect(),
        videos: list("videos")
            .filter(|video| video["provider"] == "youtube")
            .filter_map(|video| Some(Video { id: text(&video["video_id"])?, name: text(&video["name"]) }))
            .filter(|video| is_video(&video.id))
            .take(VIDEOS)
            .collect(),
    })
}

fn read_picture(url: &Value) -> Option<Picture> {
    let url = text(url).filter(|url| url.starts_with("https://"))?.replace("{ext}", "webp");
    let size = |name: &str| url.replace("{formatter}", name);
    Some(Picture { small: size("_product_card_v2_thumbnail_271"), large: size("_1600") })
}

pub fn is_video(id: &str) -> bool {
    id.len() == 11 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn release() -> Value {
        json!({
            "title": { "*": "Watch Dogs 2" },
            "game": {
                "title": { "*": "Watch_Dogs 2" },
                "summary": { "*": "One<br>two" },
                "first_release_date": "2016-11-15T00:00:00+0000",
                "genres": [{ "name": { "*": "Shooter" } }],
                "developers": [{ "name": "Ubisoft" }],
                "publishers": [],
                "game_modes": [{ "name": "Co-operative" }],
                "screenshots": [{ "url_format": "https://i/a{formatter}.{ext}?n=1" }, { "url_format": "http://i/b" }],
                "videos": [{ "provider": "youtube", "video_id": "mJeZJO45_e0", "name": "Trailer" }, { "provider": "youtube", "video_id": "x&y" }],
                "releases": [{ "platform_id": "steam", "external_id": "447040" }, { "platform_id": "steam", "external_id": "1/../2" }, { "platform_id": "psn", "external_id": "7" }]
            }
        })
    }

    #[test]
    fn reads_the_details_of_a_game() {
        let about = read(&release(), "Watch Dogs® 2").unwrap();
        assert_eq!(about.summary.as_deref(), Some("One two"));
        assert_eq!((about.genres[0].as_str(), about.developers[0].as_str(), about.modes[0].as_str()), ("Shooter", "Ubisoft", "Co-operative"));
        assert_eq!(about.released.as_deref(), Some("2016-11-15"));
        assert_eq!(about.pictures.len(), 1);
        assert_eq!(about.pictures[0].large, "https://i/a_1600.webp?n=1");
        assert_eq!(about.videos.len(), 1);
        assert_eq!(steam_ids(&release()), ["447040"]);
    }

    #[test]
    fn refuses_the_details_of_another_game() {
        assert!(read(&release(), "Garden Story").is_none());
        assert!(!same_game("Super Buff HD", "BUFF"));
        assert!(!same_game("™", "BUFF"));
        let mut empty = release();
        empty["game"]["genres"] = json!([]);
        empty["game"]["developers"] = json!([]);
        assert!(read(&empty, "Watch Dogs 2").is_none());
    }

    #[test]
    fn keeps_using_saved_details() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("a.json");
        assert!(!is_fresh(&file));
        std::fs::write(&file, "null").unwrap();
        assert!(is_fresh(&file));
        assert_eq!(serde_json::from_slice::<Option<About>>(b"null").unwrap(), None);
    }
}
