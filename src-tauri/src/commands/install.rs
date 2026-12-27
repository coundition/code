use super::{tell, updates, Answer, Update};
use crate::downloads::{self, Cancel, Downloads, Job, Status};
use crate::epic;
use crate::gog;
use crate::library;
use crate::paths::{check_id, Paths};
use crate::runner::Sessions;
use crate::shortcuts::Shortcuts;
use crate::stores::Store;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn active_downloads(downloads: State<Downloads>) -> Vec<Update<Status>> {
    updates(downloads.active())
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
pub async fn set_shortcut(paths: State<'_, Paths>, id: String, wanted: bool) -> Answer<()> {
    let shortcuts = Shortcuts::find().ok_or("Couldn't find your app menu folder.")?;
    let game = library::cached(&paths).into_iter().find(|game| game.id == id && game.installed.is_some()).ok_or("This game isn't installed.")?;
    if wanted {
        return shortcuts.add(&paths, &game);
    }
    shortcuts.remove(&paths, game.store, &id);
    Ok(())
}
