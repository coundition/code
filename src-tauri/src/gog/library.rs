use super::{auth, cli};
use crate::library::{self, Game, Installed};
use crate::paths::{write_file, Paths};
use crate::stores::Store;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use tokio::task::JoinSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub folder: String,
    pub size: u64,
    pub version: String,
    pub build: String,
}

pub type Records = HashMap<String, Record>;

#[derive(Deserialize)]
struct Page {
    #[serde(rename = "totalPages")]
    pages: u32,
    products: Vec<Product>,
}

#[derive(Deserialize)]
struct Product {
    id: u64,
    title: String,
    image: Option<String>,
}

const AT_ONCE: usize = 12;
const ABOUT_LENGTH: usize = 600;

pub fn installed(paths: &Paths) -> Records {
    std::fs::read(paths.gog().join("installed.json"))
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

pub fn save_installed(paths: &Paths, records: &Records) -> Result<(), String> {
    let data = serde_json::to_vec(records).map_err(|e| e.to_string())?;
    write_file(&paths.gog().join("installed.json"), &data)
}

pub fn knows(paths: &Paths, id: &str) -> bool {
    installed(paths).contains_key(id) || library::load(paths, Store::Gog).iter().any(|game| game.id == id)
}

pub fn mark_installed(games: &mut [Game], records: &Records) {
    for game in games {
        game.installed = records.get(&game.id).map(|record| Installed {
            folder: record.folder.clone(),
            size: record.size,
            version: record.version.clone(),
            outdated: game.latest_version.as_ref().is_some_and(|latest| *latest != record.build),
        });
    }
}

pub fn set_latest(paths: &Paths, id: &str, build: &str) -> Result<(), String> {
    let mut games = library::load(paths, Store::Gog);
    for game in games.iter_mut().filter(|game| game.id == id) {
        game.latest_version = Some(build.into());
    }
    library::save(paths, Store::Gog, &games)
}

pub fn newest(builds: &Value) -> Option<&Value> {
    let items = builds["items"].as_array()?;
    items.iter().find(|build| build["branch"].is_null()).or(items.first())
}

pub async fn refresh(paths: &Paths) -> Result<(), String> {
    let token = auth::credentials(paths).await?.access_token;
    let client = auth::client()?;
    let products = owned(&client, &token).await?;
    let known: HashMap<String, Game> = library::load(paths, Store::Gog).into_iter().map(|game| (game.id.clone(), game)).collect();
    let records = installed(paths);
    let mut games = Vec::new();
    for group in products.chunks(AT_ONCE) {
        let mut tasks = JoinSet::new();
        for product in group {
            let id = product.id.to_string();
            let old = known.get(&id).cloned();
            let mut game = game(product, old.clone());
            let details = old.is_none_or(|old| old.cover.is_none());
            let update = records.contains_key(&id);
            let client = client.clone();
            tasks.spawn(async move {
                if details {
                    let url = format!("https://gamesdb.gog.com/platforms/gog/external_releases/{id}");
                    if let Some(found) = get(&client, &url).await {
                        describe(&mut game, &found);
                    }
                }
                if update {
                    let url = format!("https://content-system.gog.com/products/{id}/os/windows/builds?generation=2");
                    let builds = get(&client, &url).await.unwrap_or_default();
                    if let Some(build) = newest(&builds).and_then(|build| text(&build["build_id"])) {
                        game.latest_version = Some(build);
                    }
                }
                game
            });
        }
        games.extend(tasks.join_all().await);
    }
    library::save(paths, Store::Gog, &games)
}

async fn owned(client: &reqwest::Client, token: &str) -> Result<Vec<Product>, String> {
    let mut products = Vec::new();
    let (mut page, mut pages) = (1, 1);
    while page <= pages {
        let answer = client
            .get(format!("https://embed.gog.com/account/getFilteredProducts?mediaType=1&page={page}"))
            .bearer_auth(token)
            .send()
            .await
            .and_then(|answer| answer.error_for_status())
            .map_err(|_| cli::UNREACHABLE)?;
        let found: Page = answer.json().await.map_err(|_| "GOG sent a game list that couldn't be read. Try again.")?;
        pages = found.pages;
        products.extend(found.products);
        page += 1;
    }
    Ok(products)
}

async fn get(client: &reqwest::Client, url: &str) -> Option<Value> {
    client.get(url).send().await.ok()?.error_for_status().ok()?.json().await.ok()
}

fn game(product: &Product, old: Option<Game>) -> Game {
    let hero = product.image.as_ref().map(|image| format!("https:{image}_392.jpg"));
    let title = product.title.trim().to_string();
    match old {
        Some(old) => Game { title, ..old },
        None => Game {
            id: product.id.to_string(),
            store: Store::Gog,
            title,
            developer: None,
            description: None,
            cover: None,
            hero,
            needs_launcher: None,
            latest_version: None,
            installed: None,
            played: None,
        },
    }
}

fn describe(game: &mut Game, release: &Value) {
    let found = &release["game"];
    let image = |kind: &str, look: &str| {
        text(&found[kind]["url_format"])
            .filter(|url| url.starts_with("https://"))
            .map(|url| url.replace("{formatter}", look).replace("{ext}", "webp"))
    };
    game.cover = image("vertical_cover", "_glx_vertical_cover");
    game.hero = image("background", "_product_card_v2_mobile_slider_639").or(game.hero.take());
    game.developer = text(&found["developers"][0]["name"]);
    game.description = text(&found["summary"]["*"]).map(|html| plain(&html)).filter(|text| !text.is_empty());
}

fn plain(html: &str) -> String {
    let mut text = String::new();
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => inside = true,
            '>' if inside => {
                inside = false;
                text.push(' ');
            }
            _ if !inside => text.push(c),
            _ => {}
        }
    }
    for (code, sign) in [("&nbsp;", " "), ("&quot;", "\""), ("&#39;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")] {
        text = text.replace(code, sign);
    }
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some((end, _)) = words.char_indices().nth(ABOUT_LENGTH) else {
        return words;
    };
    let cut = &words[..end];
    match cut.rfind(". ") {
        Some(stop) => cut[..=stop].into(),
        None => format!("{}…", cut.trim_end()),
    }
}

pub fn text(value: &Value) -> Option<String> {
    value.as_str().filter(|text| !text.trim().is_empty()).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn product() -> Product {
        serde_json::from_value(json!({ "id": 1207658930, "title": "The Witcher 2 ", "image": "//images.example/a", "slug": "x" })).unwrap()
    }

    #[test]
    fn reads_a_game_and_its_details() {
        let mut found = game(&product(), None);
        assert_eq!((found.id.as_str(), found.title.as_str()), ("1207658930", "The Witcher 2"));
        assert_eq!(found.hero.as_deref(), Some("https://images.example/a_392.jpg"));
        describe(&mut found, &json!({ "game": {
            "vertical_cover": { "url_format": "https://images.example/c{formatter}.{ext}?n=1" },
            "background": null,
            "developers": [{ "name": "CD Projekt RED" }],
            "summary": { "*": "<p>One&nbsp;&amp; two</p>\n<br>three" }
        } }));
        assert_eq!(found.cover.as_deref(), Some("https://images.example/c_glx_vertical_cover.webp?n=1"));
        assert_eq!(found.hero.as_deref(), Some("https://images.example/a_392.jpg"));
        assert_eq!(found.developer.as_deref(), Some("CD Projekt RED"));
        assert_eq!(found.description.as_deref(), Some("One & two three"));
    }

    #[test]
    fn long_texts_end_at_a_sentence() {
        let text = plain(&"Çok güzel bir oyun. ".repeat(60));
        assert!(text.ends_with("oyun.") && text.chars().count() <= ABOUT_LENGTH);
    }

    #[test]
    fn a_different_build_is_an_update_even_with_the_same_version_name() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().into(), tools: folder.path().into() };
        let record = Record { folder: "/g/w2".into(), size: 5, version: "1.0".into(), build: "10".into() };
        let records = Records::from([("1207658930".to_string(), record)]);
        save_installed(&paths, &records).unwrap();
        library::save(&paths, Store::Gog, &[game(&product(), None)]).unwrap();
        let outdated = || library::cached(&paths)[0].installed.as_ref().unwrap().outdated;
        assert!(!outdated());
        set_latest(&paths, "1207658930", "11").unwrap();
        assert!(outdated());
        set_latest(&paths, "1207658930", "10").unwrap();
        assert!(!outdated());
        assert_eq!((Store::of(&paths, "1207658930"), Store::of(&paths, "Catnip")), (Store::Gog, Store::Epic));
    }

    #[test]
    fn picks_the_newest_public_build() {
        let builds = json!({ "items": [{ "build_id": "3", "branch": "beta" }, { "build_id": "2", "branch": null }, { "build_id": "1", "branch": null }] });
        assert_eq!(newest(&builds).unwrap()["build_id"], "2");
        assert!(newest(&json!({ "items": [] })).is_none());
    }
}
