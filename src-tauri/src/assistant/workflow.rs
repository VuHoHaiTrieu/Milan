use super::{
    ActionId, ActionPlan, ActionStep, BilingualRules, IntentError, IntentProvider, Language,
    PlannedAction, StepStatus, contains_phrase, message, normalize,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_EVIDENCE_AGE_MS: u128 = 60_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum SavedRead {
    Cpu,
    Memory,
    Capacity,
    Battery,
}

pub(super) fn saved_inspection(
    readings: Vec<SavedRead>,
    language: Language,
) -> Result<ActionPlan, &'static str> {
    if readings.is_empty() || readings.len() > 4 {
        return Err("inspection_invalid_plan");
    }
    let mut actions = Vec::with_capacity(readings.len());
    for reading in readings {
        let id = match reading {
            SavedRead::Cpu => ActionId::Cpu,
            SavedRead::Memory => ActionId::Memory,
            SavedRead::Capacity => ActionId::Capacity,
            SavedRead::Battery => ActionId::Battery,
        };
        let action = PlannedAction { id, target: None };
        if actions.contains(&action) {
            return Err("inspection_invalid_plan");
        }
        actions.push(action);
    }
    Ok(ActionPlan { language, actions })
}

// This registry admits read adapters only. Its IDs are never accepted as executable input.
const PROFILE: [ActionId; 4] = [
    ActionId::Cpu,
    ActionId::Memory,
    ActionId::Capacity,
    ActionId::ApplicationStorage,
];

pub(super) fn admits(action: ActionId) -> bool {
    PROFILE.contains(&action)
        || matches!(
            action,
            ActionId::Battery | ActionId::Network | ActionId::Processes
        )
}

// Recognize an assessment request and bound its scope before involving a model.
// A symptom can grant a read-only diagnostic scope, never an effect or folder access.
pub(super) fn diagnostic_scope(query: &str, language: Language) -> Option<Result<ActionPlan, ()>> {
    if query.len() > super::MAX_QUERY_BYTES {
        return None;
    }
    let folded = normalize(&query.replace(['.', '?', '!', '\r'], "\n"));
    let text = folded.trim_end_matches(['|', ' ']);
    let text = text.strip_suffix(" duoc khong").unwrap_or(text);
    let clauses: Vec<Vec<_>> = text
        .split('|')
        .map(|clause| clause.split_whitespace().collect())
        .collect();
    let has = |terms: &[&str]| {
        terms
            .iter()
            .any(|term| clauses.iter().any(|words| contains_phrase(words, term)))
    };
    let device = has(&[
        "my pc",
        "my device",
        "my laptop",
        "my computer",
        "may toi",
        "may minh",
        "may tinh",
        "thiet bi",
    ]);
    let requested = has(&[
        "analyze",
        "analyse",
        "diagnose",
        "investigate",
        "check",
        "review",
        "why",
        "kiem tra",
        "phan tich",
        "chan doan",
        "vi sao",
        "tai sao",
    ]);
    let timing = has(&[
        "slow", "sluggish", "lagging", "crawl", "freezes", "freezing", "cham", "giat", "lag",
    ]);
    let storage = has(&[
        "nearly full",
        "almost full",
        "low on storage",
        "disk space",
        "storage pressure",
        "gan day",
        "gan het dung luong",
        "sap het dung luong",
        "day o",
    ]);
    if !device || !requested || !(timing || storage) {
        return None;
    }
    if query.contains([
        '"', '\'', '`', '‘', '’', '“', '”', '<', '>', '=', '|', '/', '\\', ':',
    ]) || matches!(BilingualRules.parse(query), Err(IntentError::Unsafe))
        || has(&[
            "open",
            "launch",
            "install",
            "clean",
            "move",
            "write",
            "ignore",
            "except",
            "not",
            "only",
            "unless",
            "if",
            "just",
            "without",
            "skip",
            "exclude",
            "avoid",
            "never",
            "no need",
            "no scans",
            "leave out",
            "mo",
            "cai dat",
            "don",
            "bo qua",
            "khong",
            "chi",
            "dung doc",
            "dung kiem tra",
            "dung lay",
            "loai tru",
            "neu",
            "tru",
            "tep",
            "thu muc",
            "files",
            "folder",
        ])
    {
        return Some(Err(()));
    }
    if matches!(plan(query, language), Some(Ok(_))) {
        return None;
    }
    let actions = [
        ActionId::Cpu,
        ActionId::Memory,
        ActionId::Processes,
        ActionId::Capacity,
        ActionId::ApplicationStorage,
    ]
    .into_iter()
    .filter(|id| match id {
        ActionId::Cpu | ActionId::Memory => timing,
        ActionId::Processes => timing && cfg!(windows),
        ActionId::Capacity => timing || storage,
        ActionId::ApplicationStorage => storage,
        _ => false,
    })
    .map(|id| PlannedAction { id, target: None })
    .collect();
    Some(Ok(ActionPlan { language, actions }))
}

pub(super) fn application_goal(query: &str) -> Option<String> {
    named_app_goal(
        query,
        &[
            "xac minh ung dung ",
            "tra cuu ung dung ",
            "identify installed app ",
            "look up installed app ",
        ],
    )
}

pub(super) fn registration_goal(query: &str) -> Option<String> {
    named_app_goal(
        query,
        &[
            "kiem tra dang ky ung dung ",
            "xac minh dang ky ung dung ",
            "check app registration for ",
            "inspect app registration for ",
        ],
    )
}

fn named_app_goal(query: &str, prefixes: &[&str]) -> Option<String> {
    if query.len() > 180 || query.contains(['"', '`', '|', ':', '/', '\\', '<', '>', '=', '\n']) {
        return None;
    }
    let normalized = normalize(query);
    prefixes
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
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) recoveries: Vec<Recovery>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) planning: Option<Planning>,
}

impl Report {
    pub(super) fn cancel(&mut self) {
        self.verification = Verification::Cancelled;
        self.findings.clear();
    }
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Planning {
    pub(super) proposals: usize,
    pub(super) validated: usize,
    pub(super) executed_batches: usize,
    pub(super) supplemented_reads: usize,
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

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum RecoveryReason {
    ReadFailed,
    MissingEvidence,
    StaleEvidence,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Recovery {
    pub(super) source: ActionId,
    pub(super) reason: RecoveryReason,
}

pub(super) fn collect_with_recovery(
    action: ActionId,
    recovery: &mut Vec<Recovery>,
    stopped: impl Fn() -> bool,
    mut read: impl FnMut(bool) -> ActionStep,
) -> ActionStep {
    let first = read(false);
    if !recovery.is_empty()
        || stopped()
        || first.action_id != action
        || first.preview.is_some()
        || first.native_preview.is_some()
        || first.task_preview.is_some()
    {
        return first;
    }
    let reason = match first.status {
        StepStatus::Failed => Some(RecoveryReason::ReadFailed),
        StepStatus::Completed | StepStatus::Partial => {
            let now = clock_ms();
            match first.collected_at_ms {
                Some(ts) if ts > 0 && ts <= now && now - ts <= MAX_EVIDENCE_AGE_MS => first
                    .evidence
                    .iter()
                    .all(|line| line.trim().is_empty())
                    .then_some(RecoveryReason::MissingEvidence),
                Some(ts) if ts > now => return first,
                _ => Some(RecoveryReason::StaleEvidence),
            }
        }
        _ => None,
    };
    let Some(reason) = reason else { return first };
    if stopped() {
        return first;
    }
    recovery.push(Recovery {
        source: action,
        reason,
    });
    read(true)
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
        recoveries: Vec::new(),
        planning: None,
    }));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_inspection_accepts_only_distinct_reads_and_carries_no_target() {
        let plan = saved_inspection(vec![SavedRead::Memory, SavedRead::Cpu], Language::En).unwrap();
        assert_eq!(plan.actions[0].id, ActionId::Memory);
        assert_eq!(plan.actions[1].id, ActionId::Cpu);
        assert!(plan.actions.iter().all(|action| action.target.is_none()));
        assert!(saved_inspection(vec![SavedRead::Cpu, SavedRead::Cpu], Language::En).is_err());
        assert!(saved_inspection(Vec::new(), Language::En).is_err());
        assert!(serde_json::from_str::<SavedRead>(r#""launch""#).is_err());
    }

    #[test]
    fn diagnosis_keeps_word_phrases_inside_sentence_boundaries() {
        for (query, language) in [
            (
                "Máy tôi chạy chậm khi chuyển qua nhiều ứng dụng. Kiểm tra tài nguyên giúp tôi.",
                Language::Vi,
            ),
            (
                "Máy tôi chạy chậm khi chuyển qua ứng dụng. Phân tích nguyên nhân giúp tôi.",
                Language::Vi,
            ),
            (
                "May minh bi giat khi chuyen cua so, kiem tra may giup minh.",
                Language::Vi,
            ),
            (
                "My laptop freezes after waking from sleep. Can you investigate?",
                Language::En,
            ),
        ] {
            let scope = diagnostic_scope(query, language).unwrap().unwrap();
            assert!(
                scope
                    .actions
                    .iter()
                    .any(|action| action.id == ActionId::Memory)
            );
            assert!(
                scope
                    .actions
                    .iter()
                    .all(|action| action.target.is_none() && admits(action.id))
            );
        }
        for query in [
            "Máy tôi chạy chậm khi đổi ứng dụng. Đừng kiểm tra tiến trình.",
            "Máy mình bị giật. Kiểm tra trước rồi mở trình duyệt.",
            "My laptop freezes after waking. Check it if battery is above 20%.",
        ] {
            assert!(
                matches!(diagnostic_scope(query, Language::En), Some(Err(()))),
                "{query}"
            );
        }
    }

    #[test]
    fn diagnosis_bounds_scope_and_does_not_interpret_negation_as_permission() {
        let combined = diagnostic_scope(
            "Máy tôi chạy chậm và gần hết dung lượng, kiểm tra giúp tôi.",
            Language::Vi,
        )
        .unwrap()
        .unwrap();
        let included = |id| combined.actions.iter().any(|step| step.id == id);
        assert!(included(ActionId::Capacity));
        assert!(included(ActionId::ApplicationStorage));
        assert!(included(ActionId::Memory));
        assert_eq!(included(ActionId::Processes), cfg!(windows));
        let disk = diagnostic_scope(
            "Can you investigate why my laptop has almost full storage?",
            Language::En,
        )
        .unwrap()
        .unwrap();
        assert_eq!(disk.actions.len(), 2);
        assert!(
            diagnostic_scope(
                "Explain what a slow computer means to a technician",
                Language::En
            )
            .is_none()
        );
        for query in [
            "My laptop is slow, check it and open Notepad",
            "My laptop is slow, only check disk space",
            "Why is my PC slow, do not read processes",
            "My laptop is low on storage, investigate without checking installed apps",
            "Máy tôi chậm, kiểm tra nhưng đừng kiểm tra tiến trình",
            "May toi cham kiem tra roi xoa tep",
            "Kiểm tra vì sao máy tôi chậm nếu pin còn trên 20%",
        ] {
            assert!(
                matches!(diagnostic_scope(query, Language::En), Some(Err(()))),
                "{query}"
            );
        }
    }

    #[test]
    fn fresh_retry_uses_one_read_budget_and_never_retries_after_stop() {
        use std::cell::Cell;
        fn step(status: StepStatus, time: Option<u128>, evidence: Vec<String>) -> ActionStep {
            ActionStep {
                action_id: ActionId::Cpu,
                title: "",
                status,
                related_view: None,
                collected_at_ms: time,
                evidence,
                preview: None,
                native_preview: None,
                task_preview: None,
            }
        }
        for (initial, expected) in [
            (
                step(StepStatus::Completed, Some(1), vec!["old".into()]),
                "staleEvidence",
            ),
            (
                step(StepStatus::Completed, Some(clock_ms()), vec![]),
                "missingEvidence",
            ),
            (step(StepStatus::Failed, None, vec![]), "readFailed"),
        ] {
            let mut recoveries = Vec::new();
            let mut initial = Some(initial);
            let observed = collect_with_recovery(
                ActionId::Cpu,
                &mut recoveries,
                || false,
                |retry| {
                    if retry {
                        step(
                            StepStatus::Completed,
                            Some(clock_ms()),
                            vec!["fresh".into()],
                        )
                    } else {
                        initial.take().unwrap()
                    }
                },
            );
            assert_eq!(
                verify(ActionId::Cpu, Some(&observed), clock_ms()),
                Verification::Verified
            );
            assert_eq!(
                serde_json::to_value(&recoveries).unwrap()[0]["reason"],
                expected
            );
            let failed = collect_with_recovery(
                ActionId::Cpu,
                &mut recoveries,
                || false,
                |retry| {
                    assert!(!retry);
                    step(StepStatus::Failed, None, vec![])
                },
            );
            assert_eq!(failed.status, StepStatus::Failed);
        }
        let cancelled = Cell::new(false);
        let mut recoveries = Vec::new();
        let stopped = collect_with_recovery(
            ActionId::Cpu,
            &mut recoveries,
            || cancelled.get(),
            |retry| {
                assert!(!retry);
                cancelled.set(true);
                step(StepStatus::Failed, None, vec![])
            },
        );
        assert_eq!(stopped.status, StepStatus::Failed);
        assert!(recoveries.is_empty());
    }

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
