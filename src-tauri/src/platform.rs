use std::{
    fmt, thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, RefreshKind, System};

use crate::domain::{
    CpuInfo, DeviceSnapshot, GpuAdapter, GpuInfo, MemoryInfo, Metric, MetricStatus,
    OperatingSystemInfo, StorageVolume,
};

#[derive(Debug)]
pub enum PlatformError {
    ClockUnavailable,
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClockUnavailable => write!(f, "system clock is unavailable"),
        }
    }
}

pub fn collect_system_snapshot() -> Result<DeviceSnapshot, PlatformError> {
    let mut system = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything()),
    );
    system.refresh_cpu_all();
    thread::sleep(Duration::from_millis(120));
    system.refresh_cpu_all();
    system.refresh_memory();

    let operating_system = OperatingSystemInfo {
        name: metric_string(System::name()),
        version: metric_string(System::long_os_version().or_else(System::os_version)),
        architecture: Metric::available(std::env::consts::ARCH.to_string()),
    };
    let cpu = CpuInfo {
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
    };
    let memory = MemoryInfo {
        total_bytes: Metric::available(system.total_memory()),
        used_bytes: Metric::available(system.used_memory()),
        available_bytes: Metric::available(system.available_memory()),
    };
    let disks = Disks::new_with_refreshed_list();
    let storage = disks
        .iter()
        .map(|disk| StorageVolume {
            name: metric_string(disk.name().to_str().map(str::to_owned)),
            mount_point: Metric::available(disk.mount_point().display().to_string()),
            total_bytes: Metric::available(disk.total_space()),
            available_bytes: Metric::available(disk.available_space()),
        })
        .collect();

    Ok(DeviceSnapshot {
        schema_version: 1,
        collected_at_ms: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| PlatformError::ClockUnavailable)?
            .as_millis(),
        operating_system,
        cpu,
        memory,
        gpu: collect_gpu_info(),
        storage,
    })
}

#[cfg(windows)]
fn collect_gpu_info() -> GpuInfo {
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

#[cfg(test)]
mod tests {
    use super::collect_system_snapshot;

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
