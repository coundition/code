mod about;
mod background;
mod commands;
mod compat;
mod downloads;
mod epic;
mod fixes;
mod gog;
mod history;
mod html;
mod icons;
mod launch;
mod library;
mod lines;
mod network;
mod paths;
mod progress;
mod runner;
mod settings;
mod shortcuts;
mod sign_in;
mod storage;
mod stores;
mod system;
mod videos;

use downloads::Downloads;
use launch::Wanted;
use paths::Paths;
use runner::Sessions;
use tauri::{Manager, RunEvent, WindowEvent};
use videos::Videos;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            launch::open(app, &args);
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(Downloads::default())
        .manage(Sessions::default())
        .manage(Videos::default())
        .manage(Wanted::default())
        .setup(|app| {
            let data = dirs::data_dir().ok_or("Couldn't find your data folder")?.join("coundition");
            let tools = app.path().resource_dir()?.join("tools");
            app.manage(Paths { data, tools });
            background::add_tray(app.handle())?;
            launch::open(app.handle(), &std::env::args().collect::<Vec<_>>());
            let app = app.handle().clone();
            tauri::async_runtime::spawn_blocking(move || shortcuts::correct(&app.state::<Paths>()));
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    background::close(window.app_handle());
                }
                WindowEvent::Destroyed => window.app_handle().exit(0),
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::accounts,
            commands::sign_in,
            commands::sign_in_code,
            commands::sign_in_browser,
            commands::sign_out,
            commands::open_game_folder,
            commands::open_game_log,
            commands::open_game_prefix,
            commands::open_video,
            commands::video_page,
            commands::is_online,
            commands::game_about,
            commands::library_cached,
            commands::library_refresh,
            commands::install_size,
            commands::settings_get,
            commands::settings_save,
            commands::play_tools,
            commands::storage_usage,
            commands::delete_logs,
            commands::active_downloads,
            commands::active_games,
            commands::open_data_folder,
            commands::open_project_page,
            commands::system_details,
            commands::disk_space,
            commands::install_start,
            commands::install_cancel,
            commands::uninstall,
            commands::game_play,
            commands::game_stop,
            commands::quit,
            commands::set_tray_games,
            commands::wanted_game,
            commands::set_shortcut,
        ])
        .build(tauri::generate_context!())
        .expect("Coundition couldn't start")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<Downloads>().stop_all();
            }
        });
}
