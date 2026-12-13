use crate::{
    applications,
    assistant::{AssistantRequest, AssistantResponse},
    automation,
    domain::{
        ApplicationReport, ApplicationSummary, BatteryReport, BatterySummary, CapabilityStatus,
        DeviceSnapshot, DiagnosticReport, HealthAssessment, Metric, MetricStatus, NetworkReport,
        NetworkSummary, PlatformCapability, ProcessReport, ResourceReport, ResourceSummary,
        ScanJob, ScanRequest, ScanScope, StorageSummary,
    },
    health, platform, policy, storage,
};

#[tauri::command]
pub async fn ask_device_assistant(
    app: tauri::AppHandle,
    request: AssistantRequest,
) -> Result<AssistantResponse, String> {
    let plan = match crate::assistant::prepare(request) {
        Ok(plan) => plan,
        Err(response) => return Ok(response),
    };
    let guard = AssistantWorker::try_acquire()?;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let started = std::time::Instant::now();
        let mut context = crate::assistant::evidence::DeviceContext::new(&app);
        let response = crate::assistant::execute(plan, cfg!(windows), |action, language| {
            context.observe(action, language)
        });
        if std::env::var_os("MILAN_RUNTIME_TRACE").is_some() {
            eprintln!(
                "[milan.runtime] command=ask_device_assistant elapsed_ms={}",
                started.elapsed().as_millis()
            );
        }
        response
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())
}

static ASSISTANT_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

struct AssistantWorker;

impl AssistantWorker {
    fn try_acquire() -> Result<Self, String> {
        use std::sync::atomic::Ordering;
        ASSISTANT_BUSY
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .map(|_| Self)
            .map_err(|_| "assistant_busy".into())
    }
}

impl Drop for AssistantWorker {
    fn drop(&mut self) {
        ASSISTANT_BUSY.store(false, std::sync::atomic::Ordering::Release);
    }
}

fn get_diagnostic_report_sync(app: &tauri::AppHandle) -> Result<DiagnosticReport, String> {
    let snapshot =
        platform::collect_system_snapshot_with_app(Some(app)).map_err(|error| error.to_string())?;
    diagnostic_report_from_snapshot(app, &snapshot)
}

pub(crate) fn diagnostic_report_from_snapshot(
    app: &tauri::AppHandle,
    snapshot: &DeviceSnapshot,
) -> Result<DiagnosticReport, String> {
    let process = platform::collect_process_report().map_err(|error| error.to_string())?;
    let resources =
        crate::resources::collect_with_snapshot(snapshot).map_err(|error| error.to_string())?;
    let battery = crate::battery::report(Some(app)).map_err(|error| error.to_string())?;
    let network = platform::collect_network_report().map_err(|error| error.to_string())?;
    let applications = applications::collect_application_report(Some(app.clone()))
        .map_err(|error| error.to_string())?;
    let health = health::assess_with_intelligence(snapshot, Some(&process), Some(&resources));
    let mut capabilities = health::capabilities(snapshot);
    capabilities.extend(battery.capabilities.clone());
    capabilities.extend(resources.capabilities.clone());
    capabilities.push(capability_for_status(
        "network",
        &network.status,
        "Local interface counters are read-only",
    ));
    capabilities.push(capability_for_status(
        "applications",
        &applications.status,
        "Application metadata is bounded and read-only",
    ));
    let mut report = DiagnosticReport {
        schema_version: 1,
        generated_at_ms: snapshot.collected_at_ms,
        capabilities,
        health: health.clone(),
        snapshot: snapshot.clone(),
        battery_summary: battery_summary(&battery),
        resource_summary: resource_summary(&resources),
        network_summary: network_summary(&network, &resources),
        application_summary: application_summary(&applications),
        process_summary: health.process_summary.clone(),
        storage_summary: storage_summary(snapshot),
        recommendations: health.typed_recommendations.clone(),
        automation: Vec::new(),
    };
    report.automation = automation::evaluate(&report);
    Ok(report)
}

#[tauri::command]
pub async fn get_system_snapshot(app: tauri::AppHandle) -> Result<DeviceSnapshot, String> {
    let trace = std::env::var_os("MILAN_RUNTIME_TRACE").is_some();
    let started = std::time::Instant::now();
    if trace {
        eprintln!("[milan.runtime] command=get_system_snapshot phase=start");
    }
    tauri::async_runtime::spawn_blocking(move || {
        let result = platform::collect_system_snapshot_with_app(Some(&app))
            .map_err(|error| error.to_string());
        if trace {
            eprintln!(
                "[milan.runtime] command=get_system_snapshot phase=end elapsed_ms={}",
                started.elapsed().as_millis()
            );
        }
        result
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
    tauri::async_runtime::spawn_blocking(move || get_diagnostic_report_sync(&app))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
}

fn capability_for_status(id: &str, status: &MetricStatus, evidence: &str) -> PlatformCapability {
    let mapped = match status {
        MetricStatus::Available => CapabilityStatus::Supported,
        MetricStatus::PartiallySupported => CapabilityStatus::PartiallySupported,
        MetricStatus::Unsupported => CapabilityStatus::Unsupported,
        MetricStatus::Error => CapabilityStatus::Error,
        MetricStatus::Unavailable => CapabilityStatus::Unavailable,
    };
    PlatformCapability {
        id: id.into(),
        status: mapped,
        evidence: evidence.into(),
        reason: None,
    }
}

fn battery_summary(report: &BatteryReport) -> BatterySummary {
    BatterySummary {
        collected_at_ms: report.collected_at_ms,
        present: report.battery.present.clone(),
        level_percent: report.battery.level_percent.clone(),
        charging_source: report.battery.charging_source.clone(),
        health_status: report.battery.health_status.clone(),
        capability: report
            .capabilities
            .iter()
            .find(|item| item.id == "battery")
            .cloned()
            .unwrap_or_else(|| {
                capability_for_status(
                    "battery",
                    &report.battery.present.status,
                    "Battery capability evidence",
                )
            }),
    }
}

fn resource_summary(report: &ResourceReport) -> ResourceSummary {
    ResourceSummary {
        collected_at_ms: report.collected_at_ms,
        history_count: report.history.len() as u32,
        capabilities: report.capabilities.clone(),
        recommendations: report.recommendations.clone(),
    }
}

fn network_summary(report: &NetworkReport, resources: &ResourceReport) -> NetworkSummary {
    NetworkSummary {
        collected_at_ms: report.collected_at_ms,
        interface_count: report.interfaces.len() as u32,
        receive_bytes_per_second: resources.sample.network_receive_bytes_per_second.clone(),
        transmit_bytes_per_second: resources.sample.network_transmit_bytes_per_second.clone(),
        capability: capability_for_status(
            "network",
            &report.status,
            "Network rates are derived from local counter deltas",
        ),
    }
}

fn application_summary(report: &ApplicationReport) -> ApplicationSummary {
    ApplicationSummary {
        collected_at_ms: report.collected_at_ms,
        observed_count: report.observed_count,
        returned_count: report.returned_count,
        inaccessible_count: report.inaccessible_count,
        truncated: report.truncated,
        capability: capability_for_status(
            "applications",
            &report.status,
            "Bounded read-only application metadata",
        ),
    }
}

pub(crate) fn storage_summary(snapshot: &DeviceSnapshot) -> StorageSummary {
    let total_bytes = aggregate_metric(
        snapshot.storage.iter().map(|volume| &volume.total_bytes),
        "storage total is incomplete",
    );
    let available_bytes = aggregate_metric(
        snapshot
            .storage
            .iter()
            .map(|volume| &volume.available_bytes),
        "storage availability is incomplete",
    );
    StorageSummary {
        collected_at_ms: snapshot.collected_at_ms,
        volume_count: snapshot.storage.len() as u32,
        total_bytes,
        available_bytes,
        capability: if snapshot.storage.is_empty() {
            PlatformCapability {
                id: "storage".into(),
                status: CapabilityStatus::Unavailable,
                evidence: "No storage volume was reported".into(),
                reason: Some("no_storage_volume".into()),
            }
        } else {
            PlatformCapability {
                id: "storage".into(),
                status: CapabilityStatus::Supported,
                evidence: format!("{} storage volume(s) reported", snapshot.storage.len()),
                reason: None,
            }
        },
    }
}

fn aggregate_metric<'a, I>(metrics: I, reason: &str) -> Metric<u64>
where
    I: Iterator<Item = &'a Metric<u64>>,
{
    let mut total = 0u64;
    let mut count = 0usize;
    for metric in metrics {
        let Some(value) = metric.value else {
            return Metric::unavailable(reason);
        };
        total = total.saturating_add(value);
        count += 1;
    }
    if count == 0 {
        Metric::unavailable(reason)
    } else {
        Metric::available(total)
    }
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
pub fn clear_storage_snapshot_history(
    app: tauri::AppHandle,
    request: ClearStorageSnapshotHistoryRequest,
) -> Result<(), String> {
    if !policy::validate_app_history_clear(&request.action_id, &request.confirmation) {
        return Err("explicit_confirmation_required".into());
    }
    storage::clear_snapshot_history(&app)
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClearStorageSnapshotHistoryRequest {
    pub action_id: String,
    pub confirmation: String,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_storage_is_not_reported_as_zero_or_partial_total() {
        let metrics = [Metric::available(10_u64), Metric::unavailable("permission")];
        let result = aggregate_metric(metrics.iter(), "incomplete");
        assert!(result.value.is_none());
        assert!(matches!(result.status, MetricStatus::Unavailable));
        assert_eq!(result.reason.as_deref(), Some("incomplete"));
    }

    #[test]
    fn capability_mapping_preserves_partial_and_error_states() {
        let partial =
            capability_for_status("network", &MetricStatus::PartiallySupported, "bounded");
        assert!(matches!(
            partial.status,
            CapabilityStatus::PartiallySupported
        ));

        let error = capability_for_status("network", &MetricStatus::Error, "adapter error");
        assert!(matches!(error.status, CapabilityStatus::Error));
    }
}
