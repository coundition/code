use super::saves::{after_playing, before_playing};
use super::{tell, updates, Answer, Update};
use crate::background;
use crate::epic;
use crate::gog;
use crate::history;
use crate::launch::Wanted;
use crate::paths::{check_id, Paths};
use crate::runner::{self, Session, Sessions};
use crate::shortcuts;
use crate::stores::Store;
use std::time::Duration;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn active_games(sessions: State<Sessions>) -> Vec<Update<Session>> {
    updates(sessions.active())
}

#[tauri::command]
pub fn game_play(app: AppHandle, id: String) -> Answer<()> {
    start(app, id, true)
}

#[tauri::command]
pub fn rockstar_launcher(app: AppHandle, id: String) -> Answer<()> {
    start(app, id, false)
}

fn start(app: AppHandle, id: String, game: bool) -> Answer<()> {
    check_id(&id)?;
    app.state::<Sessions>().begin(&id)?;
    tauri::async_runtime::spawn(async move {
        let (paths, sessions) = (app.state::<Paths>(), app.state::<Sessions>());
        let report = |session: Session| {
            if game && session == Session::Running {
                let _ = history::add(&paths, &id, Duration::ZERO);
            }
            if session == Session::Preparing {
                let (app, id) = (app.clone(), id.clone());
                tauri::async_runtime::spawn_blocking(move || shortcuts::name_window(&app.state::<Paths>(), &id));
            }
            sessions.set(&id, session.clone());
            tell(&app, "game://session", &id, session)
        };
        report(Session::Starting);
        if game && !before_playing(&app, &id, &report).await {
            sessions.end(&id);
            background::show(&app);
            return report(Session::Stopped { error: None });
        }
        let launch = match Store::of(&paths, &id) {
            Store::Epic if !game => epic::play::rockstar_launcher(&paths, &id),
            Store::Epic => epic::play::prepare(&paths, &id).await,
            Store::Gog => gog::play::prepare(&paths, &id),
        };
        let result = match launch {
            Ok(launch) => runner::play(&paths, &sessions, launch, report).await,
            Err(error) => Err(error),
        }
        .and_then(|time| if !game || time.is_zero() { Ok(()) } else { history::add(&paths, &id, time) });
        if game {
            after_playing(&app, &id, &report).await;
        }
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
pub fn wanted_game(wanted: State<Wanted>) -> Option<String> {
    wanted.take()
}
