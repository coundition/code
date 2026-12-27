use crate::downloads::Downloads;
use crate::paths::Paths;
use crate::runner::Sessions;
use crate::settings;
use serde::Serialize;
use tauri::menu::{MenuBuilder, MenuEvent};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

const TRAY: &str = "coundition";

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Obstacle {
    Game,
    Download,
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

pub fn add_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = MenuBuilder::new(app).text("show", "Show Coundition").text("quit", "Quit").build()?;
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .title("Coundition")
        .menu(&menu)
        .on_menu_event(|app, event: MenuEvent| match event.id().as_ref() {
            "show" => show(app),
            "quit" => quit(app, false),
            _ => {}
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
