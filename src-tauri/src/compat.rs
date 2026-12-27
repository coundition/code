use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
pub struct PlayTools {
    pub protons: Vec<String>,
    pub overlay: bool,
    pub game_mode: bool,
}

pub fn found() -> PlayTools {
    PlayTools { protons: protons(), overlay: has("mangohud"), game_mode: has("gamemoded") }
}

fn has(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|folder| folder.join(program).is_file()))
}

pub fn has_proton(name: &str) -> bool {
    protons().iter().any(|found| found == name)
}

fn folder() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("Steam/compatibilitytools.d"))
}

fn protons() -> Vec<String> {
    let entries = folder().and_then(|folder| std::fs::read_dir(folder).ok());
    let mut names: Vec<String> = entries
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().join("proton").is_file() && entry.path().join("toolmanifest.vdf").is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}
