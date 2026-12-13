#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;

use std::sync::Mutex;
use tauri::Manager;
use training_feedback_desktop::application::Desktop;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(Mutex::new(Desktop::new(app.path().app_config_dir()?)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            api::get_app_info,
            api::get_preferences,
            api::save_preferences,
            api::get_root_state,
            api::select_root,
            api::list_exercises,
            api::get_exercise,
            api::get_exercise_image
        ])
        .run(tauri::generate_context!())
        .expect("训练反馈启动失败");
}
