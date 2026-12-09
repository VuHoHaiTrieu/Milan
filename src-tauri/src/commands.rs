use crate::{domain::DeviceSnapshot, platform};

#[tauri::command]
pub fn get_system_snapshot() -> Result<DeviceSnapshot, String> {
    platform::collect_system_snapshot().map_err(|error| error.to_string())
}
