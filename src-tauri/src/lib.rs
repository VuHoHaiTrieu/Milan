mod commands;
mod domain;
mod platform;
mod scan_limits;
#[cfg(windows)]
mod scan_windows;
mod storage;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_system_snapshot,
            commands::get_storage_capabilities,
            commands::register_scan_scope,
            commands::request_android_scan_scope,
            commands::poll_android_scan_scope,
            commands::start_storage_scan,
            commands::get_storage_scan,
            commands::cancel_storage_scan
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
