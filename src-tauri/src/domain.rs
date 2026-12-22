use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metric<T> {
    pub value: Option<T>,
    pub status: MetricStatus,
    pub reason: Option<String>,
}

impl<T> Metric<T> {
    pub fn available(value: T) -> Self {
        Self {
            value: Some(value),
            status: MetricStatus::Available,
            reason: None,
        }
    }

    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self {
            value: None,
            status: MetricStatus::Unavailable,
            reason: Some(reason.into()),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MetricStatus {
    Available,
    Unavailable,
    #[allow(dead_code)]
    PartiallySupported,
    #[allow(dead_code)]
    Unsupported,
    #[allow(dead_code)]
    Error,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperatingSystemInfo {
    pub name: Metric<String>,
    pub version: Metric<String>,
    pub architecture: Metric<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuInfo {
    pub brand: Metric<String>,
    pub physical_cores: Metric<usize>,
    pub logical_threads: Metric<usize>,
    pub usage_percent: Metric<f32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryInfo {
    pub total_bytes: Metric<u64>,
    pub used_bytes: Metric<u64>,
    pub available_bytes: Metric<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub status: MetricStatus,
    pub adapters: Vec<GpuAdapter>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuAdapter {
    pub name: Metric<String>,
    pub dedicated_memory_bytes: Metric<u64>,
    pub usage_percent: Metric<f32>,
    pub software: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageVolume {
    pub name: Metric<String>,
    pub mount_point: Metric<String>,
    pub total_bytes: Metric<u64>,
    pub available_bytes: Metric<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub manufacturer: Metric<String>,
    pub brand: Metric<String>,
    pub model: Metric<String>,
    pub android_version: Metric<String>,
    pub android_api_level: Metric<u32>,
    pub supported_abis: Metric<Vec<String>>,
    pub cpu_architecture: Metric<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryInfo {
    pub present: Metric<bool>,
    pub level_percent: Metric<f32>,
    pub charging_status: Metric<String>,
    pub charging_source: Metric<String>,
    pub health_status: Metric<String>,
    pub charge_counter_uah: Metric<i64>,
    pub temperature_celsius: Metric<f32>,
    pub voltage_millivolts: Metric<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatterySample {
    pub collected_at_ms: u128,
    pub present: Metric<bool>,
    pub level_percent: Metric<f32>,
    pub charging_status: Metric<String>,
    pub charging_source: Metric<String>,
    pub temperature_celsius: Metric<f32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryReport {
    pub schema_version: u16,
    pub collected_at_ms: u128,
    pub battery: BatteryInfo,
    pub history: Vec<BatterySample>,
    pub capabilities: Vec<PlatformCapability>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    pub schema_version: u16,
    pub collected_at_ms: u128,
    pub operating_system: OperatingSystemInfo,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub gpu: GpuInfo,
    pub storage: Vec<StorageVolume>,
    pub device: DeviceInfo,
    pub battery: BatteryInfo,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CapabilityStatus {
    Supported,
    #[allow(dead_code)]
    PartiallySupported,
    #[allow(dead_code)]
    PermissionRequired,
    Unsupported,
    Unavailable,
    Error,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformCapability {
    pub id: String,
    pub status: CapabilityStatus,
    pub evidence: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthFinding {
    pub id: String,
    pub severity: String,
    pub evidence: String,
    pub explanation: String,
    pub suggested_action: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HealthStatus {
    Healthy,
    AttentionRequired,
    Warning,
    Critical,
    #[allow(dead_code)]
    Unknown,
    InsufficientData,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Recommendation {
    pub id: String,
    pub category: String,
    pub severity: String,
    pub title: String,
    pub evidence: String,
    pub explanation: String,
    pub suggested_action: Option<String>,
    pub platform: String,
    pub capability_requirements: Vec<String>,
    pub safety_classification: String,
    pub coverage_percent: Metric<u8>,
    pub generated_at_ms: u128,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthAssessment {
    pub schema_version: u16,
    pub collected_at_ms: u128,
    pub status: HealthStatus,
    pub coverage_percent: u8,
    pub findings: Vec<HealthFinding>,
    pub recommendations: Vec<String>,
    pub typed_recommendations: Vec<Recommendation>,
    pub process_summary: Option<ProcessSummary>,
    pub resource_summary: Option<ResourceSummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticReport {
    pub schema_version: u16,
    pub generated_at_ms: u128,
    pub snapshot: DeviceSnapshot,
    pub capabilities: Vec<PlatformCapability>,
    pub health: HealthAssessment,
    pub battery_summary: BatterySummary,
    pub resource_summary: ResourceSummary,
    pub network_summary: NetworkSummary,
    pub application_summary: ApplicationSummary,
    pub process_summary: Option<ProcessSummary>,
    pub storage_summary: StorageSummary,
    pub recommendations: Vec<Recommendation>,
    pub automation: Vec<crate::automation::AutomationEvaluation>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatterySummary {
    pub collected_at_ms: u128,
    pub present: Metric<bool>,
    pub level_percent: Metric<f32>,
    pub charging_source: Metric<String>,
    pub health_status: Metric<String>,
    pub capability: PlatformCapability,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSummary {
    pub collected_at_ms: u128,
    pub interface_count: u32,
    pub receive_bytes_per_second: Metric<f64>,
    pub transmit_bytes_per_second: Metric<f64>,
    pub capability: PlatformCapability,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationSummary {
    pub collected_at_ms: u128,
    pub observed_count: u32,
    pub returned_count: u32,
    pub inaccessible_count: u32,
    pub truncated: bool,
    pub capability: PlatformCapability,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageSummary {
    pub collected_at_ms: u128,
    pub volume_count: u32,
    pub total_bytes: Metric<u64>,
    pub available_bytes: Metric<u64>,
    pub capability: PlatformCapability,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    pub identity: String,
    pub pid: u32,
    pub name: Metric<String>,
    pub start_time_seconds: Metric<u64>,
    pub cpu_usage_percent: Metric<f32>,
    pub memory_bytes: Metric<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessReport {
    pub collected_at_ms: u128,
    pub status: MetricStatus,
    pub processes: Vec<ProcessInfo>,
    pub total_count: u32,
    pub observed_count: u32,
    pub accessible_count: u32,
    pub returned_count: u32,
    pub inaccessible_count: Metric<u32>,
    pub truncated: bool,
    pub coverage_percent: Metric<u8>,
    pub capabilities: Vec<PlatformCapability>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessSummary {
    pub observed_count: u32,
    pub accessible_count: u32,
    pub returned_count: u32,
    pub truncated: bool,
    pub coverage_percent: Metric<u8>,
    pub capability: PlatformCapability,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceSummary {
    pub collected_at_ms: u128,
    pub history_count: u32,
    pub capabilities: Vec<PlatformCapability>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInterfaceInfo {
    pub name: String,
    pub received_bytes: Metric<u64>,
    pub transmitted_bytes: Metric<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkReport {
    pub collected_at_ms: u128,
    pub status: MetricStatus,
    pub interfaces: Vec<NetworkInterfaceInfo>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceSample {
    pub collected_at_ms: u128,
    pub cpu_usage_percent: Metric<f32>,
    pub memory_usage_percent: Metric<f32>,
    pub gpu_usage_percent: Metric<f32>,
    pub disk_read_bytes_per_second: Metric<f64>,
    pub disk_write_bytes_per_second: Metric<f64>,
    pub network_receive_bytes_per_second: Metric<f64>,
    pub network_transmit_bytes_per_second: Metric<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceReport {
    pub schema_version: u16,
    pub collected_at_ms: u128,
    pub sample: ResourceSample,
    pub history: Vec<ResourceSample>,
    pub network: NetworkReport,
    pub capabilities: Vec<PlatformCapability>,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationInfo {
    pub identity: String,
    pub name: Metric<String>,
    pub version: Metric<String>,
    pub publisher: Metric<String>,
    pub installed_size_bytes: Metric<u64>,
    pub installed_size_estimated: bool,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationReport {
    pub collected_at_ms: u128,
    pub status: MetricStatus,
    pub applications: Vec<ApplicationInfo>,
    pub observed_count: u32,
    pub returned_count: u32,
    pub inaccessible_count: u32,
    pub truncated: bool,
    pub reason: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplicationWorkbookPreview {
    pub id: u32,
    pub rows: u32,
    pub reported_sizes: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanScope {
    pub scope_id: String,
    pub display_name: String,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScanRequest {
    pub scope_id: String,
    pub top_n: usize,
    #[serde(default)]
    pub search: Option<crate::file_search::Query>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub files_processed: u64,
    pub directories_processed: u64,
    pub bytes_known: u64,
    pub inaccessible_entries: u64,
    pub unknown_size_entries: u64,
    pub is_indeterminate: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanEntry {
    pub relative_path: String,
    pub is_directory: bool,
    pub size_bytes: Option<u64>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub modified_at_ms: Option<u128>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategorySummary {
    pub category: String,
    pub file_count: u64,
    pub logical_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgeSummary {
    pub bucket: String,
    pub file_count: u64,
    pub logical_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataDuplicateGroup {
    pub logical_size_bytes: u64,
    pub entries: Vec<ScanEntry>,
    pub content_hash_verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanIssue {
    pub code: String,
    pub relative_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub scope: ScanScope,
    pub progress: ScanProgress,
    pub largest_files: Vec<ScanEntry>,
    pub largest_directories: Vec<ScanEntry>,
    #[serde(default)]
    pub categories: Vec<CategorySummary>,
    #[serde(default)]
    pub ages: Vec<AgeSummary>,
    #[serde(default)]
    pub duplicate_candidates: Vec<MetadataDuplicateGroup>,
    #[serde(default)]
    pub duplicate_candidates_truncated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<crate::file_search::Report>,
    pub errors: Vec<ScanIssue>,
    pub partial: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanStatus {
    Pending,
    Running,
    Cancelling,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanJob {
    pub job_id: String,
    pub status: ScanStatus,
    pub progress: ScanProgress,
    pub result: Option<ScanResult>,
    pub error: Option<String>,
}
