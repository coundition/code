use crate::paths::{write_file, Paths};
use crate::storage;
use crate::stores::Store;
use crate::{epic, gog, library};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Records = BTreeMap<String, PathBuf>;

#[derive(Debug, PartialEq, Serialize)]
pub struct Leftovers {
    pub place: PathBuf,
    pub size: u64,
}

fn load(paths: &Paths) -> Records {
    std::fs::read(paths.unfinished()).ok().and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default()
}

fn save(paths: &Paths, records: &Records) -> Result<(), String> {
    write_file(&paths.unfinished(), &serde_json::to_vec(records).map_err(|e| e.to_string())?)
}

fn is_empty(folder: &Path) -> bool {
    match std::fs::read_dir(folder) {
        Ok(mut entries) => entries.next().is_none(),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    }
}

pub fn remember(paths: &Paths, id: &str, folder: &Path, started_before: bool) -> Result<(), String> {
    let mut records = load(paths);
    if records.get(id).is_some_and(|known| known == folder) {
        return Ok(());
    }
    let was_there = records.get(id).is_some_and(|known| known.as_os_str().is_empty());
    if is_empty(folder) || (started_before && !was_there) {
        records.insert(id.into(), folder.into());
    } else {
        records.insert(id.into(), PathBuf::new());
    }
    save(paths, &records)
}

pub fn forget(paths: &Paths, id: &str) -> Result<(), String> {
    let mut records = load(paths);
    if records.remove(id).is_none() {
        return Ok(());
    }
    save(paths, &records)
}

fn is_installed(paths: &Paths, store: Store, id: &str) -> bool {
    match store {
        Store::Epic => epic::library::is_installed(paths, id),
        Store::Gog => gog::library::installed(paths).contains_key(id),
    }
}

pub fn find(paths: &Paths, store: Store, id: &str) -> Option<Leftovers> {
    let folder = load(paths).remove(id).filter(|folder| folder.is_dir())?;
    if is_installed(paths, store, id) {
        return None;
    }
    Some(Leftovers { place: folder.parent()?.into(), size: storage::size(&folder) })
}

pub fn already_there(paths: &Paths, store: Store, id: &str, place: &Path) -> Option<Leftovers> {
    if is_installed(paths, store, id) {
        return None;
    }
    let inside: Vec<PathBuf> = match store {
        Store::Epic => vec![place.join(epic::library::folder_name(paths, id)?)],
        Store::Gog => std::fs::read_dir(place).ok()?.flatten().map(|entry| entry.path()).collect(),
    };
    let is_game = |folder: &PathBuf| match store {
        Store::Epic => folder.file_name() == inside[0].file_name() && folder.is_dir() && !is_empty(folder),
        Store::Gog => folder.join(gog::install::info_file(id)).is_file(),
    };
    let folder = std::iter::once(&place.to_path_buf()).chain(&inside).find(|folder| is_game(folder))?.clone();
    Some(Leftovers { place: folder.parent()?.into(), size: storage::size(&folder) })
}

fn has_program(folder: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return false;
    };
    let (folders, files): (Vec<_>, Vec<_>) = entries.flatten().map(|entry| entry.path()).partition(|path| path.is_dir() && !path.is_symlink());
    let is_program = |path: &PathBuf| path.extension().is_some_and(|kind| kind.eq_ignore_ascii_case("exe"));
    files.iter().any(is_program) || folders.iter().any(|folder| has_program(folder))
}

pub fn on_disk(paths: &Paths, place: &Path) -> Vec<String> {
    let inside: Vec<PathBuf> = std::fs::read_dir(place).map(|entries| entries.flatten().map(|entry| entry.path()).collect()).unwrap_or_default();
    let is_there = |game: &library::Game| match game.store {
        Store::Epic => epic::library::folder_name(paths, &game.id).is_some_and(|name| has_program(&place.join(name))),
        Store::Gog => inside.iter().any(|folder| folder.join(gog::install::info_file(&game.id)).is_file()),
    };
    library::cached(paths).into_iter().filter(|game| game.installed.is_none() && is_there(game)).map(|game| game.id).collect()
}

pub async fn delete(paths: &Paths, store: Store, id: &str) -> Result<(), String> {
    if is_installed(paths, store, id) {
        return Err("The download had already finished. Uninstall the game to delete its files.".into());
    }
    let folder = load(paths).remove(id).filter(|folder| folder.is_absolute()).ok_or("Coundition didn't make this game's folder, so nothing was deleted.")?;
    let used = library::cached(paths).into_iter().filter_map(|game| game.installed).any(|installed| {
        let other = Path::new(&installed.folder);
        other.starts_with(&folder) || folder.starts_with(other)
    });
    if used {
        return Err(format!("Another game is installed in {}, so nothing was deleted.", folder.display()));
    }
    if folder.exists() {
        tokio::fs::remove_dir_all(&folder).await.map_err(|e| format!("Couldn't delete {}: {e}", folder.display()))?;
    }
    let _ = std::fs::remove_file(match store {
        Store::Epic => epic::install::resume_file(paths, id),
        Store::Gog => gog::install::manifest(paths, id),
    });
    forget(paths, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fake() -> (tempfile::TempDir, Paths, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths { data: root.path().join("data"), tools: root.path().into() };
        let folder = root.path().join("Games/Celeste");
        (root, paths, folder)
    }

    #[tokio::test]
    async fn deletes_only_the_folder_of_the_download() {
        let (root, paths, folder) = fake();
        let other = root.path().join("Games/Other/save");
        write_file(&other, b"1").unwrap();
        remember(&paths, "a", &folder, false).unwrap();
        write_file(&folder.join("data/file"), b"12345").unwrap();
        write_file(&epic::install::resume_file(&paths, "a"), b"1:data/file").unwrap();
        let found = find(&paths, Store::Epic, "a").unwrap();
        assert!(found.place == root.path().join("Games") && found.size >= 5);
        delete(&paths, Store::Epic, "a").await.unwrap();
        assert!(!folder.exists() && other.exists() && !epic::install::resume_file(&paths, "a").exists());
        assert_eq!(find(&paths, Store::Epic, "a"), None);
        assert!(delete(&paths, Store::Epic, "a").await.is_err());
    }

    #[tokio::test]
    async fn never_deletes_a_folder_that_was_there_before() {
        let (_root, paths, folder) = fake();
        write_file(&folder.join("holiday.jpg"), b"1").unwrap();
        remember(&paths, "a", &folder, false).unwrap();
        assert_eq!(find(&paths, Store::Epic, "a"), None);
        assert!(delete(&paths, Store::Epic, "a").await.is_err());
        remember(&paths, "a", &folder, true).unwrap();
        assert_eq!(find(&paths, Store::Epic, "a"), None);
        assert!(delete(&paths, Store::Epic, "a").await.is_err());
        assert!(folder.join("holiday.jpg").exists());
        remember(&paths, "b", &folder, true).unwrap();
        assert!(find(&paths, Store::Epic, "b").is_some());
    }

    #[test]
    fn finds_a_game_that_is_on_the_disk() {
        let (root, paths, folder) = fake();
        let games = root.path().join("Games");
        let name = json!({ "metadata": { "customAttributes": { "FolderName": { "value": "Celeste" } } } }).to_string();
        write_file(&paths.epic().join("metadata/a.json"), name.as_bytes()).unwrap();
        let epic = |place: &Path| already_there(&paths, Store::Epic, "a", place).map(|found| found.place);
        assert_eq!(epic(&games), None);
        write_file(&folder.join("game.exe"), b"1").unwrap();
        assert_eq!(epic(&games), Some(games.clone()));
        assert_eq!(epic(&folder), Some(games.clone()));
        let gog = |place: &Path| already_there(&paths, Store::Gog, "7", place).map(|found| found.place);
        assert_eq!(gog(&games), None);
        write_file(&games.join("Any Name").join(gog::install::info_file("7")), b"{}").unwrap();
        assert_eq!(gog(&games), Some(games.clone()));
        assert_eq!(gog(&games.join("Any Name")), Some(games));
        write_file(&paths.epic().join("installed.json"), b"{\"a\":{}}").unwrap();
        assert_eq!(epic(&folder), None);
    }

    #[test]
    fn lists_only_games_with_a_program() {
        let (root, paths, folder) = fake();
        let games = root.path().join("Games");
        let game = |id: &str, store: &str| json!({ "id": id, "store": store, "title": id });
        write_file(&paths.cache("epic-library.json"), json!([game("a", "epic")]).to_string().as_bytes()).unwrap();
        write_file(&paths.cache("gog-library.json"), json!([game("7", "gog")]).to_string().as_bytes()).unwrap();
        let name = json!({ "metadata": { "customAttributes": { "FolderName": { "value": "Celeste" } } } }).to_string();
        write_file(&paths.epic().join("metadata/a.json"), name.as_bytes()).unwrap();
        write_file(&folder.join("Saves/one.sav"), b"1").unwrap();
        assert!(on_disk(&paths, &games).is_empty());
        write_file(&folder.join("bin/Game.EXE"), b"1").unwrap();
        write_file(&games.join("Other").join(gog::install::info_file("7")), b"{}").unwrap();
        assert_eq!(on_disk(&paths, &games), ["a", "7"]);
    }

    #[tokio::test]
    async fn never_deletes_an_installed_game() {
        let (_root, paths, folder) = fake();
        remember(&paths, "a", &folder, false).unwrap();
        write_file(&folder.join("game.exe"), b"1").unwrap();
        let installed = |id: &str| json!({ id: { "install_path": folder, "version": "1", "install_size": 1 } }).to_string();
        let game = json!([{ "id": "b", "store": "epic", "title": "B" }]).to_string();
        write_file(&paths.cache("epic-library.json"), game.as_bytes()).unwrap();
        for id in ["a", "b"] {
            write_file(&paths.epic().join("installed.json"), installed(id).as_bytes()).unwrap();
            assert!(delete(&paths, Store::Epic, "a").await.is_err(), "{id}");
            assert!(folder.join("game.exe").exists());
        }
    }
}
