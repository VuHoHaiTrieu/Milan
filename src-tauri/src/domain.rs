use serde::Serialize;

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
    pub level_percent: Metric<f32>,
    pub charging_status: Metric<String>,
    pub charging_source: Metric<String>,
    pub temperature_celsius: Metric<f32>,
    pub voltage_millivolts: Metric<u32>,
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
