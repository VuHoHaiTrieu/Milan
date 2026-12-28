use std::{
    fmt,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(not(target_os = "android"))]
use std::thread;
#[cfg(not(target_os = "android"))]
use sysinfo::{CpuRefreshKind, Disks, ProcessesToUpdate};
use sysinfo::{MemoryRefreshKind, Networks, RefreshKind, System};

#[cfg(not(target_os = "android"))]
use crate::domain::ProcessInfo;
#[cfg(target_os = "android")]
use crate::domain::{ApplicationInfo, ApplicationReport};
use crate::domain::{
    BatteryInfo, CapabilityStatus, CpuInfo, DeviceInfo, DeviceSnapshot, GpuInfo, MemoryInfo,
    Metric, MetricStatus, NetworkInterfaceInfo, NetworkReport, OperatingSystemInfo,
    PlatformCapability, ProcessReport, StorageVolume,
};

#[derive(Debug)]
pub enum PlatformError {
    ClockUnavailable,
}

pub fn collect_process_report() -> Result<ProcessReport, PlatformError> {
    #[cfg(target_os = "android")]
    return Ok(ProcessReport {
        collected_at_ms: now_ms()?,
        status: MetricStatus::Unsupported,
        processes: Vec::new(),
        total_count: 0,
        observed_count: 0,
        accessible_count: 0,
        returned_count: 0,
        inaccessible_count: Metric::unavailable(
            "Android does not expose inaccessible process counts",
        ),
        truncated: false,
        coverage_percent: Metric::unavailable("Android process coverage is not measurable"),
        capabilities: vec![process_capability(
            false,
            "Android does not expose a complete system process list to this app",
        )],
        reason: Some("Android does not expose a complete system process list to this app".into()),
    });
    #[cfg(not(target_os = "android"))]
    {
        let mut system = System::new_with_specifics(
            RefreshKind::nothing().with_processes(sysinfo::ProcessRefreshKind::everything()),
        );
        system.refresh_processes(ProcessesToUpdate::All, true);
        thread::sleep(Duration::from_millis(100));
        system.refresh_processes(ProcessesToUpdate::All, true);
        let logical_threads = system.cpus().len().max(1) as f32;
        let mut processes: Vec<ProcessInfo> = system
            .processes()
            .values()
            .map(|process| {
                let pid = process.pid().as_u32();
                let start_time_seconds = process.start_time();
                let start_time = if start_time_seconds > 0 {
                    Metric::available(start_time_seconds)
                } else {
                    Metric::unavailable("process creation time is unavailable")
                };
                let identity = match start_time.value {
                    Some(start) => format!("pid:{pid}:start:{start}"),
                    None => format!("pid:{pid}:unverified"),
                };
                let name = process.name().to_string_lossy().trim().to_string();
                ProcessInfo {
                    identity,
                    pid,
                    name: if name.is_empty() {
                        Metric::unavailable("process name is unavailable")
                    } else {
                        Metric::available(name)
                    },
                    start_time_seconds: start_time,
                    cpu_usage_percent: normalize_process_cpu(process.cpu_usage(), logical_threads),
                    memory_bytes: Metric::available(process.memory()),
                }
            })
            .collect();
        let observed_count = processes.len() as u32;
        processes.sort_by(|left, right| {
            right
                .memory_bytes
                .value
                .cmp(&left.memory_bytes.value)
                .then_with(|| left.identity.cmp(&right.identity))
        });
        processes.truncate(200);
        let returned_count = processes.len() as u32;
        Ok(ProcessReport {
            collected_at_ms: now_ms()?,
            status: MetricStatus::Available,
            total_count: system.processes().len() as u32,
            processes,
            observed_count,
            accessible_count: observed_count,
            returned_count,
            inaccessible_count: Metric::unavailable(
                "platform enumeration does not expose a reliable inaccessible count",
            ),
            truncated: observed_count > returned_count,
            coverage_percent: Metric::unavailable(
                "platform does not expose the total process universe",
            ),
            capabilities: vec![process_capability(
                true,
                "Windows process metadata is read-only; command lines and memory contents are not read",
            )],
            reason: None,
        })
    }
}

#[cfg(not(target_os = "android"))]
fn normalize_process_cpu(raw: f32, logical_threads: f32) -> Metric<f32> {
    if !raw.is_finite() || raw < 0.0 || !logical_threads.is_finite() || logical_threads <= 0.0 {
        return Metric::unavailable("process CPU sample is invalid");
    }
    let normalized = raw / logical_threads;
    if !normalized.is_finite() || normalized < 0.0 {
        Metric::unavailable("process CPU normalization failed")
    } else {
        Metric::available(normalized)
    }
}

fn process_capability(supported: bool, evidence: &str) -> PlatformCapability {
    PlatformCapability {
        id: "process-explorer".into(),
        status: if supported {
            CapabilityStatus::Supported
        } else {
            CapabilityStatus::Unsupported
        },
        evidence: evidence.into(),
        reason: if supported {
            None
        } else {
            Some("system-wide_process_enumeration_unavailable_on_android".into())
        },
    }
}

pub fn collect_network_report() -> Result<NetworkReport, PlatformError> {
    let networks = Networks::new_with_refreshed_list();
    let interfaces = networks
        .iter()
        .map(|(name, data)| NetworkInterfaceInfo {
            name: name.to_string(),
            received_bytes: Metric::available(data.total_received()),
            transmitted_bytes: Metric::available(data.total_transmitted()),
        })
        .collect();
    Ok(NetworkReport {
        collected_at_ms: now_ms()?,
        status: MetricStatus::Available,
        interfaces,
        reason: None,
    })
}

#[cfg(target_os = "android")]
pub fn collect_disk_io_counters() -> Vec<(String, u64, u64)> {
    // Android does not expose system-wide block I/O counters to ordinary apps.
    Vec::new()
}

#[cfg(not(target_os = "android"))]
pub fn collect_disk_io_counters() -> Vec<(String, u64, u64)> {
    Disks::new_with_refreshed_list()
        .iter()
        .map(|disk| {
            let usage = disk.usage();
            (
                disk.mount_point().display().to_string(),
                usage.total_read_bytes,
                usage.total_written_bytes,
            )
        })
        .collect()
}

fn now_ms() -> Result<u128, PlatformError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .map_err(|_| PlatformError::ClockUnavailable)
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClockUnavailable => write!(f, "system clock is unavailable"),
        }
    }
}

#[cfg(all(test, windows))]
pub fn collect_system_snapshot() -> Result<DeviceSnapshot, PlatformError> {
    collect_system_snapshot_with_app(None)
}

pub fn collect_system_snapshot_with_app(
    app: Option<&tauri::AppHandle>,
) -> Result<DeviceSnapshot, PlatformError> {
    let started = Instant::now();
    snapshot_trace("start", started);
    let cpu = collect_cpu_info();
    let system = System::new_with_specifics(
        RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
    );
    snapshot_trace("cpu-memory", started);

    let operating_system = OperatingSystemInfo {
        name: if cfg!(target_os = "android") {
            Metric::available("Android".into())
        } else {
            metric_string(System::name())
        },
        version: metric_string(System::long_os_version().or_else(System::os_version)),
        architecture: Metric::available(std::env::consts::ARCH.to_string()),
    };
    let memory = MemoryInfo {
        total_bytes: Metric::available(system.total_memory()),
        used_bytes: Metric::available(system.used_memory()),
        available_bytes: Metric::available(system.available_memory()),
    };
    let (device, storage) = collect_device_and_storage(app);
    snapshot_trace("device-storage", started);

    let gpu = collect_gpu_info();
    snapshot_trace("gpu", started);
    let battery = collect_battery_info(app);
    snapshot_trace("battery", started);

    Ok(DeviceSnapshot {
        schema_version: 1,
        collected_at_ms: now_ms()?,
        operating_system,
        cpu,
        memory,
        gpu,
        storage,
        device,
        battery,
    })
}

#[cfg(not(target_os = "android"))]
fn collect_cpu_info() -> CpuInfo {
    let mut system =
        System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()));
    system.refresh_cpu_all();
    thread::sleep(Duration::from_millis(120));
    system.refresh_cpu_all();
    CpuInfo {
        brand: system
            .cpus()
            .first()
            .map(|cpu| Metric::available(cpu.brand().trim().to_string()))
            .unwrap_or_else(|| Metric::unavailable("CPU information is unavailable")),
        physical_cores: System::physical_core_count()
            .map(Metric::available)
            .unwrap_or_else(|| Metric::unavailable("physical core count is unavailable")),
        logical_threads: Metric::available(system.cpus().len()),
        usage_percent: system
            .cpus()
            .iter()
            .map(|cpu| cpu.cpu_usage())
            .next()
            .map(|_| system.global_cpu_usage())
            .map(Metric::available)
            .unwrap_or_else(|| Metric::unavailable("CPU usage is unavailable")),
    }
}

#[cfg(target_os = "android")]
fn collect_cpu_info() -> CpuInfo {
    let reason = "Android does not expose system-wide CPU counters to this app";
    CpuInfo {
        brand: Metric::unavailable(reason),
        physical_cores: Metric::unavailable(reason),
        logical_threads: Metric::unavailable(reason),
        usage_percent: Metric {
            value: None,
            status: MetricStatus::Unsupported,
            reason: Some(reason.into()),
        },
    }
}

fn snapshot_trace(stage: &str, started: Instant) {
    if std::env::var_os("MILAN_RUNTIME_TRACE").is_some() {
        eprintln!(
            "[milan.runtime] snapshot stage={stage} elapsed_ms={}",
            started.elapsed().as_millis()
        );
    }
}

#[cfg(target_os = "android")]
fn collect_device_and_storage(app: Option<&tauri::AppHandle>) -> (DeviceInfo, Vec<StorageVolume>) {
    let (device, storage) = app
        .ok_or_else(|| "Android app context is unavailable".to_string())
        .and_then(|app| {
            run_android_bridge(app, |env, _| {
                let device = android_jni_call(env, read_android_device_info);
                let storage = android_jni_call(env, read_android_storage);
                Ok((device, storage.ok().into_iter().collect()))
            })
        })
        .unwrap_or_else(|error| (Err(error), Vec::new()));
    let device = device.unwrap_or_else(|error| DeviceInfo {
        manufacturer: Metric::unavailable(error.clone()),
        brand: Metric::unavailable(error.clone()),
        model: Metric::unavailable(error.clone()),
        android_version: Metric::unavailable(error.clone()),
        android_api_level: Metric::unavailable(error.clone()),
        supported_abis: Metric::unavailable(error.clone()),
        cpu_architecture: Metric::unavailable(error),
    });
    (device, storage)
}

#[cfg(not(target_os = "android"))]
fn collect_device_and_storage(_app: Option<&tauri::AppHandle>) -> (DeviceInfo, Vec<StorageVolume>) {
    let reason = "Android device information is unsupported on this platform";
    let device = DeviceInfo {
        manufacturer: Metric::unavailable(reason),
        brand: Metric::unavailable(reason),
        model: Metric::unavailable(reason),
        android_version: Metric::unavailable(reason),
        android_api_level: Metric::unavailable(reason),
        supported_abis: Metric::unavailable(reason),
        cpu_architecture: Metric::unavailable(reason),
    };
    let storage = Disks::new_with_refreshed_list()
        .iter()
        .map(|disk| StorageVolume {
            name: metric_string(disk.name().to_str().map(str::to_owned)),
            mount_point: Metric::available(disk.mount_point().display().to_string()),
            total_bytes: Metric::available(disk.total_space()),
            available_bytes: Metric::available(disk.available_space()),
        })
        .collect();
    (device, storage)
}

#[cfg(target_os = "android")]
fn collect_battery_info(app: Option<&tauri::AppHandle>) -> BatteryInfo {
    let result = app
        .ok_or_else(|| "Android app context is unavailable".to_string())
        .and_then(|app| run_android_bridge(app, read_android_battery_info));
    result.unwrap_or_else(|error| BatteryInfo {
        present: Metric::unavailable(error.clone()),
        level_percent: Metric::unavailable(error.clone()),
        charging_status: Metric::unavailable(error.clone()),
        charging_source: Metric::unavailable(error.clone()),
        health_status: Metric::unavailable(error.clone()),
        charge_counter_uah: Metric::unavailable(error.clone()),
        temperature_celsius: Metric::unavailable(error.clone()),
        voltage_millivolts: Metric::unavailable(error),
    })
}

#[cfg(all(not(target_os = "android"), windows))]
fn collect_battery_info(_app: Option<&tauri::AppHandle>) -> BatteryInfo {
    collect_windows_battery_info()
}

#[cfg(all(not(target_os = "android"), not(windows)))]
fn collect_battery_info(_app: Option<&tauri::AppHandle>) -> BatteryInfo {
    let reason = "Android battery information is unsupported on this platform";
    BatteryInfo {
        present: Metric::unavailable(reason),
        level_percent: Metric::unavailable(reason),
        charging_status: Metric::unavailable(reason),
        charging_source: Metric::unavailable(reason),
        health_status: Metric::unavailable(reason),
        charge_counter_uah: Metric::unavailable(reason),
        temperature_celsius: Metric::unavailable(reason),
        voltage_millivolts: Metric::unavailable(reason),
    }
}

#[cfg(windows)]
fn collect_windows_battery_info() -> BatteryInfo {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

    let mut status = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut status) }.is_err() {
        let reason = "Windows did not return system power status";
        return BatteryInfo {
            present: Metric::unavailable(reason),
            level_percent: Metric::unavailable(reason),
            charging_status: Metric::unavailable(reason),
            charging_source: Metric::unavailable(reason),
            health_status: Metric::unavailable(reason),
            charge_counter_uah: Metric::unavailable(reason),
            temperature_celsius: Metric::unavailable(
                "Windows power status does not report battery temperature",
            ),
            voltage_millivolts: Metric::unavailable(
                "Windows power status does not report battery voltage",
            ),
        };
    }

    let has_battery = status.BatteryLifePercent <= 100 && status.BatteryFlag != 128;
    let level_percent = if has_battery {
        Metric::available(status.BatteryLifePercent as f32)
    } else {
        Metric::unavailable("Windows did not report a battery")
    };
    let charging_source = match status.ACLineStatus {
        1 => Metric::available("ac".to_string()),
        0 => Metric::available("none".to_string()),
        _ => Metric::unavailable("Windows did not report AC line status"),
    };
    let charging_status = if !has_battery {
        Metric::unavailable("Windows did not report a battery")
    } else if status.ACLineStatus == 1 {
        Metric::available("charging_or_full".to_string())
    } else if status.ACLineStatus == 0 {
        Metric::available("discharging".to_string())
    } else {
        Metric::unavailable("Windows did not report charging status")
    };

    BatteryInfo {
        present: Metric::available(has_battery),
        level_percent,
        charging_status,
        charging_source,
        health_status: Metric::unavailable("Windows power status does not report battery health"),
        charge_counter_uah: Metric::unavailable(
            "Windows power status does not report charge counter",
        ),
        temperature_celsius: Metric::unavailable(
            "Windows power status does not report battery temperature",
        ),
        voltage_millivolts: Metric::unavailable(
            "Windows power status does not report battery voltage",
        ),
    }
}

#[cfg(target_os = "android")]
pub(crate) fn run_android_bridge<T>(
    app: &tauri::AppHandle,
    reader: impl FnOnce(&mut jni::JNIEnv<'_>, &jni::objects::JObject<'_>) -> Result<T, String>
    + Send
    + 'static,
) -> Result<T, String>
where
    T: Send + 'static,
{
    use std::sync::mpsc::channel;
    use tauri::Manager;

    let (sender, receiver) = channel();
    let deadline = Instant::now() + Duration::from_secs(5);
    app.get_webview_window("main")
        .ok_or("bridge_unavailable")?
        .with_webview(move |webview| {
            // Wry supplies the Activity for this WebView. The NDK context is an Application.
            webview.jni_handle().exec(move |env, activity, _| {
                let result = if Instant::now() >= deadline {
                    Err("bridge_timeout".into())
                } else if activity.is_null() {
                    Err("bridge_unavailable".into())
                } else {
                    android_jni_call(env, |env| {
                        if !env
                            .is_instance_of(activity, "android/app/Activity")
                            .map_err(|_| "bridge_error")?
                        {
                            return Err("bridge_unavailable".into());
                        }
                        reader(env, activity)
                    })
                };
                let _ = sender.send(result);
            });
        })
        .map_err(|_| "bridge_unavailable")?;
    receiver
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .map_err(|error| match error {
            std::sync::mpsc::RecvTimeoutError::Timeout => "bridge_timeout",
            std::sync::mpsc::RecvTimeoutError::Disconnected => "bridge_unavailable",
        })?
}

#[cfg(target_os = "android")]
fn android_jni_call<T>(
    env: &mut jni::JNIEnv<'_>,
    reader: impl FnOnce(&mut jni::JNIEnv<'_>) -> Result<T, String>,
) -> Result<T, String> {
    if env.exception_check().map_err(|_| "bridge_error")? {
        env.exception_clear().map_err(|_| "bridge_error")?;
        return Err("bridge_error".into());
    }
    let result = env.with_local_frame::<_, _, jni::errors::Error>(32, |env| {
        let result = reader(env);
        if env.exception_check()? {
            env.exception_clear()?;
            return Ok(Err("bridge_error".into()));
        }
        Ok(result)
    });
    if env.exception_check().map_err(|_| "bridge_error")? {
        env.exception_clear().map_err(|_| "bridge_error")?;
        return Err("bridge_error".into());
    }
    result.map_err(|_| "bridge_error")?
}

#[cfg(target_os = "android")]
pub fn collect_android_application_report(
    app: Option<&tauri::AppHandle>,
) -> Result<ApplicationReport, String> {
    let app = app.ok_or_else(|| "Android app context is unavailable".to_string())?;
    let json = with_android_activity(app, read_android_application_report)?;
    let raw: AndroidApplicationReport =
        serde_json::from_str(&json).map_err(|_| "invalid_application_report")?;
    let status = match raw.status.as_str() {
        "partiallySupported" => MetricStatus::PartiallySupported,
        "available" => MetricStatus::Available,
        _ => MetricStatus::Unavailable,
    };
    Ok(ApplicationReport {
        collected_at_ms: raw.collected_at_ms,
        status,
        applications: raw
            .applications
            .into_iter()
            .map(|item| ApplicationInfo {
                identity: item.identity,
                name: metric_string(item.name),
                version: metric_string(item.version),
                publisher: Metric::unavailable(
                    "Android PackageManager does not expose publisher metadata",
                ),
                installed_size_bytes: item
                    .installed_size_bytes
                    .map(Metric::available)
                    .unwrap_or_else(|| {
                        Metric::unavailable("Android PackageManager did not report installed size")
                    }),
                installed_size_estimated: false,
                source: "android:PackageManager".into(),
            })
            .collect(),
        observed_count: raw.observed_count,
        returned_count: raw.returned_count,
        inaccessible_count: raw.inaccessible_count,
        truncated: raw.truncated,
        reason: raw.reason,
    })
}

#[cfg(target_os = "android")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AndroidApplicationReport {
    collected_at_ms: u128,
    status: String,
    applications: Vec<AndroidApplication>,
    observed_count: u32,
    returned_count: u32,
    inaccessible_count: u32,
    truncated: bool,
    reason: Option<String>,
}

#[cfg(target_os = "android")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AndroidApplication {
    identity: String,
    name: Option<String>,
    version: Option<String>,
    installed_size_bytes: Option<u64>,
}

#[cfg(target_os = "android")]
fn read_android_application_report(
    env: &mut jni::JNIEnv<'_>,
    activity: &jni::objects::JObject<'_>,
) -> Result<String, String> {
    use jni::objects::JString;
    let value = env
        .call_method(
            activity,
            "getMilanApplicationReport",
            "()Ljava/lang/String;",
            &[],
        )
        .map_err(|error| error.to_string())?
        .l()
        .map_err(|error| error.to_string())?;
    if value.is_null() {
        return Err("application_report_unavailable".into());
    }
    env.get_string(&JString::from(value))
        .map(|value| value.to_string_lossy().into_owned())
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "android")]
pub fn request_android_storage_picker(app: &tauri::AppHandle) -> Result<(), String> {
    run_android_bridge(app, |env, activity| {
        env.call_method(activity, "requestMilanTreePicker", "()V", &[])
            .map_err(|_| "picker_error")?;
        Ok(())
    })
    .map_err(|error| match error.as_str() {
        "bridge_timeout" => "picker_timeout".into(),
        _ => "picker_error".into(),
    })
}
#[cfg(not(target_os = "android"))]
pub fn request_android_storage_picker(_app: &tauri::AppHandle) -> Result<(), String> {
    Err("unsupported_scope".into())
}

#[cfg(target_os = "android")]
fn android_string_call(
    app: &tauri::AppHandle,
    method: &str,
    id: Option<&str>,
) -> Result<Option<String>, String> {
    with_android_activity(app, |env, activity| {
        use jni::objects::{JObject, JString, JValue};
        let value = if let Some(id) = id {
            let arg = JObject::from(env.new_string(id).map_err(|_| "bridge_error")?);
            env.call_method(
                activity,
                method,
                "(Ljava/lang/String;)Ljava/lang/String;",
                &[JValue::Object(&arg)],
            )
        } else {
            env.call_method(activity, method, "()Ljava/lang/String;", &[])
        }
        .map_err(|_| "bridge_error")?
        .l()
        .map_err(|_| "bridge_error")?;
        if value.is_null() {
            return Ok(None);
        }
        env.get_string(&JString::from(value))
            .map(|s| Some(s.to_string_lossy().into_owned()))
            .map_err(|_| "bridge_error".into())
    })
}
#[cfg(target_os = "android")]
pub fn take_android_storage_picker_result(
    app: &tauri::AppHandle,
) -> Result<Option<String>, String> {
    android_string_call(app, "takeMilanTreePickerResult", None)
}
#[cfg(not(target_os = "android"))]
pub fn take_android_storage_picker_result(
    _app: &tauri::AppHandle,
) -> Result<Option<String>, String> {
    Err("unsupported_scope".into())
}

#[cfg(target_os = "android")]
pub fn android_storage_progress(
    app: &tauri::AppHandle,
    id: &str,
) -> Result<Option<String>, String> {
    android_string_call(app, "getMilanStorageProgress", Some(id))
}
#[cfg(not(target_os = "android"))]
pub fn android_storage_progress(
    _app: &tauri::AppHandle,
    _id: &str,
) -> Result<Option<String>, String> {
    Ok(None)
}

#[cfg(target_os = "android")]
fn android_job_call(app: &tauri::AppHandle, id: &str, method: &str) -> Result<(), String> {
    with_android_activity(app, |env, activity| {
        let arg = jni::objects::JObject::from(env.new_string(id).map_err(|_| "bridge_error")?);
        env.call_method(
            activity,
            method,
            "(Ljava/lang/String;)V",
            &[jni::objects::JValue::Object(&arg)],
        )
        .map_err(|_| "bridge_error")?;
        Ok(())
    })
}
#[cfg(target_os = "android")]
pub fn prepare_android_storage_scan(app: &tauri::AppHandle, id: &str) -> Result<(), String> {
    android_job_call(app, id, "prepareMilanStorageScan")
}
#[cfg(not(target_os = "android"))]
pub fn prepare_android_storage_scan(_app: &tauri::AppHandle, _id: &str) -> Result<(), String> {
    Err("unsupported_scope".into())
}

#[cfg(target_os = "android")]
pub fn release_android_storage_scan(app: &tauri::AppHandle, id: &str) -> Result<(), String> {
    android_job_call(app, id, "releaseMilanStorageScan")
}
#[cfg(not(target_os = "android"))]
pub fn release_android_storage_scan(_app: &tauri::AppHandle, _id: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "android")]
pub fn cancel_android_storage_scan(app: &tauri::AppHandle, id: &str) -> Result<(), String> {
    android_job_call(app, id, "cancelMilanStorageScan")
}
#[cfg(not(target_os = "android"))]
pub fn cancel_android_storage_scan(_app: &tauri::AppHandle, _id: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "android")]
pub fn scan_android_storage(
    app: &tauri::AppHandle,
    id: &str,
    uri: &str,
    top_n: usize,
    search: Option<&crate::file_search::Query>,
) -> Result<String, String> {
    let search = crate::file_search::Query::android_payload(search)?;
    with_android_activity(app, |env, activity| {
        use jni::objects::{JObject, JString, JValue};
        let id = JObject::from(env.new_string(id).map_err(|_| "bridge_error")?);
        let uri = JObject::from(env.new_string(uri).map_err(|_| "bridge_error")?);
        let search = JObject::from(env.new_string(&search).map_err(|_| "bridge_error")?);
        let value = env
            .call_method(
                activity,
                "scanMilanTree",
                "(Ljava/lang/String;Ljava/lang/String;ILjava/lang/String;)Ljava/lang/String;",
                &[
                    JValue::Object(&id),
                    JValue::Object(&uri),
                    JValue::Int(top_n as i32),
                    JValue::Object(&search),
                ],
            )
            .map_err(|_| "provider_error")?
            .l()
            .map_err(|_| "provider_error")?;
        if value.is_null() {
            return Err("provider_error".into());
        }
        env.get_string(&JString::from(value))
            .map(|s| s.to_string_lossy().into_owned())
            .map_err(|_| "provider_error".into())
    })
}
#[cfg(not(target_os = "android"))]
pub fn scan_android_storage(
    _app: &tauri::AppHandle,
    _id: &str,
    _uri: &str,
    _top_n: usize,
    _search: Option<&crate::file_search::Query>,
) -> Result<String, String> {
    Err("unsupported_scope".into())
}

#[cfg(target_os = "android")]
fn with_android_activity<T>(
    app: &tauri::AppHandle,
    callback: impl FnOnce(&mut jni::JNIEnv<'_>, &jni::objects::JObject<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let (vm, activity) = run_android_bridge(app, |env, activity| {
        let vm = env.get_java_vm().map_err(|_| "bridge_error")?;
        let activity = env.new_global_ref(activity).map_err(|_| "bridge_error")?;
        Ok((vm, activity))
    })?;
    let mut env = vm.attach_current_thread().map_err(|_| "bridge_error")?;
    android_jni_call(&mut env, |env| callback(env, activity.as_obj()))
}

#[cfg(target_os = "android")]
fn read_android_device_info(env: &mut jni::JNIEnv<'_>) -> Result<DeviceInfo, String> {
    use jni::JNIEnv;

    fn static_string(env: &mut JNIEnv<'_>, class: &str, field: &str) -> Result<String, String> {
        let value = env
            .get_static_field(class, field, "Ljava/lang/String;")
            .map_err(|error| error.to_string())?
            .l()
            .map_err(|error| error.to_string())?;
        if value.is_null() {
            return Err(format!("Android field {class}.{field} is unavailable"));
        }
        env.get_string(&jni::objects::JString::from(value))
            .map(|value| value.to_string_lossy().into_owned())
            .map_err(|error| error.to_string())
    }

    let api_level = env
        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
        .map_err(|error| error.to_string())?
        .i()
        .map_err(|error| error.to_string())? as u32;
    let abis = env
        .get_static_field("android/os/Build", "SUPPORTED_ABIS", "[Ljava/lang/String;")
        .map_err(|error| error.to_string())?
        .l()
        .map_err(|error| error.to_string())?;
    let abi_array = jni::objects::JObjectArray::from(abis);
    let mut supported_abis = Vec::new();
    for index in 0..env
        .get_array_length(&abi_array)
        .map_err(|error| error.to_string())?
    {
        let value = env
            .get_object_array_element(&abi_array, index)
            .map_err(|error| error.to_string())?;
        supported_abis.push(
            env.get_string(&jni::objects::JString::from(value))
                .map_err(|error| error.to_string())?
                .to_string_lossy()
                .into_owned(),
        );
    }
    let architecture = std::env::consts::ARCH.to_string();
    Ok(DeviceInfo {
        manufacturer: Metric::available(static_string(env, "android/os/Build", "MANUFACTURER")?),
        brand: Metric::available(static_string(env, "android/os/Build", "BRAND")?),
        model: Metric::available(static_string(env, "android/os/Build", "MODEL")?),
        android_version: Metric::available(static_string(
            env,
            "android/os/Build$VERSION",
            "RELEASE",
        )?),
        android_api_level: Metric::available(api_level),
        supported_abis: if supported_abis.is_empty() {
            Metric::unavailable("Android did not report a supported ABI")
        } else {
            Metric::available(supported_abis)
        },
        cpu_architecture: Metric::available(architecture),
    })
}

#[cfg(target_os = "android")]
fn read_android_storage(env: &mut jni::JNIEnv<'_>) -> Result<StorageVolume, String> {
    use jni::objects::JValue;

    let data_dir = env
        .call_static_method(
            "android/os/Environment",
            "getDataDirectory",
            "()Ljava/io/File;",
            &[],
        )
        .and_then(|value| value.l())
        .map_err(|_| "storage_unavailable")?;
    let path = env
        .call_method(data_dir, "getPath", "()Ljava/lang/String;", &[])
        .and_then(|value| value.l())
        .map_err(|_| "storage_unavailable")?;
    let stats = env
        .new_object(
            "android/os/StatFs",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&path)],
        )
        .map_err(|_| "storage_unavailable")?;
    let total = env
        .call_method(&stats, "getTotalBytes", "()J", &[])
        .and_then(|value| value.j())
        .map_err(|_| "storage_unavailable")?;
    let available = env
        .call_method(&stats, "getAvailableBytes", "()J", &[])
        .and_then(|value| value.j())
        .map_err(|_| "storage_unavailable")?;
    if total <= 0 || !(0..=total).contains(&available) {
        return Err("storage_unavailable".into());
    }

    Ok(StorageVolume {
        name: Metric::available("Internal storage".into()),
        mount_point: Metric::unavailable("Android data directory is not a mount identifier"),
        total_bytes: Metric::available(total as u64),
        available_bytes: Metric::available(available as u64),
    })
}

#[cfg(target_os = "android")]
fn read_android_battery_info(
    env: &mut jni::JNIEnv<'_>,
    activity: &jni::objects::JObject<'_>,
) -> Result<BatteryInfo, String> {
    use jni::{
        JNIEnv,
        objects::{JObject, JValue},
    };

    fn extra_int(
        env: &mut JNIEnv<'_>,
        intent: &JObject<'_>,
        key: &str,
        default: i32,
    ) -> Result<i32, String> {
        let key = env.new_string(key).map_err(|error| error.to_string())?;
        env.call_method(
            intent,
            "getIntExtra",
            "(Ljava/lang/String;I)I",
            &[JValue::Object(&JObject::from(key)), JValue::Int(default)],
        )
        .map_err(|error| error.to_string())?
        .i()
        .map_err(|error| error.to_string())
    }

    fn extra_bool(
        env: &mut JNIEnv<'_>,
        intent: &JObject<'_>,
        key: &str,
        default: bool,
    ) -> Result<bool, String> {
        let key = env.new_string(key).map_err(|error| error.to_string())?;
        env.call_method(
            intent,
            "getBooleanExtra",
            "(Ljava/lang/String;Z)Z",
            &[
                JValue::Object(&JObject::from(key)),
                JValue::Bool(if default { 1 } else { 0 }),
            ],
        )
        .map_err(|error| error.to_string())?
        .z()
        .map_err(|error| error.to_string())
    }

    let action = env
        .new_string("android.intent.action.BATTERY_CHANGED")
        .map_err(|error| error.to_string())?;
    let filter = env
        .new_object(
            "android/content/IntentFilter",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&JObject::from(action))],
        )
        .map_err(|error| error.to_string())?;
    let null_receiver = JObject::null();
    let intent = env
        .call_method(
            activity,
            "registerReceiver",
            "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;",
            &[JValue::Object(&null_receiver), JValue::Object(&filter)],
        )
        .map_err(|error| error.to_string())?
        .l()
        .map_err(|error| error.to_string())?;
    if intent.is_null() {
        return Err("Android battery broadcast is unavailable".to_string());
    }

    let present = extra_bool(env, &intent, "present", false)?;
    let level = extra_int(env, &intent, "level", -1)?;
    let scale = extra_int(env, &intent, "scale", -1)?;
    let status = extra_int(env, &intent, "status", -1)?;
    let plugged = extra_int(env, &intent, "plugged", -1)?;
    let temperature = extra_int(env, &intent, "temperature", -1)?;
    let voltage = extra_int(env, &intent, "voltage", -1)?;
    let health = extra_int(env, &intent, "health", -1)?;
    let level_percent = normalize_battery_level(level, scale);
    let charging_status = match status {
        2 => Metric::available("charging".to_string()),
        3 => Metric::available("not_charging".to_string()),
        4 => Metric::available("discharging".to_string()),
        5 => Metric::available("full".to_string()),
        1 => Metric::available("unknown".to_string()),
        _ => Metric::unavailable("Android did not report battery status"),
    };
    let charging_source = match plugged {
        1 => Metric::available("ac".to_string()),
        2 => Metric::available("usb".to_string()),
        4 => Metric::available("wireless".to_string()),
        8 => Metric::available("dock".to_string()),
        0 => Metric::available("none".to_string()),
        _ => Metric::unavailable("Android did not report charging source"),
    };
    let health_status = match health {
        1 => Metric::available("unknown".to_string()),
        2 => Metric::available("good".to_string()),
        3 => Metric::available("overheat".to_string()),
        4 => Metric::available("dead".to_string()),
        5 => Metric::available("over_voltage".to_string()),
        6 => Metric::available("unspecified_failure".to_string()),
        7 => Metric::available("cold".to_string()),
        _ => Metric::unavailable("Android did not report battery health"),
    };
    let charge_counter_uah =
        android_jni_call(env, |env| Ok(read_android_charge_counter(env, activity)))
            .unwrap_or_else(|_| Metric::unavailable("Android BatteryManager is unavailable"));
    Ok(BatteryInfo {
        present: Metric::available(present),
        level_percent,
        charging_status,
        charging_source,
        health_status,
        charge_counter_uah,
        temperature_celsius: if temperature >= 0 {
            Metric::available(temperature as f32 / 10.0)
        } else {
            Metric::unavailable("Android did not report battery temperature")
        },
        voltage_millivolts: if voltage >= 0 {
            Metric::available(voltage as u32)
        } else {
            Metric::unavailable("Android did not report battery voltage")
        },
    })
}

#[cfg(target_os = "android")]
fn read_android_charge_counter(
    env: &mut jni::JNIEnv<'_>,
    activity: &jni::objects::JObject<'_>,
) -> Metric<i64> {
    use jni::objects::{JObject, JValue};

    let service_name = match env.new_string("batterymanager") {
        Ok(value) => value,
        Err(_) => return Metric::unavailable("Android BatteryManager is unavailable"),
    };
    let service = match env
        .call_method(
            activity,
            "getSystemService",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            &[JValue::Object(&JObject::from(service_name))],
        )
        .and_then(|value| value.l())
    {
        Ok(value) if !value.is_null() => value,
        _ => return Metric::unavailable("Android BatteryManager is unavailable"),
    };
    match env
        .call_method(&service, "getIntProperty", "(I)I", &[JValue::Int(1)])
        .and_then(|value| value.i())
    {
        Ok(value) if value >= 0 => Metric::available(i64::from(value)),
        _ => Metric::unavailable("Android did not report charge counter"),
    }
}

#[cfg(windows)]
fn collect_gpu_info() -> GpuInfo {
    use crate::domain::GpuAdapter;
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_ERROR_NOT_FOUND, IDXGIFactory1,
    };

    let factory = match unsafe { CreateDXGIFactory1::<IDXGIFactory1>() } {
        Ok(factory) => factory,
        Err(error) => {
            return GpuInfo {
                status: MetricStatus::Error,
                adapters: Vec::new(),
                reason: Some(format!("DXGI factory creation failed: {error}")),
            };
        }
    };
    let mut adapters = Vec::new();
    let mut index = 0;
    loop {
        let adapter = match unsafe { factory.EnumAdapters1(index) } {
            Ok(adapter) => adapter,
            Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(error) => {
                return GpuInfo {
                    status: MetricStatus::Error,
                    adapters,
                    reason: Some(format!("DXGI adapter enumeration failed: {error}")),
                };
            }
        };
        let description = match unsafe { adapter.GetDesc1() } {
            Ok(description) => description,
            Err(error) => {
                return GpuInfo {
                    status: MetricStatus::Error,
                    adapters,
                    reason: Some(format!("DXGI adapter description failed: {error}")),
                };
            }
        };
        let name = String::from_utf16_lossy(&description.Description)
            .trim_end_matches('\0')
            .to_string();
        let software = (description.Flags as i32 & DXGI_ADAPTER_FLAG_SOFTWARE.0) != 0;
        let dedicated_memory_bytes = if description.DedicatedVideoMemory > 0 {
            Metric::available(description.DedicatedVideoMemory as u64)
        } else {
            Metric::unavailable("DXGI did not report dedicated video memory")
        };
        adapters.push(GpuAdapter {
            name: metric_string(Some(name)),
            dedicated_memory_bytes,
            usage_percent: Metric::unavailable(
                "GPU usage is not exposed by this DXGI adapter query",
            ),
            software,
        });
        index += 1;
    }
    if adapters.is_empty() {
        GpuInfo {
            status: MetricStatus::Unavailable,
            adapters,
            reason: Some("No DXGI adapters were reported".to_string()),
        }
    } else {
        GpuInfo {
            status: MetricStatus::Available,
            adapters,
            reason: None,
        }
    }
}

#[cfg(not(windows))]
fn collect_gpu_info() -> GpuInfo {
    GpuInfo {
        status: MetricStatus::Unsupported,
        adapters: Vec::new(),
        reason: Some("GPU enumeration is supported only by the Windows DXGI adapter".to_string()),
    }
}

fn metric_string(value: Option<String>) -> Metric<String> {
    value
        .filter(|value| !value.trim().is_empty())
        .map(Metric::available)
        .unwrap_or_else(|| Metric::unavailable("value is unavailable"))
}

#[cfg(any(target_os = "android", test))]
fn normalize_battery_level(level: i32, scale: i32) -> Metric<f32> {
    if level < 0 || scale <= 0 || level > scale {
        return Metric::unavailable("Android did not report a valid battery level");
    }
    Metric::available((level as f32 / scale as f32) * 100.0)
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::{normalize_battery_level, normalize_process_cpu};
    use crate::domain::MetricStatus;

    #[cfg(not(target_os = "android"))]
    #[test]
    fn process_cpu_is_normalized_to_total_system_capacity() {
        assert_eq!(normalize_process_cpu(400.0, 4.0).value, Some(100.0));
    }

    #[cfg(not(target_os = "android"))]
    #[test]
    fn invalid_process_cpu_stays_unavailable() {
        assert!(matches!(
            normalize_process_cpu(f32::NAN, 4.0).status,
            MetricStatus::Unavailable
        ));
        assert!(matches!(
            normalize_process_cpu(10.0, 0.0).status,
            MetricStatus::Unavailable
        ));
    }

    #[test]
    fn battery_level_rejects_invalid_android_broadcast_values() {
        assert_eq!(normalize_battery_level(50, 100).value, Some(50.0));
        assert!(matches!(
            normalize_battery_level(101, 100).status,
            MetricStatus::Unavailable
        ));
        assert!(matches!(
            normalize_battery_level(-1, 100).status,
            MetricStatus::Unavailable
        ));
        assert!(matches!(
            normalize_battery_level(1, 0).status,
            MetricStatus::Unavailable
        ));
    }

    #[cfg(windows)]
    use super::collect_system_snapshot;

    #[cfg(windows)]
    #[test]
    fn collects_a_real_snapshot_without_mutation() {
        let snapshot = collect_system_snapshot().expect("system snapshot should be readable");
        assert!(snapshot.collected_at_ms > 0);
        assert!(snapshot.cpu.logical_threads.value.unwrap_or_default() > 0);
        assert!(snapshot.memory.total_bytes.value.unwrap_or_default() > 0);
        println!("GPU adapters reported: {}", snapshot.gpu.adapters.len());
        for adapter in snapshot.gpu.adapters {
            println!("GPU: {:?}", adapter.name.value);
        }
    }
}
