mod applications;
mod assistant;
mod automation;
mod battery;
mod commands;
mod domain;
#[cfg(windows)]
mod duplicate_bytes;
#[cfg(windows)]
mod duplicates;
#[cfg(all(test, windows))]
mod fixture_verification;
mod health;
mod path_policy;
mod platform;
mod policy;
mod resources;
mod scan_limits;
#[cfg(windows)]
mod scan_windows;
mod storage;
mod transaction;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_system_snapshot,
            commands::evaluate_milan_signal,
            commands::get_battery_report,
            commands::get_device_capabilities,
            commands::get_health_assessment,
            commands::get_diagnostic_report,
            commands::ask_device_assistant,
            commands::cancel_assistant_request,
            commands::assistant_model_status,
            commands::assistant_model_installation,
            commands::assistant_model_catalog,
            commands::stop_assistant_model,
            commands::clear_assistant_context,
            commands::confirm_milan_action,
            commands::get_process_report,
            commands::get_network_report,
            commands::get_resource_report,
            commands::get_application_report,
            commands::get_storage_capabilities,
            commands::request_windows_scan_scope,
            commands::request_android_scan_scope,
            commands::poll_android_scan_scope,
            commands::start_storage_scan,
            commands::get_storage_scan,
            commands::save_storage_snapshot,
            commands::get_storage_snapshot_history,
            commands::snapshot_storage_info,
            commands::clear_storage_snapshot_history,
            commands::cancel_storage_scan,
            #[cfg(windows)]
            duplicates::verify_duplicate_contents,
            #[cfg(windows)]
            duplicates::get_duplicate_verification,
            #[cfg(windows)]
            duplicates::cancel_duplicate_verification,
            commands::get_cleanup_rule_catalog,
            commands::discover_cleanup_candidates,
            commands::create_cleanup_preview,
            commands::validate_cleanup_approval,
            commands::get_cleanup_audit_events
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
