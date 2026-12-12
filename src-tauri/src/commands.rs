use crate::{
    applications,
    domain::{
        ApplicationReport, BatteryReport, DeviceSnapshot, DiagnosticReport, HealthAssessment,
        NetworkReport, PlatformCapability, ProcessReport, ResourceReport, ScanJob, ScanRequest,
        ScanScope,
    },
    health, platform, policy, storage,
};

#[tauri::command]
pub async fn get_system_snapshot(app: tauri::AppHandle) -> Result<DeviceSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        platform::collect_system_snapshot_with_app(Some(&app)).map_err(|error| error.to_string())
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_battery_report(app: tauri::AppHandle) -> Result<BatteryReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::battery::report(Some(&app)).map_err(|error| error.to_string())
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_device_capabilities(
    app: tauri::AppHandle,
) -> Result<Vec<PlatformCapability>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = platform::collect_system_snapshot_with_app(Some(&app))
            .map_err(|error| error.to_string())?;
        Ok(health::capabilities(&snapshot))
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_health_assessment(app: tauri::AppHandle) -> Result<HealthAssessment, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = platform::collect_system_snapshot_with_app(Some(&app))
            .map_err(|error| error.to_string())?;
        let process = platform::collect_process_report().map_err(|error| error.to_string())?;
        let resources = crate::resources::collect(Some(&app)).map_err(|error| error.to_string())?;
        Ok(health::assess_with_intelligence(
            &snapshot,
            Some(&process),
            Some(&resources),
        ))
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_diagnostic_report(app: tauri::AppHandle) -> Result<DiagnosticReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = platform::collect_system_snapshot_with_app(Some(&app))
            .map_err(|error| error.to_string())?;
        let process = platform::collect_process_report().map_err(|error| error.to_string())?;
        let resources = crate::resources::collect(Some(&app)).map_err(|error| error.to_string())?;
        Ok(DiagnosticReport {
            schema_version: 1,
            generated_at_ms: snapshot.collected_at_ms,
            capabilities: health::capabilities(&snapshot),
            health: health::assess_with_intelligence(&snapshot, Some(&process), Some(&resources)),
            snapshot,
        })
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_process_report() -> Result<ProcessReport, String> {
    tauri::async_runtime::spawn_blocking(platform::collect_process_report)
        .await
        .map_err(|_| "worker_unavailable".to_string())?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn get_network_report() -> Result<NetworkReport, String> {
    tauri::async_runtime::spawn_blocking(platform::collect_network_report)
        .await
        .map_err(|_| "worker_unavailable".to_string())?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn get_resource_report(app: tauri::AppHandle) -> Result<ResourceReport, String> {
    tauri::async_runtime::spawn_blocking(move || crate::resources::collect(Some(&app)))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn get_application_report(app: tauri::AppHandle) -> Result<ApplicationReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        applications::collect_application_report(Some(app))
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_storage_capabilities() -> Vec<String> {
    storage::capabilities()
}

#[tauri::command]
pub async fn register_scan_scope(path: String) -> Result<ScanScope, String> {
    tauri::async_runtime::spawn_blocking(move || storage::register_scope(path))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn request_android_scan_scope(app: tauri::AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || platform::request_android_storage_picker(&app))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub fn poll_android_scan_scope(app: tauri::AppHandle) -> Result<PickerOutcome, String> {
    #[derive(serde::Deserialize)]
    struct NativePicker {
        status: String,
        uri: Option<String>,
    }
    let json = platform::take_android_storage_picker_result(&app)?.ok_or("picker_error")?;
    let native: NativePicker = serde_json::from_str(&json).map_err(|_| "picker_error")?;
    if !["idle", "pending", "selected", "cancelled", "error"].contains(&native.status.as_str()) {
        return Err("picker_error".into());
    }
    let scope = if native.status == "selected" {
        Some(storage::register_android_scope(
            native.uri.ok_or("picker_error")?,
        )?)
    } else {
        None
    };
    Ok(PickerOutcome {
        status: native.status,
        scope,
    })
}

#[derive(serde::Serialize)]
pub struct PickerOutcome {
    status: String,
    scope: Option<ScanScope>,
}

#[tauri::command]
pub async fn start_storage_scan(
    app: tauri::AppHandle,
    request: ScanRequest,
) -> Result<ScanJob, String> {
    tauri::async_runtime::spawn_blocking(move || storage::start_scan(request, Some(app)))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub fn get_storage_scan(app: tauri::AppHandle, job_id: String) -> Result<ScanJob, String> {
    storage::get_job(&job_id, Some(&app))
}

#[tauri::command]
pub fn save_storage_snapshot(
    app: tauri::AppHandle,
    job_id: String,
) -> Result<storage::StorageSnapshot, String> {
    storage::save_snapshot(&app, &job_id)
}

#[tauri::command]
pub fn get_storage_snapshot_history(
    app: tauri::AppHandle,
) -> Result<Vec<storage::StorageSnapshot>, String> {
    storage::snapshot_history(&app)
}

#[tauri::command]
pub fn cancel_storage_scan(app: tauri::AppHandle, job_id: String) -> Result<ScanJob, String> {
    storage::cancel_job(&job_id, Some(&app))
}

#[tauri::command]
pub fn get_cleanup_rule_catalog() -> Vec<policy::RuleDefinition> {
    policy::catalog()
}

#[tauri::command]
pub fn discover_cleanup_candidates(job_id: String) -> Result<policy::CandidateDiscovery, String> {
    policy::discover(&job_id)
}

#[tauri::command]
pub fn create_cleanup_preview(
    request: policy::PreviewRequest,
) -> Result<policy::CleanupPreview, String> {
    policy::create_preview(request)
}

#[tauri::command]
pub fn validate_cleanup_approval(request: policy::ApprovalRequest) -> policy::ApprovalResult {
    policy::validate_approval(request)
}

#[tauri::command]
pub fn get_cleanup_audit_events() -> Vec<policy::AuditEvent> {
    policy::audit_events()
}
