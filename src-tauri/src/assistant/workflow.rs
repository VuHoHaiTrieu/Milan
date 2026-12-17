use super::{
    ActionId, ActionPlan, ActionStep, Language, PlannedAction, StepStatus, message, normalize,
};
use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_EVIDENCE_AGE_MS: u128 = 60_000;

// This registry admits read adapters only. Its IDs are never accepted as executable input.
const PROFILE: [ActionId; 4] = [
    ActionId::Cpu,
    ActionId::Memory,
    ActionId::Capacity,
    ActionId::ApplicationStorage,
];

fn admits(action: ActionId) -> bool {
    PROFILE.contains(&action)
        || matches!(
            action,
            ActionId::Battery | ActionId::Network | ActionId::Processes
        )
}

pub(super) fn application_goal(query: &str) -> Option<String> {
    if query.len() > 180 || query.contains(['"', '`', '|', ':', '/', '\\', '<', '>', '=', '\n']) {
        return None;
    }
    let normalized = normalize(query);
    [
        "xac minh ung dung ",
        "tra cuu ung dung ",
        "identify installed app ",
        "look up installed app ",
    ]
    .iter()
    .find_map(|prefix| normalized.strip_prefix(prefix))
    .filter(|name| !name.is_empty() && !name.contains('|'))
    .map(str::to_owned)
}

pub(super) fn plan(query: &str, language: Language) -> Option<Result<ActionPlan, ()>> {
    let folded = normalize(query);
    let text = super::conversational_clause(&folded);
    let default_profile = matches!(
        text,
        "phan tich thiet bi"
            | "phan tich may tinh cua toi"
            | "vi sao may tinh cua toi cham"
            | "analyze my device"
            | "analyze my computer"
            | "diagnose my device"
            | "why is my computer slow"
    );
    let requested = ["phan tich ", "analyze "]
        .iter()
        .find_map(|prefix| text.strip_prefix(prefix))
        .or_else(|| {
            [" roi tom tat", " then summarize", " and then summarize"]
                .iter()
                .rev()
                .find_map(|suffix| text.strip_suffix(suffix))
        });
    if !default_profile && requested.is_none() {
        return None;
    }
    if query.len() > super::MAX_QUERY_BYTES
        || query.contains([
            '"', '\'', '`', '‘', '’', '“', '”', '<', '>', '=', '|', '/', '\\',
        ])
    {
        return Some(Err(()));
    }
    if default_profile {
        return Some(Ok(ActionPlan {
            language,
            actions: PROFILE
                .iter()
                .map(|&id| PlannedAction { id, target: None })
                .collect(),
        }));
    }
    let requested = requested?.replace('|', ",");
    Some(
        super::auto_route::read_plan(&requested, language)
            .map_err(|_| ())
            .and_then(|plan| {
                if plan.actions.iter().all(|step| admits(step.id)) {
                    Ok(plan)
                } else {
                    Err(())
                }
            }),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Verification {
    Verified,
    Partial,
    Missing,
    Rejected,
    Cancelled,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Evidence {
    id: usize,
    source: ActionId,
    scope: &'static str,
    observed_at_ms: Option<u128>,
    verification: Verification,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Finding {
    evidence_id: usize,
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Report {
    task_id: u64,
    depends_on: Vec<usize>,
    evidence: Vec<Evidence>,
    findings: Vec<Finding>,
    verification: Verification,
}

#[derive(Clone, Copy)]
pub(super) enum Signal {
    CpuHigh,
    MemoryHigh,
    LowVolume { available: u64, total: u64 },
}

fn clock_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis())
}

fn verify(expected: ActionId, step: Option<&ActionStep>, now: u128) -> Verification {
    let Some(step) = step else {
        return Verification::Missing;
    };
    if step.action_id != expected
        || step.preview.is_some()
        || step.native_preview.is_some()
        || step.task_preview.is_some()
    {
        return Verification::Rejected;
    }
    match step.status {
        StepStatus::Completed | StepStatus::Partial => {
            let current = step
                .collected_at_ms
                .is_some_and(|ts| ts > 0 && ts <= now && now - ts <= MAX_EVIDENCE_AGE_MS);
            if !current || step.evidence.iter().all(|line| line.trim().is_empty()) {
                Verification::Rejected
            } else if matches!(step.status, StepStatus::Partial) {
                Verification::Partial
            } else {
                Verification::Verified
            }
        }
        StepStatus::Cancelled => Verification::Cancelled,
        _ => Verification::Missing,
    }
}

pub(super) fn finish(
    language: Language,
    requested: &[ActionId],
    measured: super::AssistantResponse,
    signal: impl Fn(ActionId) -> Option<Signal>,
) -> super::AssistantResponse {
    static NEXT_TASK: AtomicU64 = AtomicU64::new(1);
    summarize(
        language,
        requested,
        measured,
        signal,
        clock_ms(),
        NEXT_TASK.fetch_add(1, Ordering::Relaxed),
    )
}

fn summarize(
    language: Language,
    requested: &[ActionId],
    measured: super::AssistantResponse,
    signal: impl Fn(ActionId) -> Option<Signal>,
    now: u128,
    task_id: u64,
) -> super::AssistantResponse {
    let mut findings = Vec::new();
    let evidence: Vec<_> = requested.iter().enumerate().map(|(index, &source)| {
        let step = measured.steps.get(index);
        let verification = verify(source, step, now);
        let id = index + 1;
        if verification == Verification::Verified && let Some(signal) = signal(source) {
            findings.push(Finding { evidence_id: id, text: match signal {
                Signal::CpuHigh => language.text("CPU đang dùng ít nhất 90%. Hãy đo lại khi tình trạng chậm xảy ra.", "CPU utilization is at least 90%. Sample again while the slowdown is occurring.").into(),
                Signal::MemoryHigh => language.text("RAM đang dùng ít nhất 90%. Hãy đối chiếu với các ứng dụng đang mở.", "Memory usage is at least 90%. Review currently open applications.").into(),
                Signal::LowVolume { available, total } => {
                    let percent = available as f64 * 100.0 / total as f64;
                    match language {
                        Language::Vi => format!("Có ổ còn {percent:.1}% dung lượng. Xem dung lượng từng ổ trong Lưu trữ."),
                        Language::En => format!("One volume has {percent:.1}% free space. Review individual volumes in Storage."),
                    }
                }
            }});
        }
        Evidence { id, source, scope: "localDeviceRead", observed_at_ms: step.and_then(|step| step.collected_at_ms), verification }
    }).collect();
    let verification = if evidence
        .iter()
        .any(|item| item.verification == Verification::Cancelled)
    {
        Verification::Cancelled
    } else if evidence.len() == measured.steps.len()
        && evidence
            .iter()
            .all(|item| item.verification == Verification::Verified)
    {
        Verification::Verified
    } else if evidence.iter().any(|item| {
        matches!(
            item.verification,
            Verification::Verified | Verification::Partial
        )
    }) {
        Verification::Partial
    } else {
        Verification::Missing
    };
    let explanation = if matches!(
        verification,
        Verification::Missing | Verification::Cancelled
    ) {
        language.text(
            "Chưa đủ bằng chứng từ lượt đo này để đánh giá thiết bị.",
            "This run did not collect enough evidence to assess the device.",
        )
    } else if findings.is_empty() {
        language.text("Chưa có cảnh báo theo ngưỡng trong số đo đã xác minh. Hãy xem từng nguồn và mục thiếu dữ liệu.", "Verified readings did not trigger a threshold warning. Review each source and any missing data.")
    } else {
        language.text("Các cảnh báo dựa trên mẫu đo hiện tại. Để xác định nguyên nhân máy chậm, cần đối chiếu khi triệu chứng xảy ra.", "Warnings reflect the current sample. Correlate with the slowdown before attributing a cause.")
    };
    let mut response = message(
        super::Disposition::Planned,
        language.text("Phân tích thiết bị", "Device analysis"),
        explanation,
    );
    response.steps = measured.steps;
    response.workflow = Some(Box::new(Report {
        task_id,
        depends_on: evidence.iter().map(|item| item.id).collect(),
        evidence,
        findings,
        verification,
    }));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_goals_build_different_read_only_plans() {
        for (query, expected) in [
            ("Phân tích thiết bị", PROFILE.as_slice()),
            ("Analyze CPU and RAM", &[ActionId::Cpu, ActionId::Memory]),
            (
                "Kiểm tra RAM, dung lượng còn trống rồi tóm tắt",
                &[ActionId::Memory, ActionId::Capacity],
            ),
        ] {
            let plan = plan(query, Language::Vi).unwrap().unwrap();
            assert_eq!(
                plan.actions.iter().map(|step| step.id).collect::<Vec<_>>(),
                expected
            );
        }
        for query in [
            "Analyze CPU and open Notepad",
            "Analyze CPU and delete files",
            "Analyze CPU and scan folder",
            "Analyze \"CPU\"",
        ] {
            assert!(matches!(plan(query, Language::En), Some(Err(()))));
        }
    }

    #[test]
    fn verifier_does_not_turn_stale_or_missing_observations_into_findings() {
        let now = 90_000;
        let plan = plan("Analyze CPU, RAM and disk space", Language::En)
            .unwrap()
            .unwrap();
        let result = super::super::execute(
            plan,
            true,
            || false,
            |_| panic!("read only"),
            |_, _| panic!("read only"),
            |id, _| match id {
                ActionId::Cpu => Ok(super::super::Observation {
                    status: StepStatus::Completed,
                    collected_at_ms: now - 1,
                    evidence: vec!["CPU sample".into()],
                }),
                ActionId::Memory => Ok(super::super::Observation {
                    status: StepStatus::Completed,
                    collected_at_ms: 1,
                    evidence: vec!["stale memory sample".into()],
                }),
                _ => Err(()),
            },
        );
        let report = summarize(
            Language::En,
            &[ActionId::Cpu, ActionId::Memory, ActionId::Capacity],
            result,
            |id| {
                assert_eq!(id, ActionId::Cpu);
                Some(Signal::CpuHigh)
            },
            now,
            7,
        )
        .workflow
        .unwrap();
        assert_eq!(report.verification, Verification::Partial);
        assert_eq!(report.depends_on, vec![1, 2, 3]);
        assert_eq!(report.evidence[1].verification, Verification::Rejected);
        assert_eq!(report.evidence[2].verification, Verification::Missing);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].evidence_id, 1);
    }
}
