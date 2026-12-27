use crate::paths::{write_file, Paths};
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize)]
struct Entry {
    umu_id: Option<String>,
    codename: Option<String>,
}

pub async fn umu_id(paths: &Paths, store: &str, id: &str) -> String {
    let cache = paths.cache(&format!("umu-{store}.json"));
    if let Ok(data) = fetch(store).await {
        let _ = write_file(&cache, &data);
    }
    std::fs::read(cache)
        .ok()
        .and_then(|data| find(&data, id))
        .unwrap_or_else(|| "umu-default".into())
}

async fn fetch(store: &str) -> Result<Vec<u8>, reqwest::Error> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(5)).build()?;
    let url = format!("https://umu.openwinecomponents.org/umu_api.php?store={store}");
    let data = client.get(url).send().await?.error_for_status()?.bytes().await?;
    Ok(data.to_vec())
}

fn find(data: &[u8], id: &str) -> Option<String> {
    let entries: Vec<Entry> = serde_json::from_slice(data).ok()?;
    entries
        .into_iter()
        .find(|entry| entry.codename.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(id)))
        .and_then(|entry| entry.umu_id)
}

#[cfg(test)]
mod tests {
    use super::find;

    #[test]
    fn finds_the_fix_for_a_game() {
        let data = br#"[{"umu_id":"umu-397540","codename":"Catnip"},{"umu_id":null,"codename":null}]"#;
        assert_eq!(find(data, "catnip").as_deref(), Some("umu-397540"));
        assert!(find(data, "other").is_none());
    }
}
