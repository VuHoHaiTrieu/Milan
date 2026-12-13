use serde::{Deserialize, Serialize};

use crate::domain::DiagnosticReport;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssistantRequest {
    pub query: String,
    pub language: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AssistantResponseStatus {
    Answered,
    ClarificationRequired,
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantResponse {
    pub schema_version: u16,
    pub status: AssistantResponseStatus,
    pub action_id: Option<String>,
    pub title: String,
    pub explanation: String,
    pub evidence: Vec<String>,
    pub related_view: Option<String>,
    pub safety_classification: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Intent {
    Health,
    Cpu,
    Memory,
    Battery,
    Storage,
    Network,
    Processes,
    Applications,
}

pub fn respond(request: AssistantRequest, report: &DiagnosticReport) -> AssistantResponse {
    if !is_supported_language(&request.language) {
        return unsupported(false, "unsupported_language");
    }
    let language = request.language == "vi";
    let query = request.query.trim();
    if query.is_empty() {
        return clarification(language, "empty_query");
    }
    if query.len() > 512 {
        return unsupported(language, "query_too_long");
    }
    if contains_mutation_request(query) {
        return unsupported(language, "mutation_not_available");
    }
    let Some(intent) = classify_query(query) else {
        return clarification(language, "intent_not_specific");
    };
    let (action_id, related_view, title) = intent_metadata(intent, language);
    let mut evidence = vec![
        format!(
            "{}: {}",
            if language {
                "Trạng thái"
            } else {
                "Health status"
            },
            health_status_name(&report.health.status)
        ),
        format!(
            "{}: {}%",
            if language {
                "Độ phủ dữ liệu"
            } else {
                "Data coverage"
            },
            report.health.coverage_percent
        ),
    ];
    evidence.extend(
        report
            .recommendations
            .iter()
            .take(3)
            .map(|item| format!("{}: {}", item.title, item.evidence)),
    );
    if report_is_stale(report.generated_at_ms, current_time_ms()) {
        evidence.push(if language {
            "diagnostic_data_stale: cần làm mới dữ liệu".into()
        } else {
            "diagnostic_data_stale: refresh is recommended".into()
        });
    }
    AssistantResponse {
        schema_version: 1,
        status: AssistantResponseStatus::Answered,
        action_id: Some(action_id.into()),
        title,
        explanation: explanation(intent, language),
        evidence,
        related_view: Some(related_view.into()),
        safety_classification: "readOnlyGuidance".into(),
    }
}

fn current_time_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

pub fn is_supported_language(language: &str) -> bool {
    matches!(language, "vi" | "en")
}

pub fn report_is_stale(generated_at_ms: u128, now_ms: u128) -> bool {
    now_ms.saturating_sub(generated_at_ms) > 15_000
}

fn classify_query(query: &str) -> Option<Intent> {
    let normalized = query.to_lowercase();
    if normalized.contains("what is happening") || normalized.contains("health") {
        return Some(Intent::Health);
    }
    let terms = [
        (Intent::Battery, ["battery", "pin", "sạc"].as_slice()),
        (Intent::Memory, ["ram", "memory", "bộ nhớ"].as_slice()),
        (Intent::Cpu, ["cpu", "processor", "bộ xử lý"].as_slice()),
        (
            Intent::Storage,
            ["storage", "disk", "drive", "lưu trữ", "ổ đĩa"].as_slice(),
        ),
        (
            Intent::Network,
            ["network", "mạng", "throughput"].as_slice(),
        ),
        (Intent::Processes, ["process", "tiến trình"].as_slice()),
        (
            Intent::Applications,
            ["application", "app", "ứng dụng"].as_slice(),
        ),
        (
            Intent::Health,
            ["health", "problem", "issue", "vấn đề", "sức khỏe"].as_slice(),
        ),
    ];
    terms
        .into_iter()
        .find(|(_, needles)| needles.iter().any(|needle| normalized.contains(needle)))
        .map(|(intent, _)| intent)
}

fn contains_mutation_request(query: &str) -> bool {
    let normalized = query.to_lowercase();
    [
        "delete",
        "remove",
        "uninstall",
        "kill",
        "stop process",
        "xóa",
        "xoá",
        "gỡ cài đặt",
        "dừng tiến trình",
    ]
    .iter()
    .any(|term| normalized.contains(term))
}

fn intent_metadata(intent: Intent, language: bool) -> (&'static str, &'static str, String) {
    match intent {
        Intent::Health => (
            "system.health.read",
            "overview",
            if language {
                "Sức khỏe thiết bị"
            } else {
                "Device health"
            }
            .into(),
        ),
        Intent::Cpu => (
            "system.cpu.read",
            "resources",
            if language {
                "CPU hiện tại"
            } else {
                "Current CPU"
            }
            .into(),
        ),
        Intent::Memory => (
            "system.memory.read",
            "resources",
            if language {
                "RAM hiện tại"
            } else {
                "Current memory"
            }
            .into(),
        ),
        Intent::Battery => (
            "system.battery.read",
            "battery",
            if language {
                "Pin hiện tại"
            } else {
                "Current battery"
            }
            .into(),
        ),
        Intent::Storage => (
            "system.storage.read",
            "storage",
            if language {
                "Lưu trữ hiện tại"
            } else {
                "Current storage"
            }
            .into(),
        ),
        Intent::Network => (
            "system.network.read",
            "resources",
            if language {
                "Mạng hiện tại"
            } else {
                "Current network"
            }
            .into(),
        ),
        Intent::Processes => (
            "system.processes.read",
            "resources",
            if language {
                "Tiến trình hiện tại"
            } else {
                "Current processes"
            }
            .into(),
        ),
        Intent::Applications => (
            "system.applications.read",
            "applications",
            if language {
                "Ứng dụng đã quan sát"
            } else {
                "Observed applications"
            }
            .into(),
        ),
    }
}

fn explanation(intent: Intent, language: bool) -> String {
    let subject = match intent {
        Intent::Health => {
            if language {
                "sức khỏe thiết bị"
            } else {
                "device health"
            }
        }
        Intent::Cpu => "CPU",
        Intent::Memory => {
            if language {
                "RAM"
            } else {
                "memory"
            }
        }
        Intent::Battery => {
            if language {
                "pin"
            } else {
                "battery"
            }
        }
        Intent::Storage => {
            if language {
                "lưu trữ"
            } else {
                "storage"
            }
        }
        Intent::Network => {
            if language {
                "mạng"
            } else {
                "network"
            }
        }
        Intent::Processes => {
            if language {
                "tiến trình"
            } else {
                "processes"
            }
        }
        Intent::Applications => {
            if language {
                "ứng dụng"
            } else {
                "applications"
            }
        }
    };
    if language {
        format!("Đây là tóm tắt chỉ-đọc dựa trên bằng chứng hiện có về {subject}.")
    } else {
        format!("This is a read-only summary based on current evidence about {subject}.")
    }
}

fn health_status_name(status: &crate::domain::HealthStatus) -> &'static str {
    match status {
        crate::domain::HealthStatus::Healthy => "healthy",
        crate::domain::HealthStatus::AttentionRequired => "attentionRequired",
        crate::domain::HealthStatus::Warning => "warning",
        crate::domain::HealthStatus::Critical => "critical",
        crate::domain::HealthStatus::Unknown => "unknown",
        crate::domain::HealthStatus::InsufficientData => "insufficientData",
    }
}

fn clarification(language: bool, reason: &str) -> AssistantResponse {
    AssistantResponse {
        schema_version: 1,
        status: AssistantResponseStatus::ClarificationRequired,
        action_id: None,
        title: if language {
            "Cần làm rõ yêu cầu"
        } else {
            "Clarification needed"
        }
        .into(),
        explanation: if language {
            "Hãy hỏi cụ thể về CPU, RAM, pin, lưu trữ, mạng, tiến trình hoặc ứng dụng.".into()
        } else {
            "Ask specifically about CPU, memory, battery, storage, network, processes or applications.".into()
        },
        evidence: vec![reason.into()],
        related_view: Some("overview".into()),
        safety_classification: "readOnlyGuidance".into(),
    }
}

fn unsupported(language: bool, reason: &str) -> AssistantResponse {
    AssistantResponse {
        schema_version: 1,
        status: AssistantResponseStatus::Unsupported,
        action_id: None,
        title: if language {
            "Thao tác không được hỗ trợ"
        } else {
            "Operation unsupported"
        }
        .into(),
        explanation: if language {
            "Assistant chỉ cung cấp thông tin chỉ-đọc và không thực hiện thay đổi hệ thống.".into()
        } else {
            "The assistant provides read-only information and does not change the system.".into()
        },
        evidence: vec![reason.into()],
        related_view: Some("overview".into()),
        safety_classification: "readOnlyGuidance".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_supported_bilingual_intents() {
        assert_eq!(classify_query("Tại sao RAM cao?"), Some(Intent::Memory));
        assert_eq!(classify_query("battery status"), Some(Intent::Battery));
        assert_eq!(classify_query("what is happening?"), Some(Intent::Health));
    }

    #[test]
    fn rejects_mutation_and_ambiguous_requests() {
        assert!(contains_mutation_request("xóa file rác"));
        assert!(classify_query("help me").is_none());
    }

    #[test]
    fn rejects_unknown_language_and_marks_old_reports_stale() {
        assert!(!is_supported_language("fr"));
        assert!(is_supported_language("vi"));
        assert!(report_is_stale(1_000, 16_001));
        assert!(!report_is_stale(1_000, 16_000));
    }
}
