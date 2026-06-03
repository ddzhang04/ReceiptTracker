mod commands;
mod db;
mod keychain;
mod models;
mod ocr;

use std::fs;
use std::sync::Mutex;

use commands::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let receipts_dir = data_dir.join("receipts");
            fs::create_dir_all(&receipts_dir)?;

            let conn = db::open(&data_dir.join("receipts.db"))?;

            app.manage(AppState {
                db: Mutex::new(conn),
                receipts_dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::import_image,
            commands::get_receipts,
            commands::update_receipt,
            commands::confirm_receipt,
            commands::delete_receipt,
            commands::get_month_summary,
            commands::list_categories,
            commands::get_settings,
            commands::set_setting,
            commands::set_api_key,
            commands::has_api_key,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
