use std::sync::{Mutex, OnceLock};

use crate::domain::{
    BatteryInfo, BatteryReport, BatterySample, CapabilityStatus, MetricStatus, PlatformCapability,
};

const MAX_HISTORY: usize = 60;
static HISTORY: OnceLock<Mutex<Vec<BatterySample>>> = OnceLock::new();

fn history() -> &'static Mutex<Vec<BatterySample>> {
    HISTORY.get_or_init(|| Mutex::new(Vec::with_capacity(MAX_HISTORY)))
}

fn sample(at_ms: u128, battery: &BatteryInfo) -> BatterySample {
    BatterySample {
        collected_at_ms: at_ms,
        present: battery.present.clone(),
        level_percent: battery.level_percent.clone(),
        charging_status: battery.charging_status.clone(),
        charging_source: battery.charging_source.clone(),
        temperature_celsius: battery.temperature_celsius.clone(),
    }
}

fn capability(battery: &BatteryInfo) -> PlatformCapability {
    let (status, reason) = match battery.present.status {
        MetricStatus::Available if battery.present.value == Some(true) => {
            (CapabilityStatus::Supported, None)
        }
        MetricStatus::Available => (
            CapabilityStatus::Unavailable,
            Some("No battery reported".into()),
        ),
        MetricStatus::PartiallySupported => (
            CapabilityStatus::PartiallySupported,
            battery.present.reason.clone(),
        ),
        MetricStatus::Unsupported => (
            CapabilityStatus::Unsupported,
            battery.present.reason.clone(),
        ),
        MetricStatus::Error => (CapabilityStatus::Error, battery.present.reason.clone()),
        MetricStatus::Unavailable => (
            CapabilityStatus::Unavailable,
            battery.present.reason.clone(),
        ),
    };
    PlatformCapability {
        id: "battery".into(),
        status,
        evidence: "Battery adapter reported presence and power metrics".into(),
        reason,
    }
}

fn recommendations(battery: &BatteryInfo) -> Vec<String> {
    let Some(level) = battery.level_percent.value else {
        return Vec::new();
    };
    if level <= 20.0 && battery.charging_source.value.as_deref() == Some("none") {
        vec!["Battery level is low; connect AC power when practical.".into()]
    } else {
        Vec::new()
    }
}

pub fn report(
    app: Option<&tauri::AppHandle>,
) -> Result<BatteryReport, crate::platform::PlatformError> {
    let snapshot = crate::platform::collect_system_snapshot_with_app(app)?;
    let mut stored = history()
        .lock()
        .map_err(|_| crate::platform::PlatformError::ClockUnavailable)?;
    stored.push(sample(snapshot.collected_at_ms, &snapshot.battery));
    if stored.len() > MAX_HISTORY {
        let remove = stored.len() - MAX_HISTORY;
        stored.drain(..remove);
    }
    Ok(BatteryReport {
        schema_version: 1,
        collected_at_ms: snapshot.collected_at_ms,
        battery: snapshot.battery.clone(),
        history: stored.clone(),
        capabilities: vec![capability(&snapshot.battery)],
        recommendations: recommendations(&snapshot.battery),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Metric;

    fn absent() -> BatteryInfo {
        BatteryInfo {
            present: Metric::available(false),
            level_percent: Metric::unavailable("absent"),
            charging_status: Metric::unavailable("absent"),
            charging_source: Metric::unavailable("absent"),
            health_status: Metric::unavailable("absent"),
            charge_counter_uah: Metric::unavailable("absent"),
            temperature_celsius: Metric::unavailable("absent"),
            voltage_millivolts: Metric::unavailable("absent"),
        }
    }

    #[test]
    fn absent_battery_is_unavailable_without_recommendation() {
        let battery = absent();
        assert!(recommendations(&battery).is_empty());
        assert!(matches!(
            capability(&battery).status,
            CapabilityStatus::Unavailable
        ));
    }

    #[test]
    fn low_unplugged_battery_gets_evidence_based_recommendation() {
        let mut battery = absent();
        battery.present = Metric::available(true);
        battery.level_percent = Metric::available(20.0);
        battery.charging_source = Metric::available("none".into());
        assert_eq!(recommendations(&battery).len(), 1);
    }
}
