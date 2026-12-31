use super::{tell, updates, Answer, Update};
use crate::dlc::{self, Dlc};
use crate::downloads::{self, Cancel, Downloads, Job, Status, Work};
use crate::epic;
use crate::gog;
use crate::leftovers::{self, Leftovers};
use crate::library;
use crate::paths::{check_id, Paths};
use crate::runner::Sessions;
use crate::settings;
use crate::shortcuts::Shortcuts;
use crate::stores::Store;
use std::collections::BTreeMap;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn active_downloads(downloads: State<Downloads>) -> Vec<Update<Status>> {
    updates(downloads.active())
}

#[tauri::command]
pub fn install_start(app: AppHandle, id: String, folder: PathBuf, work: Work) -> Answer<()> {
    check_id(&id)?;
    if let Work::Dlc { add, remove } = &work {
        add.iter().chain(remove).try_for_each(|dlc| check_id(dlc))?;
    }
    if !folder.is_absolute() {
        return Err("Choose a full folder path.".into());
    }
    if app.state::<Sessions>().is_active(&id) {
        return Err("Close the game before updating it.".into());
    }
    let store = Store::of(&app.state::<Paths>(), &id);
    let first = app.state::<Downloads>().add(Job { store, id: id.clone(), folder, work })?;
    tell(&app, "install://status", &id, Status::Queued);
    if first {
        tauri::async_runtime::spawn(run_all(app));
    }
    Ok(())
}

async fn run_all(app: AppHandle) {
    let list = app.state::<Downloads>();
    while let Some(job) = list.next() {
        downloads::run(&app.state::<Paths>(), &list, &job, |status| {
            tell(&app, "install://status", &job.id, status)
        })
        .await;
    }
}

#[tauri::command]
pub async fn install_cancel(app: AppHandle, id: String, delete: bool) -> Answer<()> {
    check_id(&id)?;
    let removed = match app.state::<Downloads>().cancel(&id, delete) {
        Cancel::Stopping => return Ok(()),
        Cancel::Removed => true,
        Cancel::Unknown => false,
    };
    if delete {
        let paths = app.state::<Paths>();
        leftovers::delete(&paths, Store::of(&paths, &id), &id).await?;
    }
    if removed || delete {
        tell(&app, "install://status", &id, Status::Cancelled);
    }
    Ok(())
}

#[tauri::command]
pub async fn install_leftovers(paths: State<'_, Paths>, id: String) -> Answer<Option<Leftovers>> {
    check_id(&id)?;
    Ok(leftovers::find(&paths, Store::of(&paths, &id), &id))
}

#[tauri::command]
pub async fn install_already_there(paths: State<'_, Paths>, id: String, folder: PathBuf) -> Answer<Option<Leftovers>> {
    check_id(&id)?;
    Ok(leftovers::already_there(&paths, Store::of(&paths, &id), &id, &folder))
}

#[tauri::command]
pub async fn dlc_known(paths: State<'_, Paths>) -> Answer<BTreeMap<String, Vec<Dlc>>> {
    Ok(dlc::known(&paths))
}

#[tauri::command]
pub async fn dlc_refresh(paths: State<'_, Paths>, id: String) -> Answer<Vec<Dlc>> {
    check_id(&id)?;
    dlc::refresh(&paths, &id).await
}

#[tauri::command]
pub async fn games_on_disk(paths: State<'_, Paths>) -> Answer<Vec<String>> {
    Ok(leftovers::on_disk(&paths, &settings::load(&paths).install_folder))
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
