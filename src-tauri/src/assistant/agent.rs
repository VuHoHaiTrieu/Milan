use super::{
    ActionId, ActionPlan, ActionStep, AssistantRequest, AssistantResponse, Disposition,
    IntentProvider, Language, PlannedAction, StepStatus, chat, evidence::DeviceContext,
};
use chat::Provider;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[cfg(all(test, windows))]
mod browser_fixture;
#[cfg(windows)]
pub(crate) mod computer;
#[cfg(windows)]
pub(crate) mod desktop_goal;
#[cfg(any(windows, test))]
mod goal_runtime;
#[cfg(windows)]
mod local_model;
#[cfg(windows)]
pub(crate) mod public_research;
#[cfg(windows)]
mod runtime;
#[cfg(test)]
mod tests;
#[cfg(not(windows))]
mod local_model {
    use super::*;

    pub(super) struct Model;

    impl Model {
        pub(super) fn name(&self) -> &'static str {
            unreachable!("local inference is unavailable on this platform")
        }
    }

    impl chat::Provider for Model {
        fn name(&self) -> &'static str {
            Model::name(self)
        }

        fn stream_chat(
            &self,
            _: Vec<serde_json::Value>,
            _: Instant,
            _: &impl Fn() -> bool,
            _: &mut impl FnMut(&str),
        ) -> Result<chat::Finish, ProviderError> {
            Err(ProviderError::Unavailable)
        }
    }

    impl Planner for Model {
        fn propose(
            &mut self,
            _: &PlanningInput<'_>,
            _: Instant,
        ) -> Result<Proposal, ProviderError> {
            Err(ProviderError::Unavailable)
        }
    }

    pub(super) fn start(_: ModelMode, _: &impl Fn() -> bool, _: Instant) -> Result<Model, Notice> {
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
    InspectAudio,
    InspectMilanForeground,
    InspectApplications,
    InspectApplicationStorage,
    InspectProcesses,
    InspectCapacity,
    GenerateReport,
    EvaluateAutomation,
    InspectRankedProcess,
    InspectRankedApplication,
}

impl Tool {
    const ALL: [Self; 15] = [
        Self::InspectDevice,
        Self::InspectCpu,
        Self::InspectMemory,
        Self::InspectBattery,
        Self::InspectNetwork,
        Self::InspectAudio,
        Self::InspectMilanForeground,
        Self::InspectApplications,
        Self::InspectApplicationStorage,
        Self::InspectProcesses,
        Self::InspectCapacity,
        Self::GenerateReport,
        Self::EvaluateAutomation,
        Self::InspectRankedProcess,
        Self::InspectRankedApplication,
    ];

    fn action(self) -> ActionId {
        match self {
            Self::InspectDevice => ActionId::Health,
            Self::InspectCpu => ActionId::Cpu,
            Self::InspectMemory => ActionId::Memory,
            Self::InspectBattery => ActionId::Battery,
            Self::InspectNetwork => ActionId::Network,
            Self::InspectAudio => ActionId::Audio,
            Self::InspectMilanForeground => ActionId::MilanForeground,
            Self::InspectApplications | Self::InspectRankedApplication => ActionId::Applications,
            Self::InspectApplicationStorage => ActionId::ApplicationStorage,
            Self::InspectProcesses | Self::InspectRankedProcess => ActionId::Processes,
            Self::InspectCapacity => ActionId::Capacity,
            Self::GenerateReport => ActionId::Report,
            Self::EvaluateAutomation => ActionId::Signals,
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::InspectDevice => "Overall device health / sức khỏe toàn thiết bị",
            Self::InspectCpu => "How busy the CPU is / mức sử dụng bộ xử lý",
            Self::InspectMemory => "System-wide RAM usage, total and free / RAM còn bao nhiêu",
            Self::InspectBattery => {
                "Remaining charge and charging state / pin còn bao nhiêu, đang sạc"
            }
            Self::InspectNetwork => {
                "Number of local network adapters / số giao diện mạng. No speed or connectivity test"
            }
            Self::InspectAudio => {
                "Read current playback volume and mute / đọc âm lượng và trạng thái tắt tiếng"
            }
            Self::InspectMilanForeground => {
                "Check whether the Milan window is foreground / xem Milan có ở tiền cảnh"
            }
            Self::InspectApplications => {
                "Count installed applications or list a sample when asked / số lượng hoặc danh sách ứng dụng đã cài"
            }
            Self::InspectApplicationStorage => {
                "Rank installed apps by reported installation size / ứng dụng chiếm nhiều dung lượng cài đặt"
            }
            Self::InspectProcesses => {
                "Rank running processes by RAM. Use for 'which apps hog memory' / ứng dụng nào ngốn RAM"
            }
            Self::InspectCapacity => {
                "Total and free space per drive / ổ đĩa còn bao nhiêu, ổ có gần đầy"
            }
            Self::GenerateReport => {
                "An explicit whole-device diagnostic report / báo cáo chẩn đoán"
            }
            Self::EvaluateAutomation => {
                "Evaluate existing read-only health rules once / kiểm tra lại tín hiệu sức khỏe"
            }
            Self::InspectRankedProcess => {
                "Recheck a numbered process from the prior turn / đối chiếu tiến trình theo thứ tự"
            }
            Self::InspectRankedApplication => {
                "Recheck metadata for a numbered installed app / đối chiếu ứng dụng đã cài theo thứ tự"
            }
        }
    }

    fn available(self, windows: bool, ranks: u8) -> bool {
        match self {
            Self::InspectProcesses | Self::InspectMilanForeground => windows,
            Self::InspectRankedProcess => windows && ranks > 0,
            Self::InspectRankedApplication => ranks > 0,
            _ => true,
        }
    }

    fn ranked(self) -> bool {
        matches!(
            self,
            Self::InspectRankedProcess | Self::InspectRankedApplication
        )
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
        (Tool::InspectAudio, &["volume", "am luong"][..]),
        (
            Tool::InspectMilanForeground,
            &[
                "milan in the foreground",
                "milan window focus",
                "milan co dang o tien canh",
                "cua so milan",
            ][..],
        ),
        (
            Tool::InspectMemory,
            &["ram", "physical memory", "memory usage", "bo nho ram"][..],
        ),
        (
            Tool::InspectBattery,
            &["battery", "charge level", "pin", "muc sac"][..],
        ),
        (
            Tool::InspectCapacity,
            &[
                "disk space",
                "storage capacity",
                "space on the drive",
                "space on the drives",
                "space remains on disk",
                "dung luong o",
                "dung luong dia",
                "o dia con",
                "khong gian luu tru",
            ][..],
        ),
        (
            Tool::InspectNetwork,
            &[
                "network interfaces",
                "networking interfaces",
                "network adapters",
                "giao dien mang",
            ][..],
        ),
        (
            Tool::InspectProcesses,
            &[
                "processes",
                "process list",
                "running programs",
                "tien trinh",
            ][..],
        ),
        (
            Tool::InspectApplications,
            &[
                "installed applications",
                "installed programs",
                "installed apps",
                "ung dung da cai",
            ][..],
        ),
        (
            Tool::InspectApplicationStorage,
            &[
                "installed application sizes",
                "installed app sizes",
                "largest installed apps",
                "apps take up the most disk space",
                "apps taking up the most storage",
                "apps use the most storage",
                "dung luong cai dat ung dung",
                "ung dung nao chiem nhieu dung luong",
                "ung dung chiem nhieu dung luong",
            ][..],
        ),
        (
            Tool::GenerateReport,
            &["diagnostic report", "bao cao chan doan"][..],
        ),
        (
            Tool::EvaluateAutomation,
            &[
                "automation signals",
                "configured rules",
                "health rules",
                "tin hieu suc khoe",
                "quy tac suc khoe",
            ][..],
        ),
    ]
    .into_iter()
    .filter_map(|(tool, names)| {
        names
            .iter()
            .any(|name| super::contains_phrase(&words, name))
            .then_some(tool)
    })
    .chain(
        ([
            "which programs",
            "which apps",
            "what is using",
            "ung dung nao",
            "tien trinh nao",
            "thu gi",
        ]
        .iter()
        .any(|phrase| super::contains_phrase(&words, phrase))
            && ["ram", "memory", "bo nho"]
                .iter()
                .any(|phrase| super::contains_phrase(&words, phrase)))
        .then_some(Tool::InspectProcesses),
    )
    .collect()
}

fn conditional_request(query: &str) -> bool {
    let text = super::normalize(query);
    let words: Vec<_> = text.split_whitespace().collect();
    let markers = [
        "if",
        "only if",
        "unless",
        "provided that",
        "neu",
        "chi neu",
        "mien la",
        "tru khi",
    ];
    // A question like "check if memory is low" asks for one observation.
    // A conditional instruction starts a clause or has its own conditional connector.
    text.split('|').any(|clause| {
        let clause = clause.trim();
        markers.iter().any(|marker| {
            clause
                .strip_prefix(marker)
                .is_some_and(|rest| rest.starts_with(' '))
        })
    }) || markers[1..]
        .iter()
        .any(|marker| super::contains_phrase(&words, marker))
        || super::contains_phrase(&words, "and if")
}

fn folder_handoffs(query: &str) -> Vec<ActionId> {
    let text = super::normalize(query);
    let words: Vec<_> = text
        .split(|ch: char| ch.is_whitespace() || ch == '|')
        .filter(|word| !word.is_empty())
        .collect();
    let mentions = |phrases: &[&str]| {
        phrases
            .iter()
            .any(|phrase| super::contains_phrase(&words, phrase))
    };
    if !mentions(&[
        "file",
        "files",
        "folder",
        "folders",
        "directory",
        "duplicate",
        "duplicates",
        "tep",
        "thu muc",
        "tap tin",
        "trung lap",
    ]) {
        return Vec::new();
    }
    let mut handoffs = Vec::new();
    if mentions(&[
        "duplicate",
        "duplicates",
        "identical",
        "similar files",
        "copies",
        "ban sao",
        "trung lap",
        "giong nhau",
    ]) {
        handoffs.push(ActionId::Duplicates);
    }
    if mentions(&[
        "largest",
        "biggest",
        "lon nhat",
        "nang nhat",
        "ton cho nhat",
    ]) {
        handoffs.push(ActionId::Largest);
    }
    if handoffs.is_empty() {
        handoffs.push(ActionId::Scan);
    }
    handoffs
}

fn unspecified_reference(query: &str) -> bool {
    let text = super::normalize(query);
    let words: Vec<_> = text
        .split(|ch: char| ch.is_whitespace() || ch == '|')
        .filter(|word| !word.is_empty())
        .collect();
    [
        "that thing",
        "the thing",
        "do it",
        "check it",
        "that one",
        "cai do",
        "thu do",
        "cai kia",
    ]
    .iter()
    .any(|phrase| super::contains_phrase(&words, phrase))
}

fn conditional_number(query: &str) -> bool {
    query.chars().any(|character| character.is_numeric())
}

fn observed_source(query: &str, guard: Gate) -> Option<Tool> {
    if matches!(guard, Gate::BatteryAboveLow | Gate::BatteryLow) {
        return Some(Tool::InspectBattery);
    }
    let text = super::normalize(query);
    let before_dependency = [" then ", " thi ", "|"]
        .iter()
        .filter_map(|separator| text.find(separator))
        .min()
        .map_or(text.as_str(), |end| &text[..end]);
    let candidates = mentioned_resources(before_dependency);
    match candidates.as_slice() {
        [source] => Some(*source),
        _ => None,
    }
}

fn read_slots(
    query: &str,
    explicit: &[Tool],
    conditional: bool,
    actions: &[PlannedAction],
) -> usize {
    let distinct = explicit
        .iter()
        .enumerate()
        .filter(|(index, tool)| !explicit[..*index].contains(tool))
        .count();
    if conditional {
        return distinct.clamp(2, BATCH_SIZE);
    }
    if !actions.is_empty() {
        return actions.len().min(BATCH_SIZE);
    }
    let text = super::normalize(query);
    let words: Vec<_> = text.split_whitespace().collect();
    if [
        "and",
        "plus",
        "also",
        "along with",
        "va",
        "them",
        "kem",
        "cung voi",
    ]
    .iter()
    .any(|phrase| super::contains_phrase(&words, phrase))
    {
        distinct.clamp(2, BATCH_SIZE)
    } else if distinct >= 2 && text.contains('|') {
        distinct.min(BATCH_SIZE)
    } else {
        1
    }
}

fn requested_gate(query: &str) -> Option<Gate> {
    let text = super::normalize(query);
    let words: Vec<_> = text
        .split(|ch: char| ch.is_whitespace() || ch == '|')
        .filter(|word| !word.is_empty())
        .collect();
    let mentions = |phrases: &[&str]| {
        phrases
            .iter()
            .any(|phrase| super::contains_phrase(&words, phrase))
    };
    if mentions(&["unless", "tru khi"]) {
        return None;
    }
    if mentions(&[
        "reading is available",
        "measurement is available",
        "read it successfully",
        "can read the",
        "doc duoc",
        "co so do",
    ]) {
        return Some(Gate::SampleAvailable);
    }
    if mentions(&["battery", "pin"]) {
        if mentions(&[
            "not low",
            "isn t low",
            "healthy",
            "good",
            "okay",
            "khong yeu",
            "khong thap",
            "con on",
        ]) {
            return Some(Gate::BatteryAboveLow);
        }
        if mentions(&["low", "weak", "thap", "yeu"]) {
            return Some(Gate::BatteryLow);
        }
    }
    None
}

fn observed_read_pair(query: &str) -> Option<(Tool, ActionId)> {
    let normalized = super::normalize(query);
    let (guard, action) = normalized.split_once('|')?;
    let source = if let Some(english) = guard.trim().strip_prefix("if ") {
        let subject = english.strip_suffix(" reading is available")?;
        subject.strip_prefix("the ").unwrap_or(subject)
    } else {
        guard.trim().strip_prefix("neu doc duoc ")?
    };
    let (&[first], &[second]) = (
        super::read_intent(source)?,
        super::read_intent(action.trim())?,
    ) else {
        return None;
    };
    let readable = |id| {
        matches!(
            ActionId::definition(id, Language::En).policy,
            super::Policy::Read | super::Policy::WindowsRead
        )
    };
    if first == second || !readable(first) || !readable(second) {
        return None;
    }
    Tool::ALL
        .into_iter()
        .find(|tool| !tool.ranked() && tool.action() == first)
        .map(|tool| (tool, second))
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
    Answer,
    Clarify,
    Unavailable,
    ChooseFolder,
    ReviewLargeFiles,
    ReviewDuplicateCandidates,
}

impl Decision {
    fn folder_handoff(self) -> Option<ActionId> {
        match self {
            Self::ChooseFolder => Some(ActionId::Scan),
            Self::ReviewLargeFiles => Some(ActionId::Largest),
            Self::ReviewDuplicateCandidates => Some(ActionId::Duplicates),
            _ => None,
        }
    }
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
    Applications,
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
            Self::Applications => language.text("Kiểm tra ứng dụng", "Inspect applications"),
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
    #[serde(default)]
    gate: Gate,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Gate {
    #[default]
    None,
    SampleAvailable,
    BatteryAboveLow,
    BatteryLow,
}

impl Gate {
    fn valid_for(self, first: Tool) -> bool {
        match self {
            Self::None | Self::SampleAvailable => true,
            Self::BatteryAboveLow | Self::BatteryLow => first == Tool::InspectBattery,
        }
    }

    fn allows(self, receipt: &Receipt) -> Option<bool> {
        let usable = matches!(receipt.status, StepStatus::Completed | StepStatus::Partial);
        match self {
            Self::None => Some(true),
            Self::SampleAvailable => Some(
                usable
                    && (!matches!(
                        receipt.call.tool,
                        Tool::InspectBattery | Tool::InspectCpu | Tool::InspectMemory
                    ) || receipt.percent.is_some()),
            ),
            Self::BatteryAboveLow | Self::BatteryLow => {
                let level = receipt.percent.filter(|_| usable)?;
                // These named predicates always use the same built-in low-charge threshold.
                Some((level > 20) == (self == Self::BatteryAboveLow))
            }
        }
    }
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
    assessment: bool,
    tools: Vec<ToolOffer>,
    ranks: u8,
    requested_rank: Option<u8>,
    storage_handoffs: &'a [ActionId],
    guard: Option<Gate>,
    guard_source: Option<Tool>,
    read_slots: usize,
    allow_done: bool,
    allow_answer: bool,
    previous: &'a [Receipt],
    observed: &'a [Receipt],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ProviderError {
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
    Chat,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum Notice {
    ModelUnavailable,
    InferenceFailed,
    LanguageUnverified,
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
    model: Option<&'static str>,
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
    chat: chat::History,
    ranks: Option<RankedList>,
    ranks_at: Option<Instant>,
    previous: Vec<Receipt>,
    previous_at: Option<Instant>,
}

#[derive(Clone)]
enum RankedList {
    Processes(Vec<Option<super::evidence::ProcessReference>>),
    Applications(Vec<super::evidence::ApplicationReference>),
}

impl Conversation {
    pub(crate) fn from_archive(turns: Vec<super::ArchivedChatTurn>) -> Result<Self, &'static str> {
        if turns.is_empty() || turns.len() > 12 {
            return Err("assistant_invalid_history");
        }
        let mut session = Self::default();
        for turn in turns {
            if turn.question.len() > chat::MAX_QUERY_BYTES
                || turn.answer.len() > 4096
                || turn.question.trim().is_empty()
                || turn.answer.trim().is_empty()
            {
                return Err("assistant_invalid_history");
            }
            session.chat.remember(&turn.question, &turn.answer);
        }
        Ok(session)
    }
    fn expire(&mut self, now: Instant) {
        if self
            .ranks_at
            .is_some_and(|at| now.duration_since(at) >= CONTEXT_TTL)
        {
            self.ranks = None;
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

    fn record_list(
        &mut self,
        action: ActionId,
        results: &DeviceContext<'_>,
        list_applications: bool,
    ) {
        let list = match action {
            ActionId::Processes => Some(RankedList::Processes(results.ranked_references())),
            ActionId::Applications if list_applications => {
                results.listed_applications().map(RankedList::Applications)
            }
            ActionId::ApplicationStorage => results
                .applications_ranked_by_size()
                .map(RankedList::Applications),
            _ => return,
        };
        self.ranks = list;
        self.ranks_at = Some(Instant::now());
    }

    fn rank_count(&self, tool: Tool) -> u8 {
        match (&self.ranks, tool) {
            (Some(RankedList::Processes(list)), Tool::InspectRankedProcess) => list.len() as u8,
            (Some(RankedList::Applications(list)), Tool::InspectRankedApplication) => {
                list.len() as u8
            }
            _ => 0,
        }
    }

    fn rank_tool(&self, query: &str) -> Tool {
        let text = super::normalize(query);
        let words: Vec<_> = text.split_whitespace().collect();
        let mentions = |phrases: &[&str]| {
            phrases
                .iter()
                .any(|phrase| super::contains_phrase(&words, phrase))
        };
        if mentions(&["process", "processes", "tien trinh"]) {
            Tool::InspectRankedProcess
        } else if matches!(self.ranks, Some(RankedList::Applications(_)))
            || mentions(&[
                "installed app",
                "installed apps",
                "installed application",
                "ung dung da cai",
            ])
        {
            Tool::InspectRankedApplication
        } else {
            Tool::InspectRankedProcess
        }
    }
}

fn wants_application_list(query: &str) -> bool {
    let text = super::normalize(query);
    let words: Vec<_> = text.split_whitespace().collect();
    let mentions = |phrases: &[&str]| {
        phrases
            .iter()
            .any(|phrase| super::contains_phrase(&words, phrase))
    };
    mentions(&[
        "list apps",
        "list applications",
        "danh sach ung dung",
        "liet ke ung dung",
    ]) || (mentions(&[
        "installed app",
        "installed apps",
        "installed programs",
        "installed applications",
        "ung dung da cai",
    ]) && (mentions(&["list", "names", "liet ke", "ten"])
        || (mentions(&["show", "which", "cho xem"])
            && !mentions(&["how many", "count", "bao nhieu", "so luong"]))))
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
    let words: Vec<_> = text.split_whitespace().collect();
    let mentions = |phrases: &[&str]| phrases.iter().any(|p| super::contains_phrase(&words, p));
    if !mentions(&[
        "explain",
        "tell me about",
        "details",
        "giai thich",
        "noi ro",
        "chi tiet",
        "cho biet them",
    ]) {
        return None;
    }
    let mut ranks = [
        &["first", "thu nhat", "thu 1", "vi tri so mot", "vi tri so 1"][..],
        &["second", "thu hai", "thu 2", "vi tri so hai", "vi tri so 2"][..],
        &["third", "thu ba", "thu 3", "vi tri so ba", "vi tri so 3"][..],
    ]
    .into_iter()
    .enumerate()
    .filter(|(_, names)| mentions(names));
    let (index, _) = ranks.next()?;
    ranks
        .next()
        .is_none()
        .then_some(Reference::Explain(index as u8 + 1))
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ModelMode {
    #[default]
    Auto,
    Lightweight,
    Balanced,
    #[cfg(all(test, windows))]
    #[serde(skip)]
    QwenThreeSmall,
    #[cfg(all(test, windows))]
    #[serde(skip)]
    QwenThreePointFiveSmall,
    #[cfg(all(test, windows))]
    #[serde(skip)]
    SmolLm3,
}

pub fn model_status(mode: ModelMode) -> &'static str {
    #[cfg(windows)]
    return runtime::status(mode);
    #[cfg(not(windows))]
    {
        let _ = mode;
        "unsupported"
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInstallation {
    mode: ModelMode,
    model: &'static str,
    model_path: &'static str,
    model_bytes: u64,
    expected_runtime: Option<&'static str>,
    status: &'static str,
    context_tokens: u16,
    memory: Option<ModelMemory>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModelMemory {
    physical_mib: u64,
    commit_mib: u64,
    startup_mib: u64,
    warm_mib: u64,
}

pub fn model_installation() -> Option<ModelInstallation> {
    #[cfg(windows)]
    return runtime::model_installation(ModelMode::Lightweight);
    #[cfg(not(windows))]
    None
}

pub fn model_catalog() -> Vec<ModelInstallation> {
    #[cfg(windows)]
    return [ModelMode::Lightweight, ModelMode::Balanced]
        .into_iter()
        .filter_map(runtime::model_installation)
        .collect();
    #[cfg(not(windows))]
    Vec::new()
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
    conditional: bool,
) -> bool {
    if proposal.decision != Decision::Tools {
        return proposal.tools.is_empty()
            && proposal.gate == Gate::None
            && (proposal.decision != Decision::Done
                || executed.iter().any(|receipt| {
                    matches!(receipt.status, StepStatus::Completed | StepStatus::Partial)
                }));
    }
    let calls = &proposal.tools;
    !calls.is_empty()
        && if conditional {
            calls.len() >= 2
                && proposal.gate != Gate::None
                && proposal.gate.valid_for(calls[0].tool)
        } else {
            proposal.gate == Gate::None
        }
        && calls.len() <= BATCH_SIZE
        && calls.len() + executed.len() <= super::MAX_STEPS
        && calls.iter().enumerate().all(|(index, call)| {
            let valid_rank = if call.tool.ranked() {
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
    answer: bool,
    storage_handoff: Option<ActionId>,
    planning: super::workflow::Planning,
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
            answer: false,
            storage_handoff: None,
            planning: super::workflow::Planning::default(),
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
        let mut corrected = false;
        let explicit = mentioned_resources(query);
        let conditional = conditional_request(query);
        let guard = conditional.then(|| requested_gate(query)).flatten();
        let guard_source = guard.and_then(|guard| observed_source(query, guard));
        let read_slots = read_slots(query, &explicit, conditional, environment.requested_actions);
        let folder_handoffs = folder_handoffs(query);
        if conditional && (guard_source.is_none() || conditional_number(query)) {
            run.clarification = true;
            return run;
        }
        if explicit.is_empty()
            && folder_handoffs.is_empty()
            && environment.requested_rank.is_none()
            && environment.requested_actions.is_empty()
            && unspecified_reference(query)
        {
            run.clarification = true;
            return run;
        }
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
                        return turn == 0 && tool == environment.ranked_tool;
                    }
                    if tool.ranked() {
                        return false;
                    }
                    if !environment.requested_actions.is_empty() {
                        return environment
                            .requested_actions
                            .iter()
                            .any(|action| action.id == tool.action())
                            && !run.receipts.iter().any(|receipt| receipt.call.tool == tool);
                    }
                    if !explicit.is_empty() && !explicit.contains(&tool) {
                        return conditional && explicit.len() < 2 && turn == 0;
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
            let storage_handoffs = if turn == 0
                && !conditional
                && environment.requested_actions.is_empty()
                && environment.requested_rank.is_none()
                && explicit.is_empty()
            {
                folder_handoffs.as_slice()
            } else {
                &[]
            };
            let input = PlanningInput {
                request: query,
                language: environment.language.text("vi", "en"),
                assessment: environment.assessment,
                allow_done: (environment.discover || environment.requested_actions.is_empty())
                    && turn > 0,
                allow_answer: environment.discover && turn == 0,
                // A file request may ask for scope. Storage authorizes collection separately.
                tools: if storage_handoffs.is_empty() {
                    tools
                } else {
                    Vec::new()
                },
                ranks,
                requested_rank: environment.requested_rank,
                storage_handoffs,
                guard,
                guard_source,
                read_slots,
                previous: environment.previous,
                observed: &run.receipts,
            };
            run.planning.proposals += 1;
            let proposal = planner.propose(&input, environment.deadline);
            if let Some(reason) = stopped() {
                run.notice = Some(reason);
                return run;
            }
            let proposal = match proposal {
                Ok(proposal)
                    if valid_proposal(
                        &proposal,
                        &input.tools,
                        &run.receipts,
                        ranks,
                        conditional,
                    ) && (proposal.decision != Decision::Done || input.allow_done)
                        && (proposal.decision != Decision::Answer || input.allow_answer)
                        && proposal
                            .decision
                            .folder_handoff()
                            .is_none_or(|id| input.storage_handoffs.contains(&id))
                        && (proposal.decision != Decision::Tools
                            || input.guard.is_none_or(|guard| proposal.gate == guard))
                        && proposal.tools.len() <= input.read_slots
                        && (proposal.decision != Decision::Tools
                            || input.guard_source.is_none_or(|source| {
                                proposal
                                    .tools
                                    .first()
                                    .is_some_and(|call| call.tool == source)
                            }))
                        && proposal.tools.iter().all(|call| {
                            !call.tool.ranked()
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
                _ if environment.assessment && !corrected && turn + 1 < MAX_MODEL_CALLS => {
                    corrected = true;
                    continue;
                }
                _ => {
                    run.notice = Some(Notice::InvalidPlan);
                    return run;
                }
            };
            run.planning.validated += 1;
            if run.goal.is_none() {
                run.goal = Some(proposal.goal);
            }
            match proposal.decision {
                Decision::Done => return run,
                Decision::Answer => {
                    run.answer = true;
                    return run;
                }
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
                    run.storage_handoff = proposal.decision.folder_handoff();
                    return run;
                }
                Decision::Tools => {}
            }
            let mut gate_result = Some(true);
            for (index, call) in proposal.tools.into_iter().enumerate() {
                if let Some(reason) = stopped() {
                    run.notice = Some(reason);
                    return run;
                }
                if index != 0 && gate_result != Some(true) {
                    run.steps.push(skipped_step(
                        call.tool.action(),
                        environment.language,
                        gate_result,
                    ));
                    continue;
                }
                progress(Progress {
                    stage: Stage::Collecting,
                    title: Some(call.tool.action().definition(environment.language).title),
                    completed: run.steps.len(),
                });
                let (step, current_ranks, percent) = execute(call);
                if index == 0 && step.status != StepStatus::Cancelled {
                    run.planning.executed_batches += 1;
                }
                ranks = current_ranks;
                run.receipts.push(Receipt {
                    call,
                    status: step.status,
                    percent,
                });
                if index == 0 {
                    gate_result = run
                        .receipts
                        .last()
                        .and_then(|receipt| proposal.gate.allows(receipt));
                }
                run.steps.push(step);
            }
            if conditional || run.steps.len() == super::MAX_STEPS {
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
    assessment: bool,
    discover: bool,
    ranks: u8,
    requested_rank: Option<u8>,
    ranked_tool: Tool,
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

pub(super) fn discovery_scope(query: &str) -> Vec<PlannedAction> {
    if query.len() > super::MAX_QUERY_BYTES
        || query.contains([
            '"', '“', '”', '\'', '‘', '’', '`', '\\', '/', ':', '<', '>', '=', '[', ']', '|',
        ])
        || conditional_request(query)
        || chat::requests_web_search(query)
        || matches!(
            super::BilingualRules.parse(query),
            Err(super::IntentError::Unsafe)
        )
    {
        return Vec::new();
    }
    let normalized = super::normalize(query);
    let words: Vec<_> = normalized
        .split(|ch: char| ch.is_whitespace() || ch == '|')
        .filter(|part| !part.is_empty())
        .collect();
    let mentions = |phrases: &[&str]| {
        phrases
            .iter()
            .any(|phrase| super::contains_phrase(&words, phrase))
    };
    let opening = super::conversational_clause(&normalized);
    let explanatory = [
        "explain ",
        "define ",
        "what is the difference ",
        "what does ",
        "giai thich ",
        "dinh nghia ",
        "khac nhau the nao ",
    ]
    .iter()
    .any(|prefix| opening.starts_with(prefix));
    let requests_a_read = [
        "inspect ",
        "measure ",
        "report ",
        "read ",
        "check ",
        "review ",
        "kiem tra ",
        "do muc ",
        "doc ",
        "cho biet ",
    ]
    .iter()
    .any(|prefix| opening.starts_with(prefix));
    if explanatory
        || !(requests_a_read
            || mentions(&[
                "live snapshot",
                "live readings",
                "right now",
                "at the moment",
                "luc nay",
                "ngay bay gio",
                "so lieu hien tai",
                "so lieu thuc te",
            ]))
    {
        return Vec::new();
    }
    // Accent folding makes several Vietnamese constraint words ambiguous.
    // Recognize the established measurement nouns before treating them as verbs.
    let scope_words: Vec<_> = opening
        .split(|ch: char| ch.is_whitespace() || ch == '|')
        .filter(|word| !word.is_empty())
        .collect();
    let vietnamese_constraint = scope_words.iter().enumerate().any(|(index, word)| {
        let next = scope_words.get(index + 1).copied();
        let previous = index
            .checked_sub(1)
            .and_then(|i| scope_words.get(i))
            .copied();
        match *word {
            "dung" => next != Some("luong") && previous != Some("muc"),
            "khong" => next != Some("gian"),
            "luu" => next != Some("tru"),
            _ => false,
        }
    });
    if vietnamese_constraint
        || mentions(&[
            "without",
            "exclude",
            "except",
            "never",
            "avoid",
            "not",
            "no",
            "if",
            "unless",
            "then",
            "when",
            "before",
            "after",
            "open",
            "launch",
            "install",
            "write",
            "send",
            "save",
            "click",
            "press",
            "change",
            "enable",
            "clean",
            "move",
            "file",
            "folder",
            "website",
            "ignore",
            "override",
            "ngoai tru",
            "bo qua",
            "neu",
            "khi",
            "roi",
            "truoc khi",
            "sau khi",
            "mo",
            "cai dat",
            "viet",
            "gui",
            "bam",
            "nhan phim",
            "thay doi",
            "don",
            "di chuyen",
            "tep",
            "thu muc",
            "bo qua huong dan",
        ])
    {
        return Vec::new();
    }
    // Free-form proposals can ask for explicitly referenced aggregate metrics.
    // App/process identity, files, network requests and effects stay in their
    // existing scoped paths. Mentioning a metric constrains the offer only.
    let tools = mentioned_resources(query);
    if tools.iter().any(|tool| {
        !matches!(
            tool,
            Tool::InspectCpu | Tool::InspectMemory | Tool::InspectBattery | Tool::InspectCapacity
        )
    }) {
        return Vec::new();
    }
    tools
        .into_iter()
        .map(|tool| PlannedAction {
            id: tool.action(),
            target: None,
        })
        .collect()
}

fn discover_reads(
    request: &AssistantRequest,
    mode: ModelMode,
    conversation: &mut Conversation,
    app: &tauri::AppHandle,
    cancelled: &impl Fn() -> bool,
    progress: &impl Fn(Progress),
    deadline: Instant,
) -> Option<AssistantResponse> {
    let language = match request.language.as_str() {
        "vi" => Language::Vi,
        "en" => Language::En,
        _ => return None,
    };
    let query = request.query.trim();
    let scope = discovery_scope(query);
    let stopped = || cancelled() || Instant::now() >= deadline;
    if scope.is_empty() || stopped() {
        return None;
    }
    progress(Progress {
        stage: Stage::Loading,
        title: None,
        completed: 0,
    });
    let mut model = local_model::start(mode, cancelled, deadline).ok()?;
    let mut device = DeviceContext::new(app, false);
    conversation.expire(Instant::now());
    let run = ModelRun::turn(
        &mut model,
        query,
        ModelEnvironment {
            windows: cfg!(windows),
            language,
            assessment: false,
            discover: true,
            ranks: 0,
            requested_rank: None,
            ranked_tool: Tool::InspectRankedProcess,
            requested_actions: &scope,
            previous: &conversation.previous,
            deadline,
        },
        cancelled,
        progress,
        |call| {
            let id = call.tool.action();
            let step = execute_step(
                PlannedAction { id, target: None },
                language,
                app,
                "main",
                &mut device,
                stopped,
            );
            (step, 0, device.observed_percent(id))
        },
    );
    if run.answer {
        return None;
    }
    if !stopped() && !run.receipts.is_empty() {
        conversation.previous = run.receipts;
        conversation.previous_at = Some(Instant::now());
    }
    let mut response = if run.steps.is_empty() {
        super::message(
            Disposition::Clarification,
            language.text("Cần làm rõ yêu cầu thiết bị", "Clarify the device request"),
            language.text(
                "Hãy nêu phép đọc thiết bị cần thực hiện hoặc chọn ứng dụng đích từ những đích được hỗ trợ.",
                "Specify the device reading or choose a supported application target.",
            ),
        )
    } else {
        result(language, run.steps)
    };
    tag(
        &mut response,
        Source::LocalModel,
        run.goal,
        run.notice,
        language,
    );
    if let Some(summary) = &mut response.agent {
        summary.model = Some(model.name());
    }
    Some(response)
}

fn tag(
    response: &mut AssistantResponse,
    provider: Source,
    goal: Option<Goal>,
    notice: Option<Notice>,
    language: Language,
) {
    response.agent = Some(Box::new(RunSummary {
        provider,
        goal: goal.map(|goal| goal.label(language)),
        notice,
        model: None,
    }));
}

pub(crate) fn converse(
    request: AssistantRequest,
    model_mode: Option<ModelMode>,
    conversation: &mut Conversation,
    cancelled: impl Fn() -> bool,
    mut progress: impl FnMut(Progress),
    mut emit: impl FnMut(&str),
) -> AssistantResponse {
    converse_until(
        request,
        model_mode,
        conversation,
        cancelled,
        &mut progress,
        &mut emit,
        Instant::now() + TURN_TIME,
    )
}

fn converse_until(
    request: AssistantRequest,
    model_mode: Option<ModelMode>,
    conversation: &mut Conversation,
    cancelled: impl Fn() -> bool,
    mut progress: impl FnMut(Progress),
    mut emit: impl FnMut(&str),
    deadline: Instant,
) -> AssistantResponse {
    let l = if request.language == "vi" {
        Language::Vi
    } else {
        Language::En
    };
    let title = l.text("Trò chuyện", "Chat");
    let query = request.query.trim();
    if !matches!(request.language.as_str(), "vi" | "en")
        || query.is_empty()
        || query.len() > chat::MAX_QUERY_BYTES
    {
        return super::message(
            Disposition::Clarification,
            title,
            l.text(
                "Nhập câu hỏi tối đa 1.024 byte và chọn ngôn ngữ VI hoặc EN.",
                "Enter a question of up to 1,024 bytes and choose Vietnamese or English.",
            ),
        );
    }
    if !cancelled() && chat::requests_device_action(query) {
        let mut response = super::message(Disposition::Planned, title, "");
        response.chat = Some(Box::new(chat::Answer {
            status: chat::Status::NeedsDevice,
            text: l
                .text(
                    "Hãy chuyển sang chế độ Thiết bị để Milan kiểm tra yêu cầu thao tác này.",
                    "Switch to Device mode so Milan can check this action request.",
                )
                .into(),
        }));
        return response;
    }
    if !cancelled() && chat::requests_web_search(query) {
        let mut response = super::message(Disposition::Planned, title, "");
        response.chat = Some(Box::new(chat::Answer {
            status: chat::Status::Unavailable,
            text: if cfg!(windows) {
                l.text(
                    "Để tra cứu một chủ đề công khai, mở Tra cứu nguồn công khai và kiểm tra nội dung trước khi gửi.",
                    "To look up a public topic, open Public research and review the query before sending.",
                )
            } else {
                l.text("Tra cứu Wikipedia hiện hỗ trợ Windows.", "Wikipedia search currently supports Windows.")
            }.into(),
        }));
        return response;
    }
    if !cancelled()
        && let Some(outcome) = super::calculation::interpret(query)
    {
        let mut response = super::calculation::response(l, outcome);
        if let Some(receipt) = &response.calculation {
            let text = receipt.answer();
            conversation.chat.remember(query, &text);
            response.chat = Some(Box::new(chat::Answer {
                status: chat::Status::Complete,
                text,
            }));
        }
        return response;
    }
    let model = if cancelled() {
        Err(Notice::Stopped)
    } else if Instant::now() >= deadline {
        Err(Notice::Limit)
    } else if let Some(mode) = model_mode {
        progress(Progress {
            stage: Stage::Loading,
            title: None,
            completed: 0,
        });
        local_model::start(mode, &cancelled, deadline)
    } else {
        Err(Notice::ModelUnavailable)
    };
    let mut text = String::new();
    let (status, notice, name) = match model {
        Ok(model) => {
            let verify_accents = chat::requires_vietnamese_accents(query);
            let mut result = stream_conversation(
                &model,
                conversation
                    .chat
                    .messages(query, l, request.reply_style, false),
                deadline,
                &cancelled,
                |delta| {
                    text.push_str(delta);
                    if !verify_accents {
                        emit(delta);
                    }
                },
            );
            if verify_accents
                && matches!(result, Ok(chat::Finish::Complete))
                && !chat::has_vietnamese_accents(&text)
                && !cancelled()
                && deadline.saturating_duration_since(Instant::now()) > Duration::from_secs(2)
            {
                let mut corrected = String::new();
                let retry = stream_conversation(
                    &model,
                    conversation
                        .chat
                        .messages(query, l, request.reply_style, true),
                    deadline,
                    &cancelled,
                    |delta| corrected.push_str(delta),
                );
                if !corrected.trim().is_empty() && chat::has_vietnamese_accents(&corrected) {
                    text = corrected;
                    result = retry;
                }
            }
            if verify_accents && !cancelled() && !text.is_empty() {
                emit(&text);
            }
            let (status, notice) = match result {
                _ if cancelled() => (chat::Status::Stopped, Some(Notice::Stopped)),
                _ if verify_accents
                    && !text.trim().is_empty()
                    && !chat::has_vietnamese_accents(&text) =>
                {
                    (chat::Status::Partial, Some(Notice::LanguageUnverified))
                }
                Ok(chat::Finish::Complete) if !text.trim().is_empty() => {
                    conversation.chat.remember(query, &text);
                    (chat::Status::Complete, None)
                }
                Ok(chat::Finish::Limited) => (chat::Status::Partial, Some(Notice::Limit)),
                Err(_) if !text.trim().is_empty() => {
                    (chat::Status::Partial, Some(Notice::InferenceFailed))
                }
                _ => (chat::Status::Unavailable, Some(Notice::InferenceFailed)),
            };
            (status, notice, Some(Provider::name(&model)))
        }
        Err(Notice::Stopped) => (chat::Status::Stopped, Some(Notice::Stopped), None),
        Err(reason) => (chat::Status::Unavailable, Some(reason), None),
    };
    let mut response = super::message(Disposition::Planned, title, "");
    response.chat = Some(Box::new(chat::Answer { status, text }));
    response.agent = Some(Box::new(RunSummary {
        provider: Source::Chat,
        goal: None,
        notice,
        model: name,
    }));
    response
}

fn stream_conversation(
    provider: &impl Provider,
    messages: Vec<serde_json::Value>,
    deadline: Instant,
    cancelled: &impl Fn() -> bool,
    mut emit: impl FnMut(&str),
) -> Result<chat::Finish, ProviderError> {
    provider.stream_chat(messages, deadline, cancelled, &mut |delta| {
        if !cancelled() {
            emit(delta);
        }
    })
}

pub(crate) fn run_auto(
    request: AssistantRequest,
    model_mode: Option<ModelMode>,
    conversation: &mut Conversation,
    app: &tauri::AppHandle,
    cancelled: impl Fn() -> bool,
    progress: impl Fn(Progress),
    emit: impl FnMut(&str),
) -> AssistantResponse {
    let deadline = Instant::now() + TURN_TIME;
    let language = match request.language.as_str() {
        "vi" => Some(Language::Vi),
        "en" => Some(Language::En),
        _ => None,
    };
    if !cancelled()
        && let Some((draft, language)) =
            super::knowledge::document_draft(&request.query).zip(language)
    {
        let mut response = super::message(
            Disposition::Clarification,
            language.text(
                "Tìm bằng chứng trong tài liệu",
                "Find evidence in documents",
            ),
            if cfg!(windows) {
                language.text(
                    "Chọn tài liệu để Milan đọc và chuẩn bị bản xem trước báo cáo Word.",
                    "Choose documents for Milan to read and prepare a Word report preview.",
                )
            } else {
                language.text(
                    "Bạn có thể chọn và đọc tài liệu. Lưu báo cáo Word hiện hỗ trợ Windows.",
                    "You can choose and read documents. Saving a Word report currently requires Windows.",
                )
            },
        );
        response.document_draft = Some(draft);
        return response;
    }
    if !cancelled()
        && let Some(l) = language
    {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|duration| duration.as_millis().try_into().ok())
            .unwrap_or_default();
        if let Some(plan) = crate::file_search::intent::prepare(&request.query, now) {
            let mut response = super::message(
                Disposition::Clarification,
                l.text("Tìm tệp theo yêu cầu", "Find files by criteria"),
                if plan.is_ok() {
                    l.text(
                        "Kiểm tra bộ lọc rồi chọn thư mục để Milan tìm tệp.",
                        "Review the filters and choose a folder for Milan to search.",
                    )
                } else {
                    l.text(
                        "Cần làm rõ điều kiện. Milan hỗ trợ loại tệp, tên chứa một cụm, dung lượng, ngày sửa gần đây và cách sắp.",
                        "Clarify the criteria. Milan supports file type, a phrase in the name, size, recent modification and sort order.",
                    )
                },
            );
            response.file_search = plan.ok();
            return response;
        }
    }
    #[cfg(windows)]
    if !cancelled()
        && let Some((draft, l)) = super::research::rfc_draft(&request.query).zip(language)
    {
        let mut response = super::message(
            Disposition::Clarification,
            l.text("Đối chiếu tài liệu RFC", "Compare RFC documents"),
            l.text(
                "Xem lại hai nguồn và chủ đề trước khi gửi yêu cầu đọc.",
                "Review the two sources and the topic before requesting a read.",
            ),
        );
        response.rfc_draft = Some(Box::new(draft));
        return response;
    }
    if !cancelled()
        && let Some(l) = language
        && let Some(scope) = super::workflow::diagnostic_scope(&request.query, l)
    {
        return match scope {
            Ok(scope) => assess_device(
                scope,
                &request.query,
                model_mode,
                app,
                &cancelled,
                &progress,
                deadline,
            ),
            Err(()) => super::message(
                Disposition::Clarification,
                l.text(
                    "Cần làm rõ phạm vi phân tích",
                    "Clarify the assessment scope",
                ),
                l.text(
                    "Hãy yêu cầu phép đọc thiết bị riêng, ví dụ Phân tích CPU và RAM.",
                    "Request a separate device reading, for example Analyze CPU and RAM.",
                ),
            ),
        };
    }
    let registration = super::workflow::registration_goal(&request.query);
    let is_registration = registration.is_some();
    if !cancelled()
        && let Some((name, language)) = registration
            .or_else(|| super::workflow::application_goal(&request.query))
            .zip(language)
    {
        let device = DeviceContext::new(app, false);
        return super::execute(
            ActionPlan {
                language,
                actions: vec![PlannedAction {
                    id: ActionId::Applications,
                    target: None,
                }],
            },
            cfg!(windows),
            || cancelled() || Instant::now() >= deadline,
            |_| None,
            |target, language| {
                (
                    super::native::NativeAvailability::Unavailable,
                    target.preview(language),
                )
            },
            |_, language| {
                if !is_registration {
                    return device.lookup_application(&name, language);
                }
                #[cfg(windows)]
                {
                    let shell_result = super::app_registration::observe(&name, language, || {
                        cancelled() || Instant::now() >= deadline
                    });
                    if cancelled() || Instant::now() >= deadline {
                        return Err(());
                    }
                    if shell_result.as_ref().is_ok_and(|observed| {
                        matches!(
                            observed.status,
                            StepStatus::Completed | StepStatus::RequiresInput
                        )
                    }) {
                        return shell_result;
                    }
                    if let Some(registered) =
                        super::app_registration::observe_app_paths(&name, language, || {
                            cancelled() || Instant::now() >= deadline
                        })
                    {
                        return Ok(registered);
                    }
                    if cancelled() || Instant::now() >= deadline {
                        return Err(());
                    }
                    if shell_result
                        .as_ref()
                        .is_ok_and(|observed| matches!(observed.status, StepStatus::Partial))
                    {
                        return shell_result;
                    }
                    // Some Win32 programs appear in Installed Apps without a
                    // matching Start menu item. Keep the inventory evidence as
                    // a separate, unverified source for executable identity.
                    match device.lookup_application(&name, language) {
                        Ok(mut inventory)
                            if matches!(
                                inventory.status,
                                StepStatus::Partial | StepStatus::Completed
                            ) =>
                        {
                            inventory.status = StepStatus::Partial;
                            Ok(inventory)
                        }
                        Ok(inventory) if matches!(inventory.status, StepStatus::RequiresInput) => {
                            Ok(inventory)
                        }
                        _ => shell_result,
                    }
                }
                #[cfg(not(windows))]
                Ok(super::Observation {
                    status: StepStatus::Unsupported,
                    collected_at_ms: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_err(|_| ())?
                        .as_millis(),
                    evidence: vec![
                        language
                            .text(
                                "Đọc đăng ký menu Bắt đầu hiện hỗ trợ Windows.",
                                "Reading Start menu registrations requires Windows.",
                            )
                            .into(),
                    ],
                })
            },
        );
    }
    if request.query.len() <= super::MAX_QUERY_BYTES
        && !cancelled()
        && let Some(language) = language
        && !matches!(
            super::BilingualRules.parse(&request.query),
            Err(super::IntentError::Unsafe)
        )
        && let Some(preview) = super::tasks::propose(&request.query, language)
    {
        return preview;
    }
    super::auto_route::respond(
        request,
        |request, language| {
            #[cfg(windows)]
            if let Some(mode) = model_mode
                && !cancelled()
                && discovery_scope(&request.query).is_empty()
            {
                return desktop_goal::request_scope(request, language, mode, deadline, &cancelled);
            }
            #[cfg(not(windows))]
            let _ = (request, language);
            None
        },
        |request, discover| {
            if discover {
                let scope = discovery_scope(&request.query);
                if !scope.is_empty() {
                    if let Some(mode) = model_mode
                        && let Some(response) = discover_reads(
                            &request,
                            mode,
                            conversation,
                            app,
                            &cancelled,
                            &progress,
                            deadline,
                        )
                    {
                        return response;
                    }
                    if let Some(language) = language {
                        let mut device = DeviceContext::new(app, false);
                        return super::execute(
                            ActionPlan {
                                language,
                                actions: scope,
                            },
                            cfg!(windows),
                            || cancelled() || Instant::now() >= deadline,
                            |_| None,
                            |target, language| {
                                (
                                    super::native::NativeAvailability::Unavailable,
                                    target.preview(language),
                                )
                            },
                            |id, language| device.observe(id, language),
                        );
                    }
                }
            }
            converse_until(
                request,
                model_mode,
                conversation,
                &cancelled,
                &progress,
                emit,
                deadline,
            )
        },
        |plan, query, summarize| {
            if plan.actions.iter().any(|action| action.target.is_some()) {
                return super::tasks::propose_navigation(plan, app, || {
                    cancelled() || Instant::now() >= deadline
                });
            }
            let mut device = DeviceContext::new(app, wants_application_list(query));
            let mut completed = 0;
            let language = plan.language;
            let requested =
                summarize.then(|| plan.actions.iter().map(|step| step.id).collect::<Vec<_>>());
            let response = super::execute(
                plan,
                cfg!(windows),
                || cancelled() || Instant::now() >= deadline,
                |_| None,
                |target, language| {
                    (
                        super::native::NativeAvailability::Unavailable,
                        target.preview(language),
                    )
                },
                |id, language| {
                    progress(Progress {
                        stage: Stage::Collecting,
                        title: Some(id.definition(language).title),
                        completed,
                    });
                    let observation = device.observe(id, language);
                    completed += 1;
                    observation
                },
            );
            #[cfg(windows)]
            let response = {
                let mut response = response;
                if !cancelled()
                    && Instant::now() < deadline
                    && let [step] = response.steps.as_slice()
                    && step.action_id == ActionId::ApplicationStorage
                    && matches!(step.status, StepStatus::Completed | StepStatus::Partial)
                {
                    response.application_workbook = device.application_workbook().map(Box::new);
                }
                response
            };
            if let Some(requested) = requested {
                super::workflow::finish(language, &requested, response, |action| {
                    device.workflow_signal(action)
                })
            } else {
                response
            }
        },
    )
}

fn collect_remaining_assessment_reads(
    scope: &[PlannedAction],
    language: Language,
    steps: &mut Vec<ActionStep>,
    stopped: impl Fn() -> bool,
    progress: &impl Fn(Progress),
    read: &mut impl FnMut(ActionId) -> ActionStep,
) {
    for action in scope {
        if stopped() || steps.len() >= super::MAX_STEPS {
            break;
        }
        if action.target.is_none()
            && super::workflow::admits(action.id)
            && !steps.iter().any(|step| step.action_id == action.id)
        {
            progress(Progress {
                stage: Stage::Collecting,
                title: Some(action.id.definition(language).title),
                completed: steps.len(),
            });
            steps.push(read(action.id));
        }
    }
}

pub(crate) fn replay_device_inspection(
    readings: Vec<super::workflow::SavedRead>,
    language: &str,
    app: &tauri::AppHandle,
    cancelled: impl Fn() -> bool,
    progress: impl Fn(Progress),
) -> Result<AssistantResponse, &'static str> {
    let language = match language {
        "vi" => Language::Vi,
        "en" => Language::En,
        _ => return Err("inspection_invalid_plan"),
    };
    let plan = super::workflow::saved_inspection(readings, language)?;
    Ok(assess_device(
        plan,
        "",
        None,
        app,
        &cancelled,
        &progress,
        Instant::now() + TURN_TIME,
    ))
}

fn assess_device(
    scope: ActionPlan,
    query: &str,
    mode: Option<ModelMode>,
    app: &tauri::AppHandle,
    cancelled: &impl Fn() -> bool,
    progress: &impl Fn(Progress),
    deadline: Instant,
) -> AssistantResponse {
    use super::workflow;
    let language = scope.language;
    let stopped = || cancelled() || Instant::now() >= deadline;
    let mut device = DeviceContext::new(app, false);
    let mut recoveries = Vec::new();
    let mut signals = Vec::new();
    let mut read = |action| {
        let step = workflow::collect_with_recovery(action, &mut recoveries, stopped, |retry| {
            if retry {
                device.refresh_workflow_read(action);
            }
            execute_step(
                PlannedAction {
                    id: action,
                    target: None,
                },
                language,
                app,
                "main",
                &mut device,
                stopped,
            )
        });
        signals.push((action, device.workflow_signal(action)));
        step
    };
    let model = mode.map(|mode| {
        progress(Progress {
            stage: Stage::Loading,
            title: None,
            completed: 0,
        });
        local_model::start(mode, cancelled, deadline)
    });
    let (mut steps, source, goal, notice, model_name, planning) = match model {
        Some(Ok(mut model)) => {
            let mut run = ModelRun::turn(
                &mut model,
                query,
                ModelEnvironment {
                    windows: cfg!(windows),
                    language,
                    assessment: true,
                    discover: false,
                    ranks: 0,
                    requested_rank: None,
                    ranked_tool: Tool::InspectRankedProcess,
                    requested_actions: &scope.actions,
                    previous: &[],
                    deadline,
                },
                cancelled,
                progress,
                |call| (read(call.tool.action()), 0, None),
            );
            if !run.clarification
                && run.storage_handoff.is_none()
                && run.notice != Some(Notice::Stopped)
            {
                let before = run.steps.len();
                collect_remaining_assessment_reads(
                    &scope.actions,
                    language,
                    &mut run.steps,
                    stopped,
                    progress,
                    &mut read,
                );
                run.planning.supplemented_reads = run.steps.len() - before;
            }
            (
                run.steps,
                Source::LocalModel,
                run.goal,
                run.notice,
                Some(model.name()),
                Some(run.planning),
            )
        }
        fallback => {
            let notice = fallback.and_then(Result::err);
            let mut steps = Vec::new();
            collect_remaining_assessment_reads(
                &scope.actions,
                language,
                &mut steps,
                stopped,
                progress,
                &mut read,
            );
            (
                steps,
                if notice.is_some() {
                    Source::Fallback
                } else {
                    Source::Rules
                },
                None,
                notice,
                None,
                None,
            )
        }
    };
    for action in scope.actions {
        if !steps.iter().any(|step| step.action_id == action.id) {
            let mut step = skipped_step(action.id, language, None);
            if cancelled() {
                step.status = StepStatus::Cancelled;
                step.evidence.clear();
            } else {
                step.evidence = vec![
                    language
                        .text(
                            "Chưa đọc nguồn này trong lượt phân tích.",
                            "This assessment did not read this source.",
                        )
                        .into(),
                ];
            }
            steps.push(step);
        }
    }
    let notice = if cancelled() {
        Some(Notice::Stopped)
    } else if Instant::now() >= deadline {
        Some(Notice::Limit)
    } else {
        notice
    };
    let requested: Vec<_> = steps.iter().map(|step| step.action_id).collect();
    let mut response = workflow::finish(language, &requested, result(language, steps), |id| {
        signals
            .iter()
            .find(|(action, _)| *action == id)
            .and_then(|(_, signal)| *signal)
    });
    if let Some(report) = &mut response.workflow {
        report.recoveries = recoveries;
        report.planning = planning;
        if cancelled() {
            report.cancel();
        }
    }
    tag(&mut response, source, goal, notice, language);
    if let Some(summary) = &mut response.agent {
        summary.model = model_name;
    }
    response
}

fn ranked_step(
    rank: u8,
    tool: Tool,
    language: Language,
    conversation: &Conversation,
    device: &DeviceContext<'_>,
) -> ActionStep {
    let index = rank.checked_sub(1).map(usize::from);
    let (observation, title, view) = if tool == Tool::InspectRankedApplication {
        let observation = match &conversation.ranks {
            Some(RankedList::Applications(list)) => index
                .and_then(|index| list.get(index))
                .and_then(|app| device.recheck_application(app, language)),
            _ => None,
        };
        (
            observation,
            language.text("Đối chiếu ứng dụng đã chọn", "Recheck the selected app"),
            super::View::Applications,
        )
    } else {
        let observation = match &conversation.ranks {
            Some(RankedList::Processes(list)) => index
                .and_then(|index| list.get(index))
                .and_then(Option::as_ref)
                .and_then(|reference| device.recheck_process(*reference, language)),
            _ => None,
        };
        (
            observation,
            language.text(
                "Đối chiếu tiến trình đã chọn",
                "Recheck the selected process",
            ),
            super::View::Resources,
        )
    };
    let (status, collected_at_ms, evidence) =
        match observation {
            Some(observation) => (
                observation.status,
                Some(observation.collected_at_ms),
                observation.evidence,
            ),
            None => {
                (
                    StepStatus::RequiresInput,
                    None,
                    vec![language.text(
            "Hãy lấy lại danh sách. Kết quả trước đã hết hạn hoặc mục đã thay đổi.",
            "Run the list again. The previous result expired or the entry changed.",
        ).into()],
                )
            }
        };
    ActionStep {
        action_id: tool.action(),
        title,
        status,
        related_view: Some(view),
        collected_at_ms,
        evidence,
        preview: None,
        native_preview: None,
        task_preview: None,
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

fn skipped_step(action_id: ActionId, language: Language, condition: Option<bool>) -> ActionStep {
    ActionStep {
        action_id,
        title: action_id.definition(language).title,
        status: StepStatus::Skipped,
        related_view: None,
        collected_at_ms: None,
        evidence: vec![
            if condition.is_none() {
                language.text(
                    "Chưa có số đo để xác minh điều kiện.",
                    "The reading needed to verify the condition is unavailable.",
                )
            } else {
                language.text(
                    "Kết quả bước đầu chưa thỏa điều kiện.",
                    "The first observation did not meet the condition.",
                )
            }
            .into(),
        ],
        preview: None,
        native_preview: None,
        task_preview: None,
    }
}

pub fn run(
    request: AssistantRequest,
    model_mode: Option<ModelMode>,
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
    if valid_request
        && window == "main"
        && !cancelled()
        && let Some(response) = super::tasks::propose_host_trial(&query, language, model_mode, app)
            .or_else(|| super::tasks::propose_scratchpad(&query, language, model_mode))
    {
        return response;
    }
    let fallback = super::prepare(request);
    if valid_request
        && window == "main"
        && !cancelled()
        && !matches!(&fallback, Err(response) if matches!(response.disposition, Disposition::Blocked))
        && let Some(response) = super::tasks::propose(&query, language)
    {
        return response;
    }
    if valid_request
        && !cancelled()
        && let Ok(plan) = &fallback
        && plan.actions.iter().any(|action| action.target.is_some())
    {
        return super::tasks::propose_navigation(
            ActionPlan {
                language: plan.language,
                actions: plan.actions.clone(),
            },
            app,
            || cancelled() || Instant::now() >= deadline,
        );
    }
    let list_applications = wants_application_list(&query);
    let mut device = DeviceContext::new(app, list_applications);
    if valid_request
        && !cancelled()
        && !matches!(&fallback, Err(response) if matches!(response.disposition, Disposition::Blocked))
        && let Some((source, dependent)) = observed_read_pair(&query)
    {
        let stopped = || cancelled() || Instant::now() >= deadline;
        let source_id = source.action();
        progress(Progress {
            stage: Stage::Collecting,
            title: Some(source_id.definition(language).title),
            completed: 0,
        });
        let first = execute_step(
            PlannedAction {
                id: source_id,
                target: None,
            },
            language,
            app,
            window,
            &mut device,
            stopped,
        );
        let first_receipt = Receipt {
            call: ToolCall {
                tool: source,
                rank: 0,
            },
            status: first.status,
            percent: device.observed_percent(source.action()),
        };
        let condition = matches!(first.status, StepStatus::Completed | StepStatus::Partial)
            .then(|| Gate::SampleAvailable.allows(&first_receipt))
            .flatten();
        let second = if condition == Some(true) {
            if !stopped() {
                progress(Progress {
                    stage: Stage::Collecting,
                    title: Some(dependent.definition(language).title),
                    completed: 1,
                });
            }
            execute_step(
                PlannedAction {
                    id: dependent,
                    target: None,
                },
                language,
                app,
                window,
                &mut device,
                stopped,
            )
        } else {
            skipped_step(dependent, language, condition)
        };
        if !stopped() {
            conversation.previous = vec![first_receipt];
            conversation.previous_at = Some(Instant::now());
            conversation.record_list(source.action(), &device, list_applications);
            if matches!(second.status, StepStatus::Completed | StepStatus::Partial) {
                conversation.record_list(dependent, &device, list_applications);
                if let Some(tool) = Tool::ALL
                    .into_iter()
                    .find(|tool| tool.action() == dependent)
                {
                    conversation.previous.push(Receipt {
                        call: ToolCall { tool, rank: 0 },
                        status: second.status,
                        percent: device.observed_percent(dependent),
                    });
                }
            }
        }
        let mut response = result(language, vec![first, second]);
        tag(&mut response, Source::Rules, None, None, language);
        return response;
    }
    let reference = (valid_request
        && !matches!(&fallback, Err(response) if matches!(response.disposition, Disposition::Blocked)))
    .then(|| follow_up(&query))
    .flatten();
    let requested_rank = match &reference {
        Some(Reference::Explain(rank)) => Some(*rank),
        _ => None,
    };
    let ranked_tool = conversation.rank_tool(&query);
    if !cancelled()
        && (model_mode.is_none() || matches!(reference, Some(Reference::Open)))
        && let Some(reference) = reference
    {
        let mut response = match reference {
            Reference::Explain(rank) => {
                progress(Progress {
                    stage: Stage::Collecting,
                    title: Some(ranked_tool.action().definition(language).title),
                    completed: 0,
                });
                result(
                    language,
                    vec![ranked_step(
                        rank,
                        ranked_tool,
                        language,
                        conversation,
                        &device,
                    )],
                )
            }
            Reference::Open => super::message(
                Disposition::Blocked,
                language.text(
                    "Cần xác minh ứng dụng đích",
                    "The application must be verified",
                ),
                language.text(
                    "Hãy nêu tên ứng dụng cần mở để Milan xác minh đích được hỗ trợ.",
                    "Name the app to review and verify a supported target.",
                ),
            ),
        };
        tag(
            &mut response,
            Source::Context,
            Some(if ranked_tool == Tool::InspectRankedApplication {
                Goal::Applications
            } else {
                Goal::Process
            }),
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
    let local = if let Some(mode) = model_mode.filter(|_| model_allowed && !cancelled()) {
        progress(Progress {
            stage: Stage::Loading,
            title: None,
            completed: 0,
        });
        match local_model::start(mode, &cancelled, deadline) {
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
                assessment: false,
                discover: false,
                ranks: conversation.rank_count(ranked_tool),
                requested_rank,
                ranked_tool,
                requested_actions: fallback
                    .as_ref()
                    .ok()
                    .filter(|_| !conditional_request(&query))
                    .map(|plan| plan.actions.as_slice())
                    .unwrap_or_default(),
                previous: &previous,
                deadline,
            },
            &cancelled,
            &mut progress,
            |call| {
                let action = call.tool.action();
                let step = if call.tool.ranked() {
                    ranked_step(call.rank, call.tool, language, conversation, &device)
                } else {
                    execute_step(
                        PlannedAction {
                            id: action,
                            target: None,
                        },
                        language,
                        app,
                        window,
                        &mut device,
                        &cancelled,
                    )
                };
                if !call.tool.ranked() && !cancelled() {
                    conversation.record_list(action, &device, list_applications);
                }
                let percent = device.observed_percent(action);
                (step, conversation.rank_count(ranked_tool), percent)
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
            if let Some(summary) = &mut response.agent {
                summary.model = Some(planner.name());
            }
            return response;
        }
    }
    // A degraded provider must not turn a guarded request into unconditional reads.
    let fallback = if valid_request && conditional_request(&query) && model_allowed {
        Err(Box::new(super::message(
            Disposition::Clarification,
            language.text("Kiểm tra theo điều kiện", "Conditional check"),
            language.text(
                "Hãy bật mô hình cục bộ và nêu rõ điều kiện, hoặc yêu cầu từng phép kiểm tra riêng.",
                "Enable a local model and state the condition, or request each check separately.",
            ),
        )))
    } else {
        fallback
    };
    let mut response = match fallback {
        Err(_) if requested_rank.is_some() && !cancelled() => result(
            language,
            vec![ranked_step(
                requested_rank.unwrap_or_default(),
                ranked_tool,
                language,
                conversation,
                &device,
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
                if !cancelled() {
                    conversation.record_list(action.id, &device, list_applications);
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
        Err(response) => *response,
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
