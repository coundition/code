use crate::compat;
use crate::epic::install::{self, Cancel, Downloads, Job, Status};
use crate::epic::{auth, library, play};
use crate::history;
use crate::paths::{check_id, Paths};
use crate::runner::{self, Session, Sessions};
use crate::settings::{self, Settings};
use crate::storage;
use serde::Serialize;
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

type Answer<T> = Result<T, String>;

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
pub fn epic_account(paths: State<Paths>) -> Option<String> {
    auth::account(&paths)
}

#[tauri::command]
pub async fn epic_sign_in(app: AppHandle) -> Answer<()> {
    auth::open_window(&app)
}

#[tauri::command]
pub async fn epic_sign_in_code(app: AppHandle, code: String) {
    auth::finish(&app, code.trim()).await
}

fn xdg_open(target: impl AsRef<std::ffi::OsStr>) -> Answer<()> {
    std::process::Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't run xdg-open: {e}"))
}

#[tauri::command]
pub fn epic_open_browser() -> Answer<()> {
    xdg_open(auth::SIGN_IN)
}

#[tauri::command]
pub fn open_game_folder(paths: State<Paths>, id: String) -> Answer<()> {
    let installed = library::installed(&paths);
    let folder = installed[&id]["install_path"].as_str().map(PathBuf::from);
    match folder.filter(|folder| folder.is_dir()) {
        Some(folder) => xdg_open(folder),
        None => Err("The game folder isn't there any more.".into()),
    }
}

#[tauri::command]
pub fn open_game_log(paths: State<Paths>, id: String) -> Answer<()> {
    check_id(&id)?;
    let log = paths.log("epic", &id);
    if !log.is_file() {
        return Err("There is no log yet. Start the game once to create it.".into());
    }
    xdg_open(log)
}

#[tauri::command]
pub async fn epic_sign_out(paths: State<'_, Paths>) -> Answer<()> {
    auth::sign_out(&paths).await
}

#[tauri::command]
pub fn library_cached(paths: State<Paths>) -> Vec<library::Game> {
    library::cached(&paths)
}

#[tauri::command]
pub async fn library_refresh(paths: State<'_, Paths>) -> Answer<Vec<library::Game>> {
    library::refresh(&paths).await
}

#[tauri::command]
pub async fn install_size(paths: State<'_, Paths>, id: String) -> Answer<library::InstallSize> {
    check_id(&id)?;
    library::install_size(&paths, &id).await
}

#[tauri::command]
pub fn settings_get(paths: State<Paths>) -> Settings {
    settings::load(&paths)
}

#[tauri::command]
pub fn settings_save(paths: State<Paths>, settings: Settings) -> Answer<()> {
    settings::save(&paths, &settings)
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
    let first = app.state::<Downloads>().add(Job { id: id.clone(), folder })?;
    tell(&app, "install://status", &id, Status::Queued);
    if first {
        tauri::async_runtime::spawn(work(app));
    }
    Ok(())
}

async fn work(app: AppHandle) {
    let downloads = app.state::<Downloads>();
    while let Some(job) = downloads.next() {
        install::run(&app.state::<Paths>(), &downloads, &job, |status| {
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
pub async fn uninstall(paths: State<'_, Paths>, sessions: State<'_, Sessions>, id: String) -> Answer<()> {
    check_id(&id)?;
    if sessions.is_active(&id) {
        return Err("Close the game before uninstalling it.".into());
    }
    install::uninstall(&paths, &id).await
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
        let result = match play::prepare(&paths, &id).await {
            Ok(launch) => runner::play(&paths, &sessions, launch, report).await,
            Err(error) => Err(error),
        }
        .and_then(|time| history::add(&paths, &id, time));
        sessions.end(&id);
        report(Session::Stopped { error: result.err() });
    });
    Ok(())
}

#[tauri::command]
pub fn game_stop(sessions: State<Sessions>, id: String) -> Answer<()> {
    sessions.stop(&id)
}
