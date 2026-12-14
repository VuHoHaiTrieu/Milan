use super::{
    ActionId, ActionPlan, ActionStep, AssistantRequest, AssistantResponse, Disposition, Language,
    PlannedAction, StepStatus, evidence::DeviceContext,
};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[cfg(windows)]
mod local_model;
#[cfg(windows)]
mod runtime;
#[cfg(test)]
mod tests;
#[cfg(not(windows))]
mod local_model {
    use super::*;

    pub(super) struct Model;

    impl Planner for Model {
        fn propose(
            &mut self,
            _: &PlanningInput<'_>,
            _: Instant,
        ) -> Result<Proposal, ProviderError> {
            Err(ProviderError::Unavailable)
        }
    }

    pub(super) fn start(_: &impl Fn() -> bool, _: Instant) -> Result<Model, Notice> {
        Err(Notice::ModelUnavailable)
    }
}

const CONTEXT_TTL: Duration = Duration::from_secs(120);
const TURN_TIME: Duration = Duration::from_secs(48);
const MAX_MODEL_CALLS: usize = 3;
const BATCH_SIZE: usize = 3;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Tool {
    InspectDevice,
    InspectCpu,
    InspectMemory,
    InspectBattery,
    InspectNetwork,
    InspectApplications,
    InspectProcesses,
    InspectCapacity,
    GenerateReport,
    EvaluateAutomation,
    InspectRankedProcess,
}

impl Tool {
    const ALL: [Self; 11] = [
        Self::InspectDevice,
        Self::InspectCpu,
        Self::InspectMemory,
        Self::InspectBattery,
        Self::InspectNetwork,
        Self::InspectApplications,
        Self::InspectProcesses,
        Self::InspectCapacity,
        Self::GenerateReport,
        Self::EvaluateAutomation,
        Self::InspectRankedProcess,
    ];

    fn action(self) -> ActionId {
        match self {
            Self::InspectDevice => ActionId::Health,
            Self::InspectCpu => ActionId::Cpu,
            Self::InspectMemory => ActionId::Memory,
            Self::InspectBattery => ActionId::Battery,
            Self::InspectNetwork => ActionId::Network,
            Self::InspectApplications => ActionId::Applications,
            Self::InspectProcesses | Self::InspectRankedProcess => ActionId::Processes,
            Self::InspectCapacity => ActionId::Capacity,
            Self::GenerateReport => ActionId::Report,
            Self::EvaluateAutomation => ActionId::Signals,
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::InspectDevice => "Overall device health / sức khỏe toàn thiết bị",
            Self::InspectCpu => "Current processor utilization",
            Self::InspectMemory => "RAM used and total / bộ nhớ RAM, not disk or a process list",
            Self::InspectBattery => "Battery level and charging evidence",
            Self::InspectNetwork => "Local network interface count",
            Self::InspectApplications => "Counts of observed installed applications",
            Self::InspectProcesses => "Top processes by RAM / tiến trình nào dùng RAM nhiều",
            Self::InspectCapacity => "Total and free disk space / ổ đĩa còn trống, no file access",
            Self::GenerateReport => "Diagnostic report / báo cáo chẩn đoán toàn thiết bị",
            Self::EvaluateAutomation => "Evaluate existing read-only health signals once",
            Self::InspectRankedProcess => "Recheck a numbered result from a recent process list",
        }
    }

    fn available(self, windows: bool, ranks: u8) -> bool {
        match self {
            Self::InspectProcesses => windows,
            Self::InspectRankedProcess => windows && ranks > 0,
            _ => true,
        }
    }

    fn alternatives(self) -> &'static [Self] {
        match self {
            Self::InspectProcesses => &[Self::InspectMemory],
            Self::InspectDevice | Self::GenerateReport => &[
                Self::InspectCpu,
                Self::InspectMemory,
                Self::InspectBattery,
                Self::InspectCapacity,
            ],
            _ => &[],
        }
    }
}

// These explicit resource names only narrow the permissions offered to the
// planner. They never select or run a tool.
fn mentioned_resources(query: &str) -> Vec<Tool> {
    let normalized = super::normalize(query);
    let words: Vec<_> = normalized
        .split(|ch: char| ch.is_whitespace() || ch == '|')
        .filter(|word| !word.is_empty())
        .collect();
    [
        (Tool::InspectCpu, &["cpu", "processor", "bo xu ly"][..]),
        (
            Tool::InspectMemory,
            &["ram", "physical memory", "bo nho ram"][..],
        ),
        (Tool::InspectBattery, &["battery", "pin"][..]),
        (
            Tool::InspectCapacity,
            &[
                "disk space",
                "storage capacity",
                "dung luong o",
                "o dia con",
            ][..],
        ),
        (
            Tool::InspectNetwork,
            &["network interfaces", "giao dien mang"][..],
        ),
        (
            Tool::InspectProcesses,
            &["processes", "process list", "tien trinh"][..],
        ),
        (
            Tool::InspectApplications,
            &["installed applications", "ung dung da cai"][..],
        ),
        (
            Tool::GenerateReport,
            &["diagnostic report", "bao cao chan doan"][..],
        ),
        (
            Tool::EvaluateAutomation,
            &["automation signals", "tin hieu suc khoe"][..],
        ),
    ]
    .into_iter()
    .filter_map(|(tool, names)| {
        names
            .iter()
            .any(|name| super::contains_phrase(&words, name))
            .then_some(tool)
    })
    .collect()
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
struct ToolCall {
    tool: Tool,
    rank: u8,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Decision {
    Tools,
    Done,
    Clarify,
    Unavailable,
    ChooseFolder,
    ReviewLargeFiles,
    ReviewDuplicateCandidates,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Goal {
    Device,
    Resources,
    Battery,
    Storage,
    Report,
    Process,
    Other,
}

impl Goal {
    fn label(self, language: Language) -> &'static str {
        match self {
            Self::Device => language.text("Kiểm tra thiết bị", "Check the device"),
            Self::Resources => language.text("Kiểm tra tài nguyên", "Review resource usage"),
            Self::Battery => language.text("Kiểm tra pin", "Review the battery"),
            Self::Storage => language.text("Kiểm tra dung lượng", "Review storage capacity"),
            Self::Report => language.text("Tạo báo cáo chẩn đoán", "Create a diagnostic report"),
            Self::Process => language.text("Kiểm tra tiến trình", "Inspect processes"),
            Self::Other => language.text("Làm rõ mục tiêu", "Clarify the goal"),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposal {
    decision: Decision,
    goal: Goal,
    tools: Vec<ToolCall>,
}

#[derive(Clone, Copy, Serialize)]
struct Receipt {
    call: ToolCall,
    status: StepStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    percent: Option<u8>,
}

#[derive(Serialize)]
struct ToolOffer {
    id: Tool,
    description: &'static str,
}

#[derive(Serialize)]
struct PlanningInput<'a> {
    request: &'a str,
    language: &'static str,
    tools: Vec<ToolOffer>,
    ranks: u8,
    requested_rank: Option<u8>,
    allow_storage: bool,
    previous: &'a [Receipt],
    observed: &'a [Receipt],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProviderError {
    Unavailable,
    #[cfg(windows)]
    Invalid,
}

trait Planner {
    fn propose(
        &mut self,
        input: &PlanningInput<'_>,
        deadline: Instant,
    ) -> Result<Proposal, ProviderError>;
}

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum Source {
    Rules,
    LocalModel,
    Fallback,
    Context,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum Notice {
    ModelUnavailable,
    InferenceFailed,
    #[cfg(windows)]
    LowMemory,
    InvalidPlan,
    Limit,
    Stopped,
    Unsupported,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunSummary {
    provider: Source,
    goal: Option<&'static str>,
    notice: Option<Notice>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub stage: Stage,
    pub title: Option<&'static str>,
    pub completed: usize,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Loading,
    Planning,
    Collecting,
}

#[derive(Clone, Default)]
pub struct Conversation {
    ranks: Vec<Option<super::evidence::ProcessReference>>,
    ranks_at: Option<Instant>,
    previous: Vec<Receipt>,
    previous_at: Option<Instant>,
}

impl Conversation {
    fn expire(&mut self, now: Instant) {
        if self
            .ranks_at
            .is_some_and(|at| now.duration_since(at) >= CONTEXT_TTL)
        {
            self.ranks.clear();
            self.ranks_at = None;
        }
        if self
            .previous_at
            .is_some_and(|at| now.duration_since(at) >= CONTEXT_TTL)
        {
            self.previous.clear();
            self.previous_at = None;
        }
    }

    fn set_ranks(&mut self, results: &DeviceContext<'_>) {
        self.ranks = results.ranked_references();
        self.ranks_at = Some(Instant::now());
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Reference {
    Explain(u8),
    Open,
}

fn follow_up(query: &str) -> Option<Reference> {
    let text = super::normalize(query);
    if matches!(
        text.as_str(),
        "open it" | "open it for me" | "mo no" | "mo no giup toi"
    ) {
        return Some(Reference::Open);
    }
    let rank = ["first", "second", "third"]
        .into_iter()
        .position(|rank| {
            text == format!("explain the {rank} process")
                || text == format!("tell me about the {rank} one")
        })
        .or_else(|| {
            ["nhat", "hai", "ba"].into_iter().position(|rank| {
                text == format!("giai thich them ve ung dung thu {rank}")
                    || text == format!("giai thich tien trinh thu {rank}")
            })
        });
    rank.map(|index| Reference::Explain(index as u8 + 1))
}

pub fn model_status() -> &'static str {
    #[cfg(windows)]
    return runtime::status();
    #[cfg(not(windows))]
    "unsupported"
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInstallation {
    model: &'static str,
    model_path: &'static str,
    model_bytes: u64,
    expected_runtime: Option<&'static str>,
}

pub fn model_installation() -> Option<ModelInstallation> {
    #[cfg(windows)]
    return runtime::model_installation();
    #[cfg(not(windows))]
    None
}

pub fn stop_active_model() {
    #[cfg(windows)]
    runtime::stop_active();
}

pub fn stop_model() -> bool {
    #[cfg(windows)]
    return runtime::stop_all();
    #[cfg(not(windows))]
    false
}

fn valid_proposal(
    proposal: &Proposal,
    available: &[ToolOffer],
    executed: &[Receipt],
    ranks: u8,
) -> bool {
    if proposal.decision != Decision::Tools {
        return proposal.tools.is_empty()
            && (proposal.decision != Decision::Done
                || executed.iter().any(|receipt| {
                    matches!(receipt.status, StepStatus::Completed | StepStatus::Partial)
                }));
    }
    let calls = &proposal.tools;
    !calls.is_empty()
        && calls.len() <= BATCH_SIZE
        && calls.len() + executed.len() <= super::MAX_STEPS
        && calls.iter().enumerate().all(|(index, call)| {
            let valid_rank = if call.tool == Tool::InspectRankedProcess {
                (1..=ranks).contains(&call.rank)
            } else {
                call.rank == 0
            };
            available.iter().any(|item| item.id == call.tool)
                && valid_rank
                && !calls[..index].contains(call)
                && !executed.iter().any(|entry| entry.call == *call)
        })
}

struct ModelRun {
    steps: Vec<ActionStep>,
    receipts: Vec<Receipt>,
    goal: Option<Goal>,
    notice: Option<Notice>,
    clarification: bool,
    storage_handoff: Option<ActionId>,
}

impl ModelRun {
    fn turn(
        planner: &mut impl Planner,
        query: &str,
        environment: ModelEnvironment<'_>,
        cancelled: impl Fn() -> bool,
        mut progress: impl FnMut(Progress),
        mut execute: impl FnMut(ToolCall) -> (ActionStep, u8, Option<u8>),
    ) -> Self {
        let mut run = Self {
            steps: Vec::new(),
            receipts: Vec::new(),
            goal: None,
            notice: None,
            clarification: false,
            storage_handoff: None,
        };
        let stopped = || {
            if cancelled() {
                Some(Notice::Stopped)
            } else if Instant::now() >= environment.deadline {
                Some(Notice::Limit)
            } else {
                None
            }
        };
        let mut ranks = environment.ranks;
        let explicit = mentioned_resources(query);
        for turn in 0..MAX_MODEL_CALLS {
            if let Some(reason) = stopped() {
                run.notice = Some(reason);
                return run;
            }
            let tools: Vec<_> = Tool::ALL
                .into_iter()
                .filter(|tool| tool.available(environment.windows, ranks))
                .filter(|&tool| {
                    if environment.requested_rank.is_some() {
                        return turn == 0 && tool == Tool::InspectRankedProcess;
                    }
                    if !environment.requested_actions.is_empty() {
                        return tool != Tool::InspectRankedProcess
                            && environment
                                .requested_actions
                                .iter()
                                .any(|action| action.id == tool.action())
                            && !run.receipts.iter().any(|receipt| receipt.call.tool == tool);
                    }
                    if !explicit.is_empty() && !explicit.contains(&tool) {
                        return false;
                    }
                    turn == 0
                        || (turn == 1
                            && run.receipts.iter().any(|receipt| {
                                matches!(
                                    receipt.status,
                                    StepStatus::Failed
                                        | StepStatus::Unavailable
                                        | StepStatus::Unsupported
                                ) && receipt.call.tool.alternatives().contains(&tool)
                                    && !run.receipts.iter().any(|done| done.call.tool == tool)
                            }))
                })
                .map(|id| ToolOffer {
                    id,
                    description: id.description(),
                })
                .collect();
            if turn > 0 && tools.is_empty() {
                return run;
            }
            progress(Progress {
                stage: Stage::Planning,
                title: None,
                completed: run.steps.len(),
            });
            let input = PlanningInput {
                request: query,
                language: environment.language.text("vi", "en"),
                tools,
                ranks,
                requested_rank: environment.requested_rank,
                allow_storage: turn == 0
                    && environment.requested_actions.is_empty()
                    && environment.requested_rank.is_none()
                    && explicit.is_empty(),
                previous: environment.previous,
                observed: &run.receipts,
            };
            let proposal = planner.propose(&input, environment.deadline);
            if let Some(reason) = stopped() {
                run.notice = Some(reason);
                return run;
            }
            let proposal = match proposal {
                Ok(proposal)
                    if valid_proposal(&proposal, &input.tools, &run.receipts, ranks)
                        && (input.allow_storage
                            || !matches!(
                                proposal.decision,
                                Decision::ChooseFolder
                                    | Decision::ReviewLargeFiles
                                    | Decision::ReviewDuplicateCandidates
                            ))
                        && proposal.tools.iter().all(|call| {
                            call.tool != Tool::InspectRankedProcess
                                || environment
                                    .requested_rank
                                    .is_none_or(|rank| rank == call.rank)
                        }) =>
                {
                    proposal
                }
                Err(ProviderError::Unavailable) => {
                    run.notice = Some(Notice::InferenceFailed);
                    return run;
                }
                _ => {
                    run.notice = Some(Notice::InvalidPlan);
                    return run;
                }
            };
            if run.goal.is_none() {
                run.goal = Some(proposal.goal);
            }
            match proposal.decision {
                Decision::Done => return run,
                Decision::Clarify => {
                    run.clarification = true;
                    return run;
                }
                Decision::Unavailable => {
                    run.notice = Some(Notice::Unsupported);
                    return run;
                }
                Decision::ChooseFolder
                | Decision::ReviewLargeFiles
                | Decision::ReviewDuplicateCandidates => {
                    run.storage_handoff = Some(match proposal.decision {
                        Decision::ReviewLargeFiles => ActionId::Largest,
                        Decision::ReviewDuplicateCandidates => ActionId::Duplicates,
                        _ => ActionId::Scan,
                    });
                    return run;
                }
                Decision::Tools => {}
            }
            for call in proposal.tools {
                if let Some(reason) = stopped() {
                    run.notice = Some(reason);
                    return run;
                }
                progress(Progress {
                    stage: Stage::Collecting,
                    title: Some(call.tool.action().definition(environment.language).title),
                    completed: run.steps.len(),
                });
                let (step, current_ranks, percent) = execute(call);
                ranks = current_ranks;
                run.receipts.push(Receipt {
                    call,
                    status: step.status,
                    percent,
                });
                run.steps.push(step);
            }
            if run.steps.len() == super::MAX_STEPS {
                return run;
            }
        }
        run.notice = Some(Notice::Limit);
        run
    }
}

struct ModelEnvironment<'a> {
    windows: bool,
    language: Language,
    ranks: u8,
    requested_rank: Option<u8>,
    requested_actions: &'a [PlannedAction],
    previous: &'a [Receipt],
    deadline: Instant,
}

fn result(language: Language, steps: Vec<ActionStep>) -> AssistantResponse {
    let mut response = super::message(
        Disposition::Planned,
        language.text("Kết quả yêu cầu", "Request results"),
        language.text(
            "Xem bằng chứng và trạng thái của từng bước.",
            "Review the evidence and status of each step.",
        ),
    );
    response.steps = steps;
    response
}

fn tag(
    response: &mut AssistantResponse,
    provider: Source,
    goal: Option<Goal>,
    notice: Option<Notice>,
    language: Language,
) {
    response.agent = Some(RunSummary {
        provider,
        goal: goal.map(|goal| goal.label(language)),
        notice,
    });
}

fn ranked_step(
    rank: u8,
    language: Language,
    conversation: &Conversation,
    device: &mut DeviceContext<'_>,
) -> ActionStep {
    let observation = rank
        .checked_sub(1)
        .and_then(|index| conversation.ranks.get(usize::from(index)))
        .and_then(Option::as_ref)
        .and_then(|reference| device.recheck_process(*reference, language));
    let (status, collected_at_ms, evidence) = match observation {
        Some(observation) => (
            observation.status,
            Some(observation.collected_at_ms),
            observation.evidence,
        ),
        None => (
            StepStatus::RequiresInput,
            None,
            vec![language.text(
            "Chạy lại kiểm tra tiến trình. Kết quả trước đã hết hạn hoặc tiến trình đã thay đổi.",
            "Run the process check again. The previous result expired or the process changed.",
        ).into()],
        ),
    };
    ActionStep {
        action_id: ActionId::Processes,
        title: language.text(
            "Đối chiếu tiến trình đã chọn",
            "Recheck the selected process",
        ),
        status,
        related_view: Some(super::View::Resources),
        collected_at_ms,
        evidence,
        preview: None,
        native_preview: None,
    }
}

fn execute_step(
    action: PlannedAction,
    language: Language,
    app: &tauri::AppHandle,
    window: &str,
    device: &mut DeviceContext<'_>,
    cancelled: impl Fn() -> bool,
) -> ActionStep {
    super::execute(
        ActionPlan {
            language,
            actions: vec![action],
        },
        cfg!(windows),
        cancelled,
        |change| super::local_actions::preview(window, change),
        |target, language| super::native::preview(app, target, language),
        |id, language| device.observe(id, language),
    )
    .steps
    .remove(0)
}

pub fn run(
    request: AssistantRequest,
    use_model: bool,
    conversation: &mut Conversation,
    app: &tauri::AppHandle,
    window: &str,
    cancelled: impl Fn() -> bool,
    mut progress: impl FnMut(Progress),
) -> AssistantResponse {
    let started = Instant::now();
    let deadline = started + TURN_TIME;
    conversation.expire(started);
    let language = if request.language == "vi" {
        Language::Vi
    } else {
        Language::En
    };
    let valid_request = matches!(request.language.as_str(), "vi" | "en")
        && request.query.len() <= super::MAX_QUERY_BYTES
        && !request.query.trim().is_empty();
    let query = request.query.clone();
    let fallback = super::prepare(request);
    let mut device = DeviceContext::new(app);
    let reference = valid_request.then(|| follow_up(&query)).flatten();
    let requested_rank = match &reference {
        Some(Reference::Explain(rank)) => Some(*rank),
        _ => None,
    };
    if !cancelled()
        && (!use_model || matches!(reference, Some(Reference::Open)))
        && let Some(reference) = reference
    {
        let mut response = match reference {
            Reference::Explain(rank) => {
                progress(Progress {
                    stage: Stage::Collecting, title: Some(language.text("Tiến trình", "Process")), completed: 0,
                });
                result(language, vec![ranked_step(rank, language, conversation, &mut device)])
            }
            Reference::Open => super::message(
                Disposition::Blocked,
                language.text("Cần xác minh ứng dụng đích", "The application must be verified"),
                language.text(
                    "Kết quả tiến trình chỉ dùng để kiểm tra. Hãy nêu tên ứng dụng để xem trước đích hỗ trợ.",
                    "Process results are for inspection. Name the application to review a supported target.",
                ),
            ),
        };
        tag(
            &mut response,
            Source::Context,
            Some(Goal::Process),
            None,
            language,
        );
        return response;
    }
    let model_allowed = valid_request
        && match &fallback {
            Ok(plan) => plan.actions.iter().all(|action| {
                action.target.is_none()
                    && matches!(
                        action.id.definition(language).policy,
                        super::Policy::Read | super::Policy::WindowsRead
                    )
            }),
            Err(response) => matches!(response.disposition, Disposition::Clarification),
        };
    let mut fallback_notice = None;
    let local = if use_model && model_allowed && !cancelled() {
        progress(Progress {
            stage: Stage::Loading,
            title: None,
            completed: 0,
        });
        match local_model::start(&cancelled, deadline) {
            Ok(planner) => Some(planner),
            Err(reason) => {
                fallback_notice = Some(reason);
                None
            }
        }
    } else {
        None
    };
    if let Some(mut planner) = local {
        let previous = conversation.previous.clone();
        let mut agent = ModelRun::turn(
            &mut planner,
            &query,
            ModelEnvironment {
                windows: cfg!(windows),
                language,
                ranks: conversation.ranks.len() as u8,
                requested_rank,
                requested_actions: fallback
                    .as_ref()
                    .map(|plan| plan.actions.as_slice())
                    .unwrap_or_default(),
                previous: &previous,
                deadline,
            },
            &cancelled,
            &mut progress,
            |call| {
                let step = if call.tool == Tool::InspectRankedProcess {
                    ranked_step(call.rank, language, conversation, &mut device)
                } else {
                    execute_step(
                        PlannedAction {
                            id: call.tool.action(),
                            target: None,
                        },
                        language,
                        app,
                        window,
                        &mut device,
                        &cancelled,
                    )
                };
                if call.tool == Tool::InspectProcesses {
                    conversation.set_ranks(&device);
                }
                let percent = device.observed_percent(call.tool.action());
                (step, conversation.ranks.len() as u8, percent)
            },
        );
        if agent.notice == Some(Notice::InferenceFailed) && agent.steps.is_empty() {
            fallback_notice = agent.notice;
        } else {
            if let Some(id) = agent.storage_handoff {
                agent.steps.push(execute_step(
                    PlannedAction { id, target: None },
                    language,
                    app,
                    window,
                    &mut device,
                    &cancelled,
                ));
            }
            if !agent.receipts.is_empty() {
                conversation.previous = agent.receipts;
                conversation.previous_at = Some(Instant::now());
            }
            let mut response = result(language, agent.steps);
            if agent.notice == Some(Notice::InvalidPlan) && response.steps.is_empty() {
                response.disposition = Disposition::Blocked;
            }
            if agent.clarification {
                response.disposition = Disposition::Clarification;
                response.explanation = language.text(
                    "Nêu rõ thông tin, mục tiêu hoặc thứ tự trong kết quả bạn muốn kiểm tra.",
                    "Specify the information, goal or numbered result you want to check.",
                );
            }
            tag(
                &mut response,
                Source::LocalModel,
                agent.goal,
                agent.notice,
                language,
            );
            return response;
        }
    }
    let mut response = match fallback {
        Err(_) if requested_rank.is_some() && !cancelled() => result(
            language,
            vec![ranked_step(
                requested_rank.unwrap_or_default(),
                language,
                conversation,
                &mut device,
            )],
        ),
        Ok(plan) => {
            let mut steps = Vec::new();
            let mut receipts = Vec::new();
            for action in plan.actions {
                if !cancelled() && Instant::now() < deadline {
                    progress(Progress {
                        stage: Stage::Collecting,
                        title: Some(action.id.definition(language).title),
                        completed: steps.len(),
                    });
                }
                let step = execute_step(action, language, app, window, &mut device, || {
                    cancelled() || Instant::now() >= deadline
                });
                if action.id == ActionId::Processes && !cancelled() {
                    conversation.set_ranks(&device);
                }
                if let Some(tool) = Tool::ALL
                    .into_iter()
                    .find(|tool| tool.action() == action.id)
                {
                    receipts.push(Receipt {
                        call: ToolCall { tool, rank: 0 },
                        status: step.status,
                        percent: device.observed_percent(action.id),
                    });
                }
                steps.push(step);
            }
            if !receipts.is_empty() {
                conversation.previous = receipts;
                conversation.previous_at = Some(Instant::now());
            }
            result(language, steps)
        }
        Err(response) => response,
    };
    let provider = if fallback_notice.is_some() {
        Source::Fallback
    } else {
        Source::Rules
    };
    let notice = if cancelled() {
        Some(Notice::Stopped)
    } else if Instant::now() >= deadline {
        Some(Notice::Limit)
    } else {
        fallback_notice
    };
    tag(&mut response, provider, None, notice, language);
    response
}
