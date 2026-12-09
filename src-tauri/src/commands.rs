use crate::{
    domain::{DeviceSnapshot, ScanJob, ScanRequest, ScanScope},
    platform, storage,
};

#[tauri::command]
pub fn get_system_snapshot(app: tauri::AppHandle) -> Result<DeviceSnapshot, String> {
    platform::collect_system_snapshot_with_app(Some(&app)).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_storage_capabilities() -> Vec<String> {
    storage::capabilities()
}

#[tauri::command]
pub fn register_scan_scope(path: String) -> Result<ScanScope, String> {
    storage::register_scope(path)
}

#[tauri::command]
pub fn request_android_scan_scope(app: tauri::AppHandle) -> Result<(), String> {
    platform::request_android_storage_picker(&app)
}

#[tauri::command]
pub fn poll_android_scan_scope(app: tauri::AppHandle) -> Result<Option<ScanScope>, String> {
    platform::take_android_storage_picker_result(&app)?
        .map(storage::register_android_scope)
        .transpose()
}

#[tauri::command]
pub fn start_storage_scan(app: tauri::AppHandle, request: ScanRequest) -> Result<ScanJob, String> {
    storage::start_scan(request, Some(app))
}

#[tauri::command]
pub fn get_storage_scan(job_id: String) -> Result<ScanJob, String> {
    storage::get_job(&job_id)
}

#[tauri::command]
pub fn cancel_storage_scan(app: tauri::AppHandle, job_id: String) -> Result<ScanJob, String> {
    storage::cancel_job(&job_id, Some(&app))
}
