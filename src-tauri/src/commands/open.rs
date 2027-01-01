use super::Answer;
use crate::about;
use crate::addresses::{self, PROJECT};
use crate::library;
use crate::paths::{check_id, Paths};
use crate::stores::Store;
use crate::system;
use serde::Deserialize;
use std::path::PathBuf;
use tauri::State;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectPage {
    Home,
    Issue,
    Changelog,
}

pub fn xdg_open(target: impl AsRef<std::ffi::OsStr>) -> Answer<()> {
    system::command("xdg-open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't run xdg-open: {e}"))
}

#[tauri::command]
pub fn open_game_folder(paths: State<Paths>, id: String) -> Answer<()> {
    let game = library::cached(&paths).into_iter().find(|game| game.id == id);
    let folder = game.and_then(|game| game.installed).map(|installed| PathBuf::from(installed.folder));
    match folder.filter(|folder| folder.is_dir()) {
        Some(folder) => xdg_open(folder),
        None => Err("The game folder isn't there any more.".into()),
    }
}

#[tauri::command]
pub fn open_game_log(paths: State<Paths>, id: String) -> Answer<()> {
    check_id(&id)?;
    let log = paths.log(Store::of(&paths, &id).id(), &id);
    if !log.is_file() {
        return Err("There is no log yet. Start the game once to create it.".into());
    }
    xdg_open(log)
}

#[tauri::command]
pub fn open_game_prefix(paths: State<Paths>, id: String) -> Answer<()> {
    check_id(&id)?;
    let prefix = paths.prefix(Store::of(&paths, &id).id(), &id);
    if !prefix.is_dir() {
        return Err("There is no Proton folder yet. Start the game once to create it.".into());
    }
    xdg_open(prefix)
}

#[tauri::command]
pub fn open_video(id: String) -> Answer<()> {
    if !about::is_video(&id) {
        return Err("This video can't be opened.".into());
    }
    xdg_open(format!("https://www.youtube.com/watch?v={id}"))
}

#[tauri::command]
pub fn open_reports(steam_id: u32) -> Answer<()> {
    xdg_open(format!("https://www.protondb.com/app/{steam_id}"))
}

#[tauri::command]
pub fn open_project_page(page: ProjectPage) -> Answer<()> {
    xdg_open(match page {
        ProjectPage::Home => PROJECT.into(),
        ProjectPage::Issue => format!("{PROJECT}/issues/new?template=bug.yml"),
        ProjectPage::Changelog => addresses::site(concat!("changelog#", env!("CARGO_PKG_VERSION"))),
    })
}

#[tauri::command]
pub fn open_data_folder(paths: State<Paths>) -> Answer<()> {
    xdg_open(&paths.data)
}
