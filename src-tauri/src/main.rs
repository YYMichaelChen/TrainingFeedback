#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![api::get_app_info])
        .run(tauri::generate_context!())
        .expect("训练反馈启动失败");
}
