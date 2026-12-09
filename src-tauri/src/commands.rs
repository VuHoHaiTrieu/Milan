use crate::{domain::DeviceSnapshot, platform};

#[tauri::command]
pub fn get_system_snapshot(app: tauri::AppHandle) -> Result<DeviceSnapshot, String> {
    platform::collect_system_snapshot_with_app(Some(&app)).map_err(|error| error.to_string())
}
