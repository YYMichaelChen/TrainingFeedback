#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod exchange_api;
mod history_api;
mod library_api;
mod maintenance_api;
mod plan_api;
mod training_api;

use std::sync::Mutex;
use tauri::Manager;
use training_feedback_desktop::application::Desktop;

fn main() {
    tauri::Builder::default()
        .manage(exchange_api::LastPlanFile::default())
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
            library_api::list_exercises,
            library_api::get_exercise,
            library_api::list_exercise_facets,
            library_api::import_exercise,
            library_api::delete_exercise,
            library_api::get_library_image,
            plan_api::list_plans,
            plan_api::list_builtin_plans,
            plan_api::set_builtin_plan,
            plan_api::get_plan,
            plan_api::create_plan,
            plan_api::save_plan,
            plan_api::preview_plan,
            plan_api::activate_plan,
            plan_api::copy_plan,
            plan_api::upgrade_plan,
            plan_api::discard_plan,
            plan_api::list_plan_revisions,
            training_api::training,
            history_api::history,
            exchange_api::preview_plan_import,
            exchange_api::confirm_plan_import,
            exchange_api::preview_plan_export,
            exchange_api::save_plan_file,
            exchange_api::open_plan_folder,
            exchange_api::get_plan_template,
            exchange_api::preview_evidence_export,
            exchange_api::export_evidence_bundle,
            maintenance_api::backup_root,
            maintenance_api::open_releases,
            api::get_exercise_image
        ])
        .run(tauri::generate_context!())
        .expect("训练反馈启动失败");
}
