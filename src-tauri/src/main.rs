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
            library_api::save_custom_exercise,
            library_api::set_exercise_enabled,
            library_api::list_exercise_versions,
            library_api::add_exercise_alias,
            library_api::remove_exercise_alias,
            library_api::get_library_image,
            library_api::preview_exercise_action,
            library_api::request_exercise_action,
            library_api::review_library_request,
            library_api::approve_library_request,
            library_api::apply_library_request,
            library_api::reject_library_request,
            library_api::cancel_library_request,
            library_api::list_library_requests,
            library_api::get_library_request,
            library_api::save_exercise_review,
            library_api::revoke_exercise_review,
            library_api::list_exercise_reviews,
            library_api::list_library_audit,
            library_api::export_library_audit,
            plan_api::list_plans,
            plan_api::get_plan,
            plan_api::create_plan,
            plan_api::save_plan,
            plan_api::preview_plan,
            plan_api::activate_plan,
            plan_api::copy_plan,
            plan_api::upgrade_plan,
            plan_api::diff_plans,
            plan_api::discard_plan,
            plan_api::list_plan_revisions,
            training_api::training,
            history_api::history,
            exchange_api::preview_plan_import,
            exchange_api::confirm_plan_import,
            exchange_api::preview_plan_export,
            exchange_api::export_plan_bundle,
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
