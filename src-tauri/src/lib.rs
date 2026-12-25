mod updater;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
async fn show_main_window(window: tauri::Window) {
    if let Err(e) = window.show() {
        eprintln!("Failed to show the window: {:?}", e);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        //.plugin(tauri_plugin_cors_fetch::init())
        .manage(updater::Updater::default())
        .setup(|_app| {
            updater::clean_up();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            show_main_window,
            updater::check_update,
            updater::download_update,
            updater::apply_update
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
