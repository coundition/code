use crate::about::{self, About};
use crate::background::{self, TrayGame};
use crate::compat;
use crate::downloads::{self, Cancel, Downloads, Job, Status};
use crate::history;
use crate::launch::Wanted;
use crate::library::{self, Game, InstallSize};
use crate::paths::{check_id, Paths};
use crate::runner::{self, Session, Sessions};
use crate::settings::{self, Settings};
use crate::shortcuts::Shortcuts;
use crate::sign_in;
use crate::storage;
use crate::stores::Store;
use crate::system;
use crate::videos::Videos;
use crate::{epic, gog, network};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

type Answer<T> = Result<T, String>;

const PROJECT: &str = "https://github.com/coundition/code";

#[derive(Clone, Serialize)]
pub struct Update<T> {
    id: String,
    #[serde(flatten)]
    status: T,
}

fn tell<T: Serialize + Clone>(app: &AppHandle, event: &str, id: &str, status: T) {
    let _ = app.emit(event, Update { id: id.into(), status });
}

#[tauri::command]
pub fn accounts(paths: State<Paths>) -> HashMap<Store, String> {
    Store::ALL.into_iter().filter_map(|store| Some((store, store.account(&paths)?))).collect()
}

#[tauri::command]
pub async fn sign_in(app: AppHandle, store: Store) -> Answer<()> {
    sign_in::open_window(&app, store)
}

#[tauri::command]
pub async fn sign_in_code(app: AppHandle, store: Store, code: String) {
    sign_in::finish(&app, store, code.trim()).await
}

fn xdg_open(target: impl AsRef<std::ffi::OsStr>) -> Answer<()> {
    std::process::Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't run xdg-open: {e}"))
}

#[tauri::command]
pub fn sign_in_browser(store: Store) -> Answer<()> {
    xdg_open(sign_in::page(store).address)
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
pub fn open_project_page(new_issue: bool) -> Answer<()> {
    xdg_open(if new_issue { format!("{PROJECT}/issues/new?template=bug.yml") } else { PROJECT.into() })
}

#[tauri::command]
pub fn system_details() -> String {
    system::details()
}

#[tauri::command]
pub async fn video_page(videos: State<'_, Videos>, id: String) -> Answer<String> {
    videos.page(&id).await
}

#[tauri::command]
pub async fn is_online() -> bool {
    network::is_online().await
}

#[tauri::command]
pub async fn game_about(paths: State<'_, Paths>, id: String) -> Answer<Option<About>> {
    check_id(&id)?;
    match library::cached(&paths).into_iter().find(|game| game.id == id) {
        Some(game) => about::load(&paths, &game).await,
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn sign_out(paths: State<'_, Paths>, store: Store) -> Answer<()> {
    match store {
        Store::Epic => epic::auth::sign_out(&paths).await,
        Store::Gog => gog::auth::sign_out(&paths),
    }
}

#[tauri::command]
pub fn library_cached(paths: State<Paths>) -> Vec<Game> {
    library::cached(&paths)
}

#[tauri::command]
pub async fn library_refresh(paths: State<'_, Paths>, store: Store) -> Answer<()> {
    library::refresh(&paths, store).await
}

#[tauri::command]
pub async fn install_size(paths: State<'_, Paths>, id: String) -> Answer<InstallSize> {
    check_id(&id)?;
    match Store::of(&paths, &id) {
        Store::Epic => epic::library::install_size(&paths, &id).await,
        Store::Gog => gog::install::install_size(&paths, &id).await,
    }
}

#[tauri::command]
pub fn settings_get(paths: State<Paths>) -> Settings {
    settings::load(&paths)
}

#[tauri::command]
pub fn settings_save(app: AppHandle, paths: State<Paths>, settings: Settings) -> Answer<()> {
    settings::save(&paths, &settings)?;
    background::show_tray(&app, settings.keep_running);
    Ok(())
}

#[tauri::command]
pub fn play_tools() -> compat::PlayTools {
    compat::found()
}

#[tauri::command]
pub async fn storage_usage(paths: State<'_, Paths>) -> Answer<storage::Usage> {
    Ok(storage::usage(&paths))
}

#[tauri::command]
pub fn delete_logs(paths: State<Paths>) -> Answer<()> {
    storage::delete_logs(&paths)
}

fn updates<T>(list: Vec<(String, T)>) -> Vec<Update<T>> {
    list.into_iter().map(|(id, status)| Update { id, status }).collect()
}

#[tauri::command]
pub fn active_downloads(downloads: State<Downloads>) -> Vec<Update<Status>> {
    updates(downloads.active())
}

#[tauri::command]
pub fn active_games(sessions: State<Sessions>) -> Vec<Update<Session>> {
    updates(sessions.active())
}

#[tauri::command]
pub fn open_data_folder(paths: State<Paths>) -> Answer<()> {
    xdg_open(&paths.data)
}

#[tauri::command]
pub fn disk_space(folder: PathBuf) -> Option<settings::Disk> {
    settings::disk_space(&folder)
}

#[tauri::command]
pub fn install_start(app: AppHandle, id: String, folder: PathBuf) -> Answer<()> {
    check_id(&id)?;
    if !folder.is_absolute() {
        return Err("Choose a full folder path.".into());
    }
    if app.state::<Sessions>().is_active(&id) {
        return Err("Close the game before updating it.".into());
    }
    let store = Store::of(&app.state::<Paths>(), &id);
    let first = app.state::<Downloads>().add(Job { store, id: id.clone(), folder })?;
    tell(&app, "install://status", &id, Status::Queued);
    if first {
        tauri::async_runtime::spawn(work(app));
    }
    Ok(())
}

async fn work(app: AppHandle) {
    let list = app.state::<Downloads>();
    while let Some(job) = list.next() {
        downloads::run(&app.state::<Paths>(), &list, &job, |status| {
            tell(&app, "install://status", &job.id, status)
        })
        .await;
    }
}

#[tauri::command]
pub fn install_cancel(app: AppHandle, id: String) {
    if let Cancel::Removed = app.state::<Downloads>().cancel(&id) {
        tell(&app, "install://status", &id, Status::Cancelled);
    }
}

#[tauri::command]
pub async fn uninstall(paths: State<'_, Paths>, sessions: State<'_, Sessions>, downloads: State<'_, Downloads>, id: String) -> Answer<()> {
    check_id(&id)?;
    if downloads.active().iter().any(|(active, _)| *active == id) {
        return Err("Stop the download before uninstalling the game.".into());
    }
    if sessions.is_active(&id) {
        return Err("Close the game before uninstalling it.".into());
    }
    let store = Store::of(&paths, &id);
    match store {
        Store::Epic => epic::install::uninstall(&paths, &id).await?,
        Store::Gog => gog::install::uninstall(&paths, &id).await?,
    }
    if let Some(shortcuts) = Shortcuts::find() {
        shortcuts.remove(&paths, store, &id);
    }
    Ok(())
}

#[tauri::command]
pub fn game_play(app: AppHandle, id: String) -> Answer<()> {
    check_id(&id)?;
    app.state::<Sessions>().begin(&id)?;
    tauri::async_runtime::spawn(async move {
        let (paths, sessions) = (app.state::<Paths>(), app.state::<Sessions>());
        let report = |session: Session| {
            if session == Session::Running {
                let _ = history::add(&paths, &id, Duration::ZERO);
            }
            sessions.set(&id, session.clone());
            tell(&app, "game://session", &id, session)
        };
        report(Session::Starting);
        let launch = match Store::of(&paths, &id) {
            Store::Epic => epic::play::prepare(&paths, &id).await,
            Store::Gog => gog::play::prepare(&paths, &id),
        };
        let result = match launch {
            Ok(launch) => runner::play(&paths, &sessions, launch, report).await,
            Err(error) => Err(error),
        }
        .and_then(|time| if time.is_zero() { Ok(()) } else { history::add(&paths, &id, time) });
        sessions.end(&id);
        if result.is_err() {
            background::show(&app);
        }
        report(Session::Stopped { error: result.err() });
        background::game_ended(&app);
    });
    Ok(())
}

#[tauri::command]
pub fn game_stop(sessions: State<Sessions>, id: String) -> Answer<()> {
    sessions.stop(&id)
}

#[tauri::command]
pub fn quit(app: AppHandle, stop_downloads: bool) {
    background::quit(&app, stop_downloads);
}

#[tauri::command]
pub fn set_tray_games(app: AppHandle, games: Option<Vec<TrayGame>>) -> Answer<()> {
    background::set_tray_games(&app, games).map_err(|e| format!("Couldn't update the tray menu: {e}"))
}

#[tauri::command]
pub fn wanted_game(wanted: State<Wanted>) -> Option<String> {
    wanted.take()
}

#[tauri::command]
pub async fn set_shortcut(paths: State<'_, Paths>, id: String, wanted: bool) -> Answer<()> {
    let shortcuts = Shortcuts::find().ok_or("Couldn't find your app menu folder.")?;
    let game = library::cached(&paths).into_iter().find(|game| game.id == id && game.installed.is_some()).ok_or("This game isn't installed.")?;
    if wanted {
        return shortcuts.add(&paths, &game);
    }
    shortcuts.remove(&paths, game.store, &id);
    Ok(())
}
