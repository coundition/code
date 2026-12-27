use crate::paths::{write_file, Paths};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Played {
    pub last: u64,
    pub seconds: u64,
}

pub fn load(paths: &Paths) -> HashMap<String, Played> {
    std::fs::read(paths.history())
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

pub fn add(paths: &Paths, id: &str, time: Duration) -> Result<(), String> {
    let mut history = load(paths);
    let played = history.entry(id.into()).or_default();
    played.last = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    played.seconds += time.as_secs();
    let data = serde_json::to_vec(&history).map_err(|e| e.to_string())?;
    write_file(&paths.history(), &data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_up_play_time() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().into(), tools: folder.path().into() };
        add(&paths, "a", Duration::ZERO).unwrap();
        add(&paths, "a", Duration::from_secs(90)).unwrap();
        add(&paths, "a", Duration::from_secs(30)).unwrap();
        let history = load(&paths);
        assert_eq!(history["a"].seconds, 120);
        assert!(history["a"].last > 0);
    }
}
