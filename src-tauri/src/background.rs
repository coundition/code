use crate::downloads::Downloads;
use crate::paths::Paths;
use crate::runner::Sessions;
use crate::settings;
use serde::{Deserialize, Serialize};
use tauri::menu::{Menu, MenuBuilder, MenuEvent, MenuItemBuilder};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

const TRAY: &str = "coundition";

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Obstacle {
    Game,
    Download,
}

#[derive(Deserialize)]
pub struct TrayGame {
    id: String,
    label: String,
    enabled: bool,
}

fn obstacle(playing: bool, downloading: bool, stop_downloads: bool) -> Option<Obstacle> {
    if playing {
        Some(Obstacle::Game)
    } else if downloading && !stop_downloads {
        Some(Obstacle::Download)
    } else {
        None
    }
}

fn menu(app: &AppHandle, games: Option<Vec<TrayGame>>) -> tauri::Result<Menu<Wry>> {
    let mut menu = MenuBuilder::new(app);
    match games {
        Some(games) => {
            for game in &games {
                let label = game.label.replace('&', "&&");
                menu = menu.item(&MenuItemBuilder::with_id(format!("game:{}", game.id), label).enabled(game.enabled).build(app)?);
            }
            if !games.is_empty() {
                menu = menu.separator();
            }
            menu = menu.text("page:all", "Library").text("page:downloads", "Downloads").text("page:settings", "Settings");
        }
        None => menu = menu.text("show", "Show Coundition"),
    }
    menu.separator().text("quit", "Quit Coundition").build()
}

pub fn set_tray_games(app: &AppHandle, games: Option<Vec<TrayGame>>) -> tauri::Result<()> {
    match app.tray_by_id(TRAY) {
        Some(tray) => tray.set_menu(Some(menu(app, games)?)),
        None => Ok(()),
    }
}

pub fn add_tray(app: &AppHandle) -> tauri::Result<()> {
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .title("Coundition")
        .menu(&menu(app, None)?)
        .on_menu_event(|app, event: MenuEvent| match event.id().as_ref() {
            "show" => show(app),
            "quit" => quit(app, false),
            item => {
                if item.starts_with("page:") {
                    show(app);
                }
                let _ = app.emit("app://tray", item);
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, .. } = event {
                show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    show_tray(app, settings::load(&app.state::<Paths>()).keep_running);
    Ok(())
}

pub fn show_tray(app: &AppHandle, visible: bool) {
    if let Some(tray) = app.tray_by_id(TRAY) {
        let _ = tray.set_visible(visible);
    }
}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn close(app: &AppHandle) {
    if !settings::load(&app.state::<Paths>()).keep_running {
        return quit(app, false);
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

pub fn game_ended(app: &AppHandle) {
    let hidden = app.get_webview_window("main").is_some_and(|window| !window.is_visible().unwrap_or(true));
    if hidden && !settings::load(&app.state::<Paths>()).keep_running {
        quit(app, false);
    }
}

pub fn quit(app: &AppHandle, stop_downloads: bool) {
    let playing = !app.state::<Sessions>().active().is_empty();
    let downloading = !app.state::<Downloads>().active().is_empty();
    match obstacle(playing, downloading, stop_downloads) {
        Some(obstacle) => {
            show(app);
            let _ = app.emit("app://obstacle", obstacle);
        }
        None => app.exit(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_game_always_keeps_the_app_open() {
        assert_eq!(obstacle(false, false, false), None);
        assert_eq!(obstacle(false, true, false), Some(Obstacle::Download));
        assert_eq!(obstacle(false, true, true), None);
        assert_eq!(obstacle(true, true, false), Some(Obstacle::Game));
        assert_eq!(obstacle(true, true, true), Some(Obstacle::Game));
    }
}
