use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::domain::{
    CapabilityStatus, Metric, MetricStatus, PlatformCapability, ResourceReport, ResourceSample,
};

const MAX_HISTORY: usize = 60;
struct State {
    previous_at_ms: Option<u128>,
    network: HashMap<String, (u64, u64)>,
    disks: HashMap<String, (u64, u64)>,
    history: Vec<ResourceSample>,
}
static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| {
        Mutex::new(State {
            previous_at_ms: None,
            network: HashMap::new(),
            disks: HashMap::new(),
            history: Vec::with_capacity(MAX_HISTORY),
        })
    })
}

fn rate(current: u64, previous: Option<u64>, elapsed_ms: u128) -> Metric<f64> {
    let Some(previous) = previous else {
        return Metric::unavailable("first sample has no counter delta");
    };
    if elapsed_ms == 0 {
        return Metric::unavailable("sample elapsed time is zero");
    }
    if current < previous {
        return Metric::unavailable("counter reset or overflow detected");
    }
    Metric::available((current - previous) as f64 * 1000.0 / elapsed_ms as f64)
}

fn capability(
    id: &str,
    status: MetricStatus,
    reason: Option<String>,
    evidence: &str,
) -> PlatformCapability {
    let status = match status {
        MetricStatus::Available => CapabilityStatus::Supported,
        MetricStatus::PartiallySupported => CapabilityStatus::PartiallySupported,
        MetricStatus::Unsupported => CapabilityStatus::Unsupported,
        MetricStatus::Error => CapabilityStatus::Error,
        MetricStatus::Unavailable => CapabilityStatus::Unavailable,
    };
    PlatformCapability {
        id: id.into(),
        status,
        evidence: evidence.into(),
        reason,
    }
}

pub fn collect(
    app: Option<&tauri::AppHandle>,
) -> Result<ResourceReport, crate::platform::PlatformError> {
    let snapshot = crate::platform::collect_system_snapshot_with_app(app)?;
    collect_with_snapshot(&snapshot)
}

pub(crate) fn collect_with_snapshot(
    snapshot: &crate::domain::DeviceSnapshot,
) -> Result<ResourceReport, crate::platform::PlatformError> {
    let network = crate::platform::collect_network_report()?;
    let disks = crate::platform::collect_disk_io_counters();
    let mut state = state()
        .lock()
        .map_err(|_| crate::platform::PlatformError::ClockUnavailable)?;
    let elapsed_ms = state
        .previous_at_ms
        .map(|at| snapshot.collected_at_ms.saturating_sub(at))
        .unwrap_or(0);
    let current_network: HashMap<_, _> = network
        .interfaces
        .iter()
        .map(|item| {
            (
                item.name.clone(),
                (
                    item.received_bytes.value.unwrap_or(0),
                    item.transmitted_bytes.value.unwrap_or(0),
                ),
            )
        })
        .collect();
    let mut receive = 0.0;
    let mut transmit = 0.0;
    let mut network_valid = false;
    for (name, (received, transmitted)) in &current_network {
        let previous = state.network.get(name).copied();
        let rx = rate(*received, previous.map(|v| v.0), elapsed_ms);
        let tx = rate(*transmitted, previous.map(|v| v.1), elapsed_ms);
        if let (Some(rx), Some(tx)) = (rx.value, tx.value)
            && rx.is_finite()
            && tx.is_finite()
        {
            receive += rx;
            transmit += tx;
            network_valid = true;
        }
    }
    let current_disks: HashMap<_, _> = disks
        .into_iter()
        .map(|(name, read, write)| (name, (read, write)))
        .collect();
    let mut read_rate = 0.0;
    let mut write_rate = 0.0;
    let mut disk_valid = false;
    for (name, (read, write)) in &current_disks {
        let previous = state.disks.get(name).copied();
        let rx = rate(*read, previous.map(|v| v.0), elapsed_ms);
        let tx = rate(*write, previous.map(|v| v.1), elapsed_ms);
        if let (Some(rx), Some(tx)) = (rx.value, tx.value)
            && rx.is_finite()
            && tx.is_finite()
        {
            read_rate += rx;
            write_rate += tx;
            disk_valid = true;
        }
    }
    state.previous_at_ms = Some(snapshot.collected_at_ms);
    state.network = current_network;
    state.disks = current_disks;
    let sample = ResourceSample {
        collected_at_ms: snapshot.collected_at_ms,
        cpu_usage_percent: snapshot.cpu.usage_percent.clone(),
        memory_usage_percent: match (
            snapshot.memory.used_bytes.value,
            snapshot.memory.total_bytes.value,
        ) {
            (Some(used), Some(total)) if total > 0 => {
                Metric::available(used as f32 * 100.0 / total as f32)
            }
            _ => Metric::unavailable("memory counters are unavailable"),
        },
        gpu_usage_percent: snapshot
            .gpu
            .adapters
            .first()
            .map(|gpu| gpu.usage_percent.clone())
            .unwrap_or_else(|| Metric::unavailable("GPU usage is unavailable")),
        disk_read_bytes_per_second: if disk_valid {
            Metric::available(read_rate)
        } else {
            Metric::unavailable("disk counter delta is unavailable")
        },
        disk_write_bytes_per_second: if disk_valid {
            Metric::available(write_rate)
        } else {
            Metric::unavailable("disk counter delta is unavailable")
        },
        network_receive_bytes_per_second: if network_valid {
            Metric::available(receive)
        } else {
            Metric::unavailable("network counter delta is unavailable")
        },
        network_transmit_bytes_per_second: if network_valid {
            Metric::available(transmit)
        } else {
            Metric::unavailable("network counter delta is unavailable")
        },
    };
    state.history.push(sample.clone());
    if state.history.len() > MAX_HISTORY {
        let remove = state.history.len() - MAX_HISTORY;
        state.history.drain(..remove);
    }
    let recommendations = if state.history.len() >= 3
        && state.history.iter().rev().take(3).all(|item| {
            item.cpu_usage_percent
                .value
                .is_some_and(|value| value >= 90.0)
        }) {
        vec![
            "CPU pressure was sustained across the latest three samples; review active workloads."
                .into(),
        ]
    } else {
        Vec::new()
    };
    let capabilities = vec![
        capability(
            "cpu",
            sample.cpu_usage_percent.status.clone(),
            sample.cpu_usage_percent.reason.clone(),
            "CPU usage samples",
        ),
        capability(
            "memory",
            sample.memory_usage_percent.status.clone(),
            sample.memory_usage_percent.reason.clone(),
            "RAM usage derived from real counters",
        ),
        capability(
            "network-throughput",
            sample.network_receive_bytes_per_second.status.clone(),
            sample.network_receive_bytes_per_second.reason.clone(),
            "Rates derived from interface counter deltas",
        ),
        capability(
            "disk-throughput",
            sample.disk_read_bytes_per_second.status.clone(),
            sample.disk_read_bytes_per_second.reason.clone(),
            "Rates derived from disk counter deltas",
        ),
    ];
    Ok(ResourceReport {
        schema_version: 1,
        collected_at_ms: snapshot.collected_at_ms,
        sample,
        history: state.history.clone(),
        network,
        capabilities,
        recommendations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_sample_is_unavailable() {
        assert!(matches!(
            rate(10, None, 0).status,
            MetricStatus::Unavailable
        ));
    }
    #[test]
    fn reset_never_creates_negative_rate() {
        assert!(matches!(
            rate(5, Some(10), 1000).status,
            MetricStatus::Unavailable
        ));
    }
    #[test]
    fn variable_elapsed_time_is_used() {
        assert_eq!(rate(200, Some(100), 2000).value, Some(50.0));
    }
}
