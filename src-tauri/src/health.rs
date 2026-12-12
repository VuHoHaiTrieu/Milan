use crate::domain::{
    CapabilityStatus, DeviceSnapshot, HealthAssessment, HealthFinding, Metric, PlatformCapability,
};

fn metric_capability<T>(id: &str, metric: &Metric<T>, evidence: &str) -> PlatformCapability {
    let (status, reason) = match metric.status {
        crate::domain::MetricStatus::Available => (CapabilityStatus::Supported, None),
        crate::domain::MetricStatus::Unsupported => {
            (CapabilityStatus::Unsupported, metric.reason.clone())
        }
        crate::domain::MetricStatus::Error => (CapabilityStatus::Error, metric.reason.clone()),
        crate::domain::MetricStatus::Unavailable => {
            (CapabilityStatus::Unavailable, metric.reason.clone())
        }
        crate::domain::MetricStatus::PartiallySupported => {
            (CapabilityStatus::PartiallySupported, metric.reason.clone())
        }
    };
    PlatformCapability {
        id: id.into(),
        status,
        evidence: evidence.into(),
        reason,
    }
}

pub fn capabilities(snapshot: &DeviceSnapshot) -> Vec<PlatformCapability> {
    vec![
        metric_capability(
            "os",
            &snapshot.operating_system.name,
            "Operating system name metric",
        ),
        metric_capability("cpu", &snapshot.cpu.usage_percent, "CPU usage metric"),
        metric_capability(
            "memory",
            &snapshot.memory.total_bytes,
            "Physical memory metric",
        ),
        PlatformCapability {
            id: "storage".into(),
            status: if snapshot.storage.is_empty() {
                CapabilityStatus::Unavailable
            } else {
                CapabilityStatus::Supported
            },
            evidence: format!("{} storage volume(s) enumerated", snapshot.storage.len()),
            reason: if snapshot.storage.is_empty() {
                Some("No storage volume was reported".into())
            } else {
                None
            },
        },
        PlatformCapability {
            id: "gpu".into(),
            status: match snapshot.gpu.status {
                crate::domain::MetricStatus::Available => CapabilityStatus::Supported,
                crate::domain::MetricStatus::Unsupported => CapabilityStatus::Unsupported,
                crate::domain::MetricStatus::Error => CapabilityStatus::Error,
                crate::domain::MetricStatus::Unavailable => CapabilityStatus::Unavailable,
                crate::domain::MetricStatus::PartiallySupported => {
                    CapabilityStatus::PartiallySupported
                }
            },
            evidence: format!(
                "{} graphics adapter(s) reported",
                snapshot.gpu.adapters.len()
            ),
            reason: snapshot.gpu.reason.clone(),
        },
        metric_capability(
            "battery",
            &snapshot.battery.level_percent,
            "Battery level metric",
        ),
        application_capability(),
    ]
}

fn application_capability() -> PlatformCapability {
    #[cfg(windows)]
    return PlatformCapability {
        id: "applications".into(),
        status: CapabilityStatus::Supported,
        evidence: "Windows uninstall registry metadata is read-only and bounded".into(),
        reason: None,
    };
    #[cfg(target_os = "android")]
    return PlatformCapability {
        id: "applications".into(),
        status: CapabilityStatus::PartiallySupported,
        evidence: "Android PackageManager is subject to package visibility rules".into(),
        reason: Some("Coverage depends on Android package visibility".into()),
    };
    #[cfg(not(any(windows, target_os = "android")))]
    PlatformCapability {
        id: "applications".into(),
        status: CapabilityStatus::Unsupported,
        evidence: "No application metadata adapter is available on this platform".into(),
        reason: Some("unsupported_platform".into()),
    }
}

pub fn assess(snapshot: &DeviceSnapshot) -> HealthAssessment {
    let mut findings = Vec::new();
    if let Some(usage) = snapshot.cpu.usage_percent.value
        && usage >= 90.0
    {
        findings.push(HealthFinding {
            id: "cpu-high-usage".into(),
            severity: "warning".into(),
            evidence: format!("CPU usage {:.1}%", usage),
            explanation: "CPU usage is currently high.".into(),
            suggested_action: Some("Review active workloads and sample again.".into()),
        });
    }
    if let (Some(used), Some(total)) = (
        snapshot.memory.used_bytes.value,
        snapshot.memory.total_bytes.value,
    ) && total > 0
        && (used as f64 / total as f64) >= 0.90
    {
        findings.push(HealthFinding {
            id: "memory-high-usage".into(),
            severity: "warning".into(),
            evidence: format!("Memory usage {:.1}%", used as f64 * 100.0 / total as f64),
            explanation: "Available physical memory is low.".into(),
            suggested_action: Some("Review active applications.".into()),
        });
    }
    if snapshot.battery.present.value != Some(false)
        && let Some(level) = snapshot.battery.level_percent.value
        && level <= 20.0
        && snapshot.battery.charging_source.value.as_deref() == Some("none")
    {
        findings.push(HealthFinding {
            id: "battery-low".into(),
            severity: "warning".into(),
            evidence: format!("Battery level {:.0}% and not connected to AC", level),
            explanation: "Battery level is low.".into(),
            suggested_action: Some("Connect AC power when practical.".into()),
        });
    }
    let available_metrics = [
        snapshot.cpu.usage_percent.value.is_some(),
        snapshot.memory.total_bytes.value.is_some(),
        !snapshot.storage.is_empty(),
    ];
    let coverage_percent = ((available_metrics.iter().filter(|value| **value).count() * 100)
        / available_metrics.len()) as u8;
    let recommendations = findings
        .iter()
        .filter_map(|finding| finding.suggested_action.clone())
        .collect();
    HealthAssessment {
        schema_version: 1,
        collected_at_ms: snapshot.collected_at_ms,
        coverage_percent,
        findings,
        recommendations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_metric_does_not_create_fake_health_finding() {
        let metric = Metric::<f32>::unavailable("not available");
        assert!(matches!(
            metric_capability("x", &metric, "test").status,
            CapabilityStatus::Unavailable
        ));
    }
}
