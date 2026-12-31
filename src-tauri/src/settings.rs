use crate::paths::{write_file, Paths};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub install_folder: PathBuf,
    pub parts_at_once: u8,
    pub proton: Option<String>,
    pub overlay: bool,
    pub game_mode: bool,
    pub minimize_while_playing: bool,
    pub keep_running: bool,
    pub start_page: String,
    pub cloud_saves: bool,
    pub back_up_saves: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            install_folder: dirs::home_dir().unwrap_or_default().join("Games"),
            parts_at_once: 16,
            proton: None,
            overlay: false,
            game_mode: false,
            minimize_while_playing: false,
            keep_running: true,
            start_page: "all".into(),
            cloud_saves: true,
            back_up_saves: true,
        }
    }
}

pub fn load(paths: &Paths) -> Settings {
    std::fs::read(paths.settings())
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

pub fn save(paths: &Paths, settings: &Settings) -> Result<(), String> {
    if !settings.install_folder.is_absolute() {
        return Err("Choose a full folder path.".into());
    }
    if !(1..=16).contains(&settings.parts_at_once) {
        return Err("Choose between 1 and 16 parts.".into());
    }
    let data = serde_json::to_vec_pretty(settings).map_err(|e| e.to_string())?;
    write_file(&paths.settings(), &data)
}

#[derive(Serialize)]
pub struct Disk {
    pub free: u64,
    pub total: u64,
}

pub fn disk_space(folder: &Path) -> Option<Disk> {
    let existing = folder.ancestors().find(|p| p.exists())?;
    let stat = nix::sys::statvfs::statvfs(existing).ok()?;
    let block = stat.fragment_size() as u64;
    Some(Disk {
        free: stat.blocks_available() as u64 * block,
        total: stat.blocks() as u64 * block,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_old_files_and_refuses_bad_values() {
        let folder = tempfile::tempdir().unwrap();
        let paths = Paths { data: folder.path().into(), tools: folder.path().into() };
        std::fs::write(paths.settings(), r#"{"install_folder":"/games"}"#).unwrap();
        let mut settings = load(&paths);
        assert_eq!((settings.install_folder.to_str(), settings.parts_at_once), (Some("/games"), 16));
        assert!(settings.keep_running);
        settings.parts_at_once = 4;
        save(&paths, &settings).unwrap();
        assert_eq!(load(&paths).parts_at_once, 4);
        settings.parts_at_once = 0;
        assert!(save(&paths, &settings).is_err());
        settings = Settings { install_folder: "games".into(), ..Settings::default() };
        assert!(save(&paths, &settings).is_err());
    }
}
