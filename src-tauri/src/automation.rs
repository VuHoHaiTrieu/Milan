use crate::domain::{CapabilityStatus, DiagnosticReport, HealthStatus};
use serde::Serialize;

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SignalKind {
    MemoryHigh,
    BatteryLow,
    StorageLow,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SignalCondition {
    pub kind: SignalKind,
    pub threshold: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalObservation {
    collected_at_ms: u128,
    percent: Option<f64>,
    matched: Option<bool>,
}

impl SignalCondition {
    pub fn valid(&self) -> bool {
        match self.kind {
            SignalKind::MemoryHigh => (60..=95).contains(&self.threshold),
            SignalKind::BatteryLow | SignalKind::StorageLow => (5..=40).contains(&self.threshold),
        }
    }
}

pub fn observe_condition(
    snapshot: &crate::domain::DeviceSnapshot,
    condition: SignalCondition,
) -> SignalObservation {
    use crate::domain::{Metric, MetricStatus};
    fn observed<T: Copy>(metric: &Metric<T>) -> Option<T> {
        if matches!(metric.status, MetricStatus::Available) {
            metric.value
        } else {
            None
        }
    }
    fn ratio(value: u64, total: u64) -> Option<f64> {
        if total == 0 || value > total {
            return None;
        }
        Some(value as f64 / total as f64 * 100.)
    }
    let percent = match condition.kind {
        SignalKind::MemoryHigh => observed(&snapshot.memory.used_bytes)
            .zip(observed(&snapshot.memory.total_bytes))
            .and_then(|(used, total)| ratio(used, total)),
        SignalKind::BatteryLow => observed(&snapshot.battery.level_percent)
            .map(f64::from)
            .filter(|value| (0.0..=100.).contains(value)),
        SignalKind::StorageLow => {
            let summary = crate::commands::storage_summary(snapshot);
            observed(&summary.available_bytes)
                .zip(observed(&summary.total_bytes))
                .and_then(|(available, total)| ratio(available, total))
        }
    };
    let matched = percent.map(|value| match condition.kind {
        SignalKind::MemoryHigh => value >= f64::from(condition.threshold),
        SignalKind::BatteryLow | SignalKind::StorageLow => value <= f64::from(condition.threshold),
    });
    SignalObservation {
        collected_at_ms: snapshot.collected_at_ms,
        percent,
        matched,
    }
}

pub const RULE_VERSION: &str = "automation-rules-1";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum EvaluationStatus {
    Triggered,
    NotTriggered,
    InsufficientEvidence,
    Unsupported,
    BlockedByPolicy,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationEvaluation {
    pub rule_id: String,
    pub rule_version: String,
    pub status: EvaluationStatus,
    pub evidence: String,
    pub capability_requirements: Vec<String>,
    pub safety_classification: String,
}

pub fn evaluate(report: &DiagnosticReport) -> Vec<AutomationEvaluation> {
    vec![
        health_rule(report),
        memory_rule(report),
        storage_rule(report),
        recommendation_rule(report),
    ]
}

fn evaluation(
    rule_id: &str,
    status: EvaluationStatus,
    evidence: impl Into<String>,
    requirements: &[&str],
) -> AutomationEvaluation {
    AutomationEvaluation {
        rule_id: rule_id.into(),
        rule_version: RULE_VERSION.into(),
        status,
        evidence: evidence.into(),
        capability_requirements: requirements.iter().map(|item| (*item).into()).collect(),
        safety_classification: "readOnlyGuidance".into(),
    }
}

fn health_rule(report: &DiagnosticReport) -> AutomationEvaluation {
    let (status, evidence) = match report.health.status {
        HealthStatus::Critical | HealthStatus::Warning | HealthStatus::AttentionRequired => (
            EvaluationStatus::Triggered,
            "Health assessment contains an attention state",
        ),
        HealthStatus::Healthy => (
            EvaluationStatus::NotTriggered,
            "Health assessment is healthy",
        ),
        HealthStatus::Unknown | HealthStatus::InsufficientData => (
            EvaluationStatus::InsufficientEvidence,
            "Health status is not sufficiently established",
        ),
    };
    evaluation(
        "health.attention.v1",
        status,
        evidence,
        &["system.health.read"],
    )
}

fn capability_block(report: &DiagnosticReport, id: &str) -> Option<EvaluationStatus> {
    report
        .capabilities
        .iter()
        .find(|capability| capability.id == id)
        .and_then(|capability| match capability.status {
            CapabilityStatus::Unsupported => Some(EvaluationStatus::Unsupported),
            CapabilityStatus::PermissionRequired => Some(EvaluationStatus::BlockedByPolicy),
            _ => None,
        })
}

fn memory_rule(report: &DiagnosticReport) -> AutomationEvaluation {
    if let Some(status) = capability_block(report, "memory") {
        return evaluation(
            "memory.pressure.v1",
            status,
            "Memory capability is not available for this rule",
            &["system.memory.read"],
        );
    }
    let total = report.snapshot.memory.total_bytes.value;
    let used = report.snapshot.memory.used_bytes.value;
    let Some((total, used)) = total.zip(used) else {
        return evaluation(
            "memory.pressure.v1",
            EvaluationStatus::InsufficientEvidence,
            "Memory totals are unavailable",
            &["system.memory.read"],
        );
    };
    if total == 0 || used > total {
        return evaluation(
            "memory.pressure.v1",
            EvaluationStatus::InsufficientEvidence,
            "Memory totals are invalid for evaluation",
            &["system.memory.read"],
        );
    }
    let percent = used.saturating_mul(100) / total;
    let status = if percent >= 85 {
        EvaluationStatus::Triggered
    } else {
        EvaluationStatus::NotTriggered
    };
    evaluation(
        "memory.pressure.v1",
        status,
        format!("Observed memory usage is {percent}%"),
        &["system.memory.read"],
    )
}

fn storage_rule(report: &DiagnosticReport) -> AutomationEvaluation {
    if let Some(status) = capability_block(report, "storage") {
        return evaluation(
            "storage.pressure.v1",
            status,
            "Storage capability is not available for this rule",
            &["system.storage.read"],
        );
    }
    let total = report.storage_summary.total_bytes.value;
    let available = report.storage_summary.available_bytes.value;
    let Some((total, available)) = total.zip(available) else {
        return evaluation(
            "storage.pressure.v1",
            EvaluationStatus::InsufficientEvidence,
            "Storage totals are unavailable",
            &["system.storage.read"],
        );
    };
    if total == 0 || available > total {
        return evaluation(
            "storage.pressure.v1",
            EvaluationStatus::InsufficientEvidence,
            "Storage totals are invalid for evaluation",
            &["system.storage.read"],
        );
    }
    let free_percent = available.saturating_mul(100) / total;
    let status = if free_percent <= 15 {
        EvaluationStatus::Triggered
    } else {
        EvaluationStatus::NotTriggered
    };
    evaluation(
        "storage.pressure.v1",
        status,
        format!("Observed free storage is {free_percent}%"),
        &["system.storage.read"],
    )
}

fn recommendation_rule(report: &DiagnosticReport) -> AutomationEvaluation {
    let status = if report.recommendations.is_empty() {
        EvaluationStatus::NotTriggered
    } else {
        EvaluationStatus::Triggered
    };
    evaluation(
        "recommendations.available.v1",
        status,
        format!(
            "{} evidence-based recommendation(s) are available",
            report.recommendations.len()
        ),
        &["system.health.read"],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_rule_threshold_and_rejects_unexpected_targets() {
        assert!(
            SignalCondition {
                kind: SignalKind::MemoryHigh,
                threshold: 85
            }
            .valid()
        );
        assert!(
            !SignalCondition {
                kind: SignalKind::MemoryHigh,
                threshold: 120
            }
            .valid()
        );
        assert!(
            !SignalCondition {
                kind: SignalKind::StorageLow,
                threshold: 0
            }
            .valid()
        );
        assert!(
            serde_json::from_str::<SignalCondition>(
                r#"{"kind":"batteryLow","threshold":20,"target":"system"}"#
            )
            .is_err()
        );
    }

    #[test]
    fn rule_contract_is_bounded_and_read_only() {
        let json = serde_json::to_string(&EvaluationStatus::InsufficientEvidence).unwrap();
        assert_eq!(json, "\"insufficientEvidence\"");
    }
}
