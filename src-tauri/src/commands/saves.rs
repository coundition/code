use super::{tell, Answer};
use crate::library;
use crate::network;
use crate::paths::{check_id, Paths};
use crate::personal;
use crate::runner::{Session, Sessions};
use crate::saves::backups::{self, Backup, Kind};
use crate::saves::sync::{Conflict, Keep, Saves};
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Notice {
    Conflict { times: Conflict, play: bool },
    Problem { text: String },
}

fn saves_of<'a>(paths: &'a Paths, id: &'a str) -> Answer<Saves<'a>> {
    let game = library::cached(paths).into_iter().find(|game| game.id == id).ok_or("This game isn't in your library.")?;
    let install = game.installed.map(|installed| PathBuf::from(installed.folder)).unwrap_or_default();
    Ok(Saves::of(paths, backups::root()?, game.store, id, game.title, install))
}

fn warn(app: &AppHandle, id: &str, what: &str, error: String) {
    if !error.starts_with("Couldn't reach") {
        tell(app, "game://saves", id, Notice::Problem { text: format!("{what} {error}") });
    }
}

async fn sync(app: &AppHandle, id: &str, play: bool, report: &impl Fn(Session)) -> bool {
    let paths = app.state::<Paths>();
    if !personal::for_game(&paths, id).0.cloud_saves {
        return true;
    }
    report(Session::Syncing);
    if !network::is_online().await {
        return true;
    }
    let result = match saves_of(&paths, id) {
        Ok(saves) => saves.sync().await,
        Err(error) => Err(error),
    };
    match result {
        Ok(None) => true,
        Ok(Some(times)) => {
            tell(app, "game://saves", id, Notice::Conflict { times, play });
            false
        }
        Err(error) => {
            warn(app, id, "Cloud saves didn't sync.", error);
            true
        }
    }
}

pub async fn before_playing(app: &AppHandle, id: &str, report: &impl Fn(Session)) -> bool {
    let ready = sync(app, id, true, report).await;
    if ready {
        report(Session::Starting);
    }
    ready
}

pub async fn after_playing(app: &AppHandle, id: &str, report: &impl Fn(Session)) {
    let paths = app.state::<Paths>();
    let settled = sync(app, id, false, report).await;
    if personal::for_game(&paths, id).0.back_up_saves {
        report(Session::Syncing);
        let made = saves_of(&paths, id).and_then(|saves| saves.owner.after_playing(&saves.known()));
        if let Err(error) = made {
            warn(app, id, "The saves weren't backed up.", error);
        }
    }
    if !settled {
        crate::background::show(app);
    }
}

async fn alone<T>(app: &AppHandle, id: &str, work: impl std::future::Future<Output = Answer<T>>) -> Answer<T> {
    let sessions = app.state::<Sessions>();
    sessions.begin(id).map_err(|_| "Close the game first.")?;
    sessions.set(id, Session::Syncing);
    tell(app, "game://session", id, Session::Syncing);
    let result = work.await;
    sessions.end(id);
    tell(app, "game://session", id, Session::Stopped { error: None });
    result
}

#[tauri::command]
pub async fn saves_backups(paths: State<'_, Paths>, id: String) -> Answer<Vec<Backup>> {
    check_id(&id)?;
    Ok(saves_of(&paths, &id)?.owner.list())
}

#[tauri::command]
pub async fn saves_back_up(app: AppHandle, id: String) -> Answer<bool> {
    check_id(&id)?;
    let paths = app.state::<Paths>();
    let saves = saves_of(&paths, &id)?;
    alone(&app, &id, async { saves.owner.make(&saves.known(), Kind::Manual) }).await
}

#[tauri::command]
pub async fn saves_restore(app: AppHandle, id: String, name: String) -> Answer<()> {
    check_id(&id)?;
    let paths = app.state::<Paths>();
    let saves = saves_of(&paths, &id)?;
    alone(&app, &id, async { saves.owner.restore(&name, &saves.known()) }).await
}

#[tauri::command]
pub async fn saves_settle(app: AppHandle, id: String, keep: Keep) -> Answer<()> {
    check_id(&id)?;
    let paths = app.state::<Paths>();
    let saves = saves_of(&paths, &id)?;
    alone(&app, &id, saves.settle(keep)).await
}

#[tauri::command]
pub async fn saves_open(paths: State<'_, Paths>, id: String) -> Answer<()> {
    check_id(&id)?;
    let folder = saves_of(&paths, &id)?.owner.folder();
    if !folder.is_dir() {
        return Err("There are no backups yet.".into());
    }
    super::open::xdg_open(folder)
}
