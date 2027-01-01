mod about;
mod addresses;
mod background;
mod commands;
mod compat;
mod dlc;
mod downloads;
mod epic;
mod fixes;
mod gog;
mod history;
mod html;
mod icons;
mod launch;
mod launch_options;
mod leftovers;
mod library;
mod lines;
mod network;
mod paths;
mod personal;
mod progress;
mod protondb;
mod runner;
mod saves;
mod settings;
mod shop;
mod shop_address;
mod shop_entrance;
mod shortcuts;
mod sign_in;
mod storage;
mod stores;
mod support;
mod system;
mod updates;
mod videos;

use downloads::Downloads;
use launch::Wanted;
use paths::Paths;
use runner::Sessions;
use shop_entrance::Entrance;
use tauri::{Manager, RunEvent, WindowEvent};
use updates::Updates;
use videos::Videos;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            launch::open(app, &args);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Downloads::default())
        .manage(Sessions::default())
        .manage(Updates::default())
        .manage(Videos::default())
        .manage(Entrance::default())
        .manage(Wanted::default())
        .manage(background::TrayDownloads::default())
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
            commands::accounts::accounts,
            commands::accounts::sign_in,
            commands::accounts::sign_in_code,
            commands::accounts::sign_in_browser,
            commands::accounts::sign_out,
            commands::open::open_game_folder,
            commands::open::open_game_log,
            commands::open::open_game_prefix,
            commands::open::open_video,
            commands::open::open_reports,
            commands::library::video_page,
            commands::app::is_online,
            commands::library::game_about,
            commands::library::game_reports,
            commands::library::library_cached,
            commands::library::library_refresh,
            commands::library::library_support,
            commands::library::install_size,
            commands::library::personal_get,
            commands::library::personal_save,
            commands::app::settings_get,
            commands::app::settings_save,
            commands::app::play_tools,
            commands::app::storage_usage,
            commands::app::delete_logs,
            commands::install::active_downloads,
            commands::play::active_games,
            commands::open::open_data_folder,
            commands::open::open_project_page,
            commands::app::system_details,
            commands::app::disk_space,
            commands::install::install_start,
            commands::install::install_cancel,
            commands::install::install_leftovers,
            commands::install::install_already_there,
            commands::install::dlc_known,
            commands::install::dlc_refresh,
            commands::install::games_on_disk,
            commands::install::uninstall,
            commands::play::game_play,
            commands::play::rockstar_launcher,
            commands::play::game_stop,
            commands::saves::saves_backups,
            commands::saves::saves_back_up,
            commands::saves::saves_restore,
            commands::saves::saves_settle,
            commands::saves::saves_open,
            commands::app::show_window,
            commands::app::quit,
            commands::app::set_tray_games,
            commands::app::set_tray_download,
            commands::play::wanted_game,
            commands::shop::shop_open,
            commands::shop::shop_prepare,
            commands::shop::shop_resize,
            commands::shop::shop_hide,
            commands::shop::shop_close,
            commands::shop::shop_step,
            commands::shop::shop_browser,
            commands::install::set_shortcut,
            commands::update::update_kind,
            commands::update::update_check,
            commands::update::update_download,
            commands::update::update_install,
        ])
        .build(tauri::generate_context!())
        .expect("Coundition couldn't start")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<Downloads>().stop_all();
                updates::start_again(app);
            }
        });
}
