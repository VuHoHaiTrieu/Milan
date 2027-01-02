#[cfg(windows)]
mod application_identity;
#[cfg(windows)]
mod application_workbook;
mod applications;
mod assistant;
mod audio;
mod automation;
mod battery;
mod commands;
#[cfg(windows)]
mod desktop_com;
#[cfg(windows)]
mod desktop_perception;
#[cfg(windows)]
mod desktop_profile;
#[cfg(windows)]
mod desktop_uia;
mod domain;
#[cfg(windows)]
mod duplicate_bytes;
#[cfg(windows)]
mod duplicates;
mod file_search;
#[cfg(all(test, windows))]
mod fixture_verification;
mod health;
#[cfg(windows)]
mod notepad_trial;
mod path_policy;
mod platform;
mod policy;
mod resources;
mod scan_limits;
#[cfg(windows)]
mod scan_windows;
#[cfg(windows)]
pub mod scratchpad;
mod storage;
mod transaction;
#[cfg(windows)]
mod windows_signature;
#[cfg(windows)]
mod workbook_reconciliation;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    let context = tauri::generate_context!();
    #[cfg(windows)]
    let (builder, context) = {
        let mut context = context;
        let builder = match desktop_profile::load() {
            Ok(Some(profile)) => {
                // Tauri interprets a WindowConfig data_directory as a relative
                // path. Use the Rust builder for an absolute desktop profile.
                let directory = profile.webview.clone();
                let windows = context
                    .config_mut()
                    .app
                    .windows
                    .iter_mut()
                    .filter(|window| window.create)
                    .map(|window| {
                        window.create = false;
                        window.clone()
                    })
                    .collect::<Vec<_>>();
                builder.manage(profile).setup(move |app| {
                    for window in &windows {
                        tauri::WebviewWindowBuilder::from_config(app, window)?
                            .data_directory(directory.clone())
                            .build()?;
                    }
                    Ok(())
                })
            }
            Ok(None) => builder,
            Err(reason) => {
                desktop_profile::show_invalid_profile(reason);
                return;
            }
        };
        (builder, context)
    };
    builder
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_system_snapshot,
            commands::evaluate_milan_signal,
            commands::get_battery_report,
            commands::get_device_capabilities,
            commands::get_health_assessment,
            commands::get_diagnostic_report,
            commands::ask_device_assistant,
            #[cfg(windows)]
            commands::list_assistant_windows,
            commands::replay_device_inspection,
            commands::cancel_assistant_request,
            commands::assistant_model_status,
            commands::assistant_model_installation,
            commands::assistant_model_catalog,
            commands::stop_assistant_model,
            commands::clear_assistant_context,
            commands::search_public_encyclopedia,
            commands::research_public_topic,
            commands::compare_rfc_documents,
            commands::save_rfc_comparison,
            commands::inspect_local_documents,
            commands::reconcile_workbooks,
            commands::compose_local_task,
            commands::image_ocr_languages,
            commands::inspect_image_text,
            commands::inspect_pdf_page,
            commands::confirm_milan_action,
            assistant::tasks::confirm_milan_task,
            assistant::tasks::stop_milan_execution,
            assistant::tasks::get_milan_timer,
            assistant::tasks::get_agent_capability_manifest,
            commands::get_process_report,
            commands::get_network_report,
            commands::get_resource_report,
            commands::get_application_report,
            commands::save_application_workbook,
            commands::get_storage_capabilities,
            commands::request_windows_scan_scope,
            commands::start_assistant_storage_review,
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
        .run(context)
        .expect("error while running tauri application");
}
