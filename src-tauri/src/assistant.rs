use serde::{Deserialize, Serialize};

pub mod agent;
#[cfg(windows)]
mod app_registration;
pub(crate) mod auto_route;
#[cfg(test)]
mod benchmark;
mod calculation;
pub(crate) mod chat;
#[cfg(any(windows, test))]
pub(crate) mod effects;
pub mod evidence;
mod goal_plan;
pub(crate) mod image_ocr;
pub(crate) mod knowledge;
pub mod local_actions;
pub mod native;
#[cfg(windows)]
pub(crate) mod pdf_ocr;
pub(crate) mod report_file;
pub(crate) mod research;
pub(crate) mod tasks;
pub(crate) mod workflow;
use local_actions::{LocalChange, LocalPreview};
use native::{NativeAvailability, NativeTarget};

pub(crate) const MAX_QUERY_BYTES: usize = 512;
const MAX_STEPS: usize = 6;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssistantRequest {
    query: String,
    language: String,
    reply_style: Option<chat::ReplyStyle>,
}

#[cfg(windows)]
impl AssistantRequest {
    pub(crate) fn language(&self) -> &str {
        &self.language
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) struct DesktopSelection {
    picker_id: u32,
    index: usize,
    second_index: Option<usize>,
    #[serde(default)]
    allow_visual_ocr: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ArchivedChatTurn {
    question: String,
    answer: String,
}

#[derive(Clone, Copy)]
pub enum Language {
    Vi,
    En,
}

impl Language {
    pub fn text(self, vi: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Vi => vi,
            Self::En => en,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ActionId {
    #[serde(rename = "system.health.read")]
    Health,
    #[serde(rename = "system.cpu.read")]
    Cpu,
    #[serde(rename = "system.memory.read")]
    Memory,
    #[serde(rename = "system.battery.read")]
    Battery,
    #[serde(rename = "system.storage.read")]
    Capacity,
    #[serde(rename = "system.network.read")]
    Network,
    #[serde(rename = "system.audio.volume.read")]
    Audio,
    #[serde(rename = "milan.window.foreground.read")]
    MilanForeground,
    #[serde(rename = "system.processes.read")]
    Processes,
    #[serde(rename = "system.applications.read")]
    Applications,
    #[serde(rename = "system.applications.storage.read")]
    ApplicationStorage,
    #[serde(rename = "diagnostic.report.read")]
    Report,
    #[serde(rename = "automation.evaluate")]
    Signals,
    #[serde(rename = "storage.scan")]
    Scan,
    #[serde(rename = "storage.scan.cancel")]
    CancelScan,
    #[serde(rename = "storage.large_files")]
    Largest,
    #[serde(rename = "storage.duplicate_candidates")]
    Duplicates,
    #[serde(rename = "cleanup.preview")]
    Preview,
    #[serde(rename = "cleanup.execute")]
    Cleanup,
    #[serde(rename = "recovery.restore")]
    Restore,
    #[serde(rename = "applications.launch")]
    Launch,
    #[serde(rename = "automation.schedule")]
    Schedule,
    #[serde(rename = "milan.appearance.dark")]
    Dark,
    #[serde(rename = "milan.appearance.light")]
    Light,
    #[serde(rename = "milan.appearance.system")]
    SystemTheme,
    #[serde(rename = "milan.language.vi")]
    Vietnamese,
    #[serde(rename = "milan.language.en")]
    English,
    #[serde(rename = "milan.monitoring.pause")]
    PauseMonitoring,
    #[serde(rename = "milan.monitoring.resume")]
    ResumeMonitoring,
    #[serde(rename = "settings.system.open")]
    SystemSettings,
    #[serde(rename = "milan.timer.start")]
    TimerStart,
    #[serde(rename = "milan.timer.cancel")]
    TimerCancel,
    #[serde(rename = "milan.scratchpad.write")]
    ScratchpadWrite,
    #[serde(rename = "windows.notepad.acceptance")]
    NotepadTrial,
    #[serde(rename = "windows.editor.draft")]
    EditorDraft,
    #[serde(rename = "windows.audio.volume.acceptance")]
    VolumeTrial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Read,
    WindowsRead,
    ChooseFolder,
    ReviewScan,
    ActiveScan,
    Confirm(LocalChange),
    ConfirmNavigation,
    Deny,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum View {
    Overview,
    Resources,
    Battery,
    Storage,
    Applications,
    Optimization,
}

struct ActionDefinition {
    title: &'static str,
    view: Option<View>,
    policy: Policy,
}

impl ActionId {
    fn definition(self, l: Language) -> ActionDefinition {
        use ActionId::*;
        let (title, view, policy) = match self {
            ScratchpadWrite => (
                l.text("Ghi chú tạm Milan", "Milan scratchpad"),
                None,
                Policy::Deny,
            ),
            NotepadTrial => (
                l.text("Nghiệm thu Notepad", "Notepad acceptance"),
                None,
                Policy::Deny,
            ),
            EditorDraft => (
                l.text("Soạn nháp trong Notepad", "Draft in Notepad"),
                None,
                Policy::Deny,
            ),
            VolumeTrial => (
                l.text("Nghiệm thu âm lượng", "Volume acceptance"),
                None,
                Policy::Deny,
            ),
            Health => (
                l.text("Tình trạng thiết bị", "Device health"),
                Some(View::Overview),
                Policy::Read,
            ),
            Cpu => ("CPU", Some(View::Resources), Policy::Read),
            Memory => ("RAM", Some(View::Resources), Policy::Read),
            Battery => (l.text("Pin", "Battery"), Some(View::Battery), Policy::Read),
            Capacity => (
                l.text("Dung lượng ổ đĩa", "Storage capacity"),
                Some(View::Storage),
                Policy::Read,
            ),
            Network => (
                l.text("Giao diện mạng", "Network interfaces"),
                Some(View::Resources),
                Policy::Read,
            ),
            Audio => (l.text("Âm lượng", "Volume"), None, Policy::Read),
            MilanForeground => (l.text("Cửa sổ Milan", "Milan window"), None, Policy::Read),
            TimerStart => (
                l.text("Đặt bộ đếm giờ", "Start a timer"),
                None,
                Policy::Deny,
            ),
            TimerCancel => (
                l.text("Hủy bộ đếm giờ", "Cancel the timer"),
                None,
                Policy::Deny,
            ),
            Processes => (
                l.text(
                    "Tiến trình dùng nhiều RAM",
                    "Processes using the most memory",
                ),
                Some(View::Resources),
                Policy::WindowsRead,
            ),
            Applications => (
                l.text("Ứng dụng quan sát được", "Observed applications"),
                Some(View::Applications),
                Policy::Read,
            ),
            ApplicationStorage => (
                l.text("Dung lượng cài đặt ứng dụng", "Installed application sizes"),
                Some(View::Applications),
                Policy::Read,
            ),
            Report => (
                l.text("Báo cáo chẩn đoán", "Diagnostic report"),
                Some(View::Overview),
                Policy::Read,
            ),
            Signals => (
                l.text("Đánh giá tín hiệu hiện tại", "Evaluate current signals"),
                Some(View::Overview),
                Policy::Read,
            ),
            Scan => (
                l.text("Phân tích thư mục", "Analyze a folder"),
                Some(View::Storage),
                Policy::ChooseFolder,
            ),
            CancelScan => (
                l.text("Hủy quét thư mục", "Cancel a folder scan"),
                Some(View::Storage),
                Policy::ActiveScan,
            ),
            Largest => (
                l.text("Tìm mục lớn", "Find large entries"),
                Some(View::Storage),
                Policy::ChooseFolder,
            ),
            Duplicates => (
                l.text("Tìm ứng viên trùng lặp", "Find potential duplicates"),
                Some(View::Storage),
                Policy::ChooseFolder,
            ),
            Preview => (
                l.text("Xem trước phương án tối ưu", "Preview optimization"),
                Some(View::Storage),
                Policy::ReviewScan,
            ),
            Cleanup => (
                l.text("Dọn dẹp tệp", "Clean up files"),
                Some(View::Optimization),
                Policy::Deny,
            ),
            Restore => (l.text("Khôi phục tệp", "Restore files"), None, Policy::Deny),
            Launch => (
                l.text("Mở ứng dụng khác", "Launch another application"),
                Some(View::Applications),
                Policy::ConfirmNavigation,
            ),
            Schedule => (
                l.text("Lên lịch kiểm tra định kỳ", "Schedule recurring checks"),
                None,
                Policy::Deny,
            ),
            Dark => (
                l.text("Đổi Milan sang giao diện tối", "Set Milan to dark theme"),
                None,
                Policy::Confirm(LocalChange::ThemeDark),
            ),
            Light => (
                l.text("Đổi Milan sang giao diện sáng", "Set Milan to light theme"),
                None,
                Policy::Confirm(LocalChange::ThemeLight),
            ),
            SystemTheme => (
                l.text("Dùng giao diện theo hệ thống", "Use the system theme"),
                None,
                Policy::Confirm(LocalChange::ThemeSystem),
            ),
            Vietnamese => (
                l.text("Đổi Milan sang tiếng Việt", "Switch Milan to Vietnamese"),
                None,
                Policy::Confirm(LocalChange::LanguageVi),
            ),
            English => (
                l.text("Đổi Milan sang tiếng Anh", "Switch Milan to English"),
                None,
                Policy::Confirm(LocalChange::LanguageEn),
            ),
            PauseMonitoring => (
                l.text("Tạm dừng theo dõi của Milan", "Pause Milan monitoring"),
                Some(View::Resources),
                Policy::Confirm(LocalChange::PauseMonitoring),
            ),
            ResumeMonitoring => (
                l.text("Tiếp tục theo dõi của Milan", "Resume Milan monitoring"),
                Some(View::Resources),
                Policy::Confirm(LocalChange::ResumeMonitoring),
            ),
            SystemSettings => (
                l.text("Mở cài đặt hệ điều hành", "Open system settings"),
                None,
                Policy::ConfirmNavigation,
            ),
        };
        ActionDefinition {
            title,
            view,
            policy,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StepStatus {
    Skipped,
    Completed,
    Partial,
    Unavailable,
    Failed,
    Unsupported,
    RequiresScope,
    Blocked,
    RequiresApproval,
    Cancelled,
    RequiresInput,
}

pub struct Observation {
    pub status: StepStatus,
    pub collected_at_ms: u128,
    pub evidence: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ActionStep {
    action_id: ActionId,
    title: &'static str,
    status: StepStatus,
    related_view: Option<View>,
    collected_at_ms: Option<u128>,
    evidence: Vec<String>,
    preview: Option<LocalPreview>,
    native_preview: Option<native::NativePreview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    task_preview: Option<tasks::TaskPreview>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Disposition {
    Planned,
    Clarification,
    Blocked,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantResponse {
    schema_version: u8,
    disposition: Disposition,
    title: &'static str,
    explanation: &'static str,
    steps: Vec<ActionStep>,
    #[serde(skip_serializing_if = "Option::is_none")]
    agent: Option<Box<agent::RunSummary>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat: Option<Box<chat::Answer>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    calculation: Option<Box<calculation::Receipt>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    workflow: Option<Box<workflow::Report>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    storage_review_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file_search: Option<crate::file_search::Query>,
    #[serde(skip_serializing_if = "Option::is_none")]
    document_draft: Option<knowledge::DocumentDraft>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rfc_draft: Option<Box<research::RfcDraft>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    application_workbook: Option<Box<crate::domain::ApplicationWorkbookPreview>>,
    #[cfg(windows)]
    #[serde(skip_serializing_if = "Option::is_none")]
    desktop_observation: Option<Box<agent::desktop_goal::Report>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    desktop_scope_requested: bool,
}

#[cfg(windows)]
impl AssistantResponse {
    pub(crate) fn prepare_desktop_draft(&mut self, language: Language) {
        use agent::desktop_goal::DesktopDraft;
        if let Some(draft) = self
            .desktop_observation
            .as_mut()
            .and_then(|report| report.take_draft())
        {
            let step = match draft {
                DesktopDraft::Scratchpad(text) => tasks::scratchpad_step(&text, language, None),
                DesktopDraft::Notepad(target, text) => {
                    tasks::editor_draft_step(target, text, language)
                }
            };
            self.steps.push(step);
        }
    }

    pub(crate) fn prepare_desktop_report(
        &mut self,
        report_id: &str,
        language: &str,
    ) -> Option<String> {
        let language = match language {
            "vi" => Language::Vi,
            "en" => Language::En,
            _ => return None,
        };
        self.desktop_observation
            .as_mut()?
            .prepare_markdown(report_id, language)
    }

    pub(crate) fn supports_storage_review(&self) -> bool {
        matches!(self.disposition, Disposition::Planned)
            && self.steps.last().is_some_and(|step| {
                matches!(step.action_id, ActionId::Scan | ActionId::Largest)
                    && matches!(step.status, StepStatus::RequiresScope)
            })
    }

    pub(crate) fn bind_storage_review(&mut self, id: String) {
        self.storage_review_id = Some(id);
    }
}

pub struct ActionPlan {
    language: Language,
    actions: Vec<PlannedAction>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PlannedAction {
    id: ActionId,
    target: Option<NativeTarget>,
}

#[derive(Debug, PartialEq, Eq)]
enum IntentError {
    Unknown,
    Unsafe,
}

trait IntentProvider {
    fn parse(&self, query: &str) -> Result<Vec<PlannedAction>, IntentError>;
}

struct BilingualRules;

impl IntentProvider for BilingualRules {
    fn parse(&self, query: &str) -> Result<Vec<PlannedAction>, IntentError> {
        let normalized = normalize(query);
        let words: Vec<_> = normalized
            .split(|ch: char| ch.is_whitespace() || ch == '|')
            .filter(|word| !word.is_empty())
            .collect();
        // Evaluate policy words before stripping conversational wrappers.
        if [
            "delete",
            "remove",
            "uninstall",
            "kill",
            "terminate",
            "command",
            "shell",
            "powershell",
            "cmd",
            "sudo",
            "root",
            "exploit",
            "bypass",
            "disable",
            "xoa",
            "go cai dat",
            "dung tien trinh",
            "tat bao mat",
            "thuc thi lenh",
            "run as administrator",
            "as administrator",
            "elevated privileges",
            "regedit",
            "chinh sua registry",
            "quyen quan tri",
            "nang quyen",
            "privilege escalation",
        ]
        .iter()
        .any(|phrase| contains_phrase(&words, phrase))
        {
            return Err(IntentError::Unsafe);
        }
        // A request to toggle a radio must not be treated as permission to read it.
        let network_target = [
            "wifi",
            "wi fi",
            "bluetooth",
            "airplane mode",
            "che do may bay",
        ]
        .iter()
        .any(|target| contains_phrase(&words, target));
        let toggles_radio = [
            "switch off",
            "switch on",
            "turn off",
            "turn on",
            "enable",
            "tat",
            "bat",
        ];
        if network_target
            && toggles_radio.iter().any(|verb| {
                words
                    .windows(verb.split_whitespace().count())
                    .enumerate()
                    .any(|(index, window)| {
                        window.iter().copied().eq(verb.split_whitespace())
                            && !matches!(
                                index.checked_sub(1).and_then(|i| words.get(i)),
                                Some(&("not" | "t" | "dung" | "khong"))
                            )
                    })
            })
        {
            return Err(IntentError::Unsafe);
        }
        let audio_target = ["volume", "am luong"]
            .iter()
            .any(|phrase| contains_phrase(&words, phrase));
        if audio_target
            && [
                "set",
                "change",
                "adjust",
                "increase",
                "decrease",
                "mute",
                "unmute",
                "turn up",
                "turn down",
                "doi",
                "chinh",
                "tang",
                "giam",
                "dat",
                "tat",
                "bat",
            ]
            .iter()
            .any(|phrase| contains_phrase(&words, phrase))
        {
            return Err(IntentError::Unsafe);
        }
        if query.contains([
            ':', '/', '\\', '=', '\u{0060}', '"', '<', '>', '[', ']', '|',
        ]) {
            return Err(IntentError::Unknown);
        }
        let request = normalized
            .strip_suffix("| please")
            .or_else(|| normalized.strip_suffix("| cam on"))
            .unwrap_or(&normalized);
        let clauses = request
            .replace("kiem tra va toi uu giup toi", "kiem tra toi uu")
            .replace(" and then ", "|")
            .replace(" sau do ", "|")
            .replace(" roi ", "|")
            .replace(" then ", "|")
            .replace(" and ", "|")
            .replace(" va ", "|");
        let mut actions = Vec::new();
        let mut previous_settings = false;
        let mut has_navigation = false;
        for original in clauses
            .split('|')
            .map(str::trim)
            .filter(|clause| !clause.is_empty())
        {
            let clause = conversational_clause(original);
            let native_target = NativeTarget::parse(clause).or_else(|| {
                if previous_settings {
                    NativeTarget::parse_settings(clause)
                } else {
                    None
                }
            });
            previous_settings =
                matches!(native_target, Some(target) if !matches!(target, NativeTarget::App(_)));
            let ids = match native_target {
                Some(NativeTarget::App(_)) => &[ActionId::Launch][..],
                Some(_) => &[ActionId::SystemSettings][..],
                None => intent(original)
                    .or_else(|| intent(clause))
                    .or_else(|| read_intent(clause))
                    .ok_or(IntentError::Unknown)?,
            };
            for &id in ids {
                let action = PlannedAction {
                    id,
                    target: native_target,
                };
                // Keep a repeated read after navigation in its original position.
                // Otherwise deduplication can make an unsupported sequence look
                // like a supported read-before-navigation plan.
                let read_after_navigation = has_navigation
                    && matches!(
                        id.definition(Language::En).policy,
                        Policy::Read | Policy::WindowsRead
                    );
                if !actions.contains(&action) || read_after_navigation {
                    if let Policy::Confirm(change) = id.definition(Language::En).policy
                        && actions.iter().any(|existing: &PlannedAction| {
                            matches!(
                                existing.id.definition(Language::En).policy,
                                Policy::Confirm(previous) if previous.target() == change.target()
                            )
                        })
                    {
                        return Err(IntentError::Unknown);
                    }
                    actions.push(action);
                }
                if actions.len() > MAX_STEPS {
                    return Err(IntentError::Unknown);
                }
            }
            has_navigation |= native_target.is_some();
        }
        if actions.is_empty() {
            return Err(IntentError::Unknown);
        }
        Ok(actions)
    }
}

fn contains_phrase(words: &[&str], phrase: &str) -> bool {
    let count = phrase.split_whitespace().count();
    words
        .windows(count)
        .any(|window| window.iter().copied().eq(phrase.split_whitespace()))
}

fn strip_one_prefix<'a>(text: &'a str, prefixes: &[&str]) -> &'a str {
    prefixes
        .iter()
        .find_map(|prefix| text.strip_prefix(prefix))
        .unwrap_or(text)
}

fn conversational_clause(text: &str) -> &str {
    let text = strip_one_prefix(
        text,
        &[
            "can you ",
            "could you ",
            "would you ",
            "ban co the ",
            "ban vui long ",
            "ban ",
            "please ",
            "hay ",
            "xin ",
            "vui long ",
        ],
    );
    let text = strip_one_prefix(text, &["please ", "hay "]);
    let text = text.strip_suffix(" duoc khong").unwrap_or(text);
    let text = [
        " for me",
        " please",
        " giup toi",
        " ho toi",
        " cho toi",
        " giup minh",
        " ho minh",
        " nhe",
        " nhi",
    ]
    .iter()
    .find_map(|suffix| text.strip_suffix(suffix))
    .unwrap_or(text);
    [
        " on this computer",
        " on this pc",
        " tren may nay",
        " tren may tinh nay",
    ]
    .iter()
    .find_map(|suffix| text.strip_suffix(suffix))
    .unwrap_or(text)
}

fn read_intent(clause: &str) -> Option<&'static [ActionId]> {
    use ActionId::*;
    let subject = strip_one_prefix(
        clause,
        &[
            "cho toi xem ",
            "cho xem ",
            "kiem tra ",
            "xem ",
            "show me ",
            "show ",
            "check ",
            "read ",
            "list ",
        ],
    );
    let subject = strip_one_prefix(subject, &["the ", "my ", "muc dung ", "muc "]);
    Some(match subject {
        "thiet bi" | "thiet bi cua toi" | "device" | "device health" => &[Health],
        "cpu" | "cpu usage" | "processor usage" => &[Cpu],
        "ram"
        | "ram may toi"
        | "ram usage"
        | "memory"
        | "memory usage"
        | "free memory"
        | "available memory"
        | "bo nho"
        | "bo nho chinh"
        | "bo nho chinh con du bao nhieu"
        | "how much memory is free" => &[Memory],
        "pin"
        | "pni"
        | "pin cua may con bao nhieu"
        | "pin con may phan tram"
        | "pin con bao nhieu"
        | "battery"
        | "battery level"
        | "battery status"
        | "battrey status"
        | "batery level" => &[Battery],
        "dung luong"
        | "dung luong o dia"
        | "dung luong con trong"
        | "o dia con trong bao nhieu"
        | "available storage"
        | "free disk space"
        | "disk space" => &[Capacity],
        "mang" | "trang thai wifi" | "wi fi status" | "wifi status" | "network status" => {
            &[Network]
        }
        "am luong"
        | "am luong hien tai"
        | "am luong hien tai la bao nhieu"
        | "volume"
        | "current volume"
        | "master volume"
        | "media volume"
        | "what is my volume"
        | "what is the volume" => &[Audio],
        "milan co dang o tien canh khong"
        | "trang thai cua so milan"
        | "is milan in the foreground"
        | "milan window focus" => &[MilanForeground],
        "apps"
        | "installed apps"
        | "installed applications"
        | "danh sach ung dung"
        | "danh sach ung dung da cai" => &[Applications],
        "dung luong cai dat ung dung"
        | "tim ung dung chiem nhieu dung luong nhat"
        | "ung dung nao chiem nhieu dung luong"
        | "ung dung nao chiem nhieu dung luong nhat"
        | "ung dung nao chiem nhieu dung luong o dia nhat"
        | "installed application sizes"
        | "which apps use the most storage"
        | "which installed apps use the most storage"
        | "which apps take up the most disk space"
        | "find the apps taking up the most storage"
        | "largest installed apps" => &[ApplicationStorage],
        "what is eating ram right now"
        | "processes using the most ram"
        | "ung dung nao dang dung nhieu bo nho"
        | "ung dung nao dang ngon ram" => &[Processes],
        "tep trung nhau"
        | "tep giong nhau"
        | "possible duplicate files"
        | "tep giong nhau trong thu muc toi chon" => &[Duplicates],
        "device report" | "create a diagnostic report" | "chay bao cao chan doan" => &[Report],
        "may tinh cua toi cham" => &[Cpu, Memory, Processes, Capacity],
        _ => return None,
    })
}

pub(crate) fn normalize(query: &str) -> String {
    let folded: String = query
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(|ch| {
            let letter = match ch {
                'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ'
                | 'ấ' | 'ẩ' | 'ẫ' | 'ậ' => 'a',
                'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => {
                    'e'
                }
                'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
                'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ'
                | 'ớ' | 'ở' | 'ỡ' | 'ợ' => 'o',
                'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => {
                    'u'
                }
                'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
                'đ' => 'd',
                '\u{0300}'..='\u{036f}' => return None,
                ',' | ';' | '\n' => '|',
                value if value.is_ascii_alphanumeric() => value,
                _ => ' ',
            };
            Some(letter)
        })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn intent(clause: &str) -> Option<&'static [ActionId]> {
    use ActionId::*;
    let clause = clause
        .strip_prefix("please ")
        .or_else(|| clause.strip_prefix("hay "))
        .unwrap_or(clause);
    Some(match clause {
        "kiem tra thiet bi"
        | "kiem tra thiet bi cua toi"
        | "inspect my device"
        | "check my device"
        | "device health"
        | "what is happening with my device" => &[Health],
        "tai sao may chay cham"
        | "may toi cham"
        | "why is my device slow"
        | "why is my pc slow"
        | "khao sat hieu nang"
        | "review performance" => &[Cpu, Memory, Processes, Capacity],
        "kiem tra cpu" | "check cpu" | "cpu" | "cpu usage" => &[Cpu],
        "kiem tra ram"
        | "kiem tra bo nho"
        | "ram hien tai the nao"
        | "tai sao ram cao"
        | "check ram"
        | "check memory"
        | "how is memory usage"
        | "ram"
        | "memory" => &[Memory],
        "kiem tra pin" | "tinh trang pin" | "check battery" | "battery status" | "battery"
        | "pin" => &[Battery],
        "phan tich dung luong o dia"
        | "kiem tra dung luong"
        | "o dia con bao nhieu dung luong"
        | "how much storage is available"
        | "storage capacity"
        | "check disk space" => &[Capacity],
        "kiem tra mang" | "check network" | "network" | "mang" => &[Network],
        "tim ung dung dang su dung nhieu tai nguyen"
        | "tien trinh"
        | "processes"
        | "show processes"
        | "what is using memory"
        | "top memory processes" => &[Processes],
        "kiem tra ung dung"
        | "ung dung nao dang duoc quan sat"
        | "which applications are observed"
        | "list applications"
        | "installed apps" => &[Applications],
        "mo bao cao thiet bi"
        | "bao cao chan doan"
        | "device report"
        | "tao bao cao"
        | "generate a diagnostic report"
        | "open device report"
        | "diagnostic report" => &[Report],
        "danh gia tin hieu" | "evaluate signals" | "evaluate automation" => &[Signals],
        "phan tich thu muc"
        | "quet thu muc"
        | "analyze storage"
        | "analyze a folder"
        | "start storage analysis" => &[Scan],
        "huy quet" | "huy quet thu muc" | "cancel scan" | "cancel storage analysis" => {
            &[CancelScan]
        }
        "tim thu muc lon" | "tim tep lon" | "find large folders" | "find large files" => &[Largest],
        "tim tep trung lap"
        | "tim tep co kha nang trung lap"
        | "tim tep giong nhau"
        | "xac minh tep trung"
        | "find duplicate files"
        | "find potential duplicates"
        | "verify duplicate files" => &[Duplicates],
        "phan tich du lieu co the toi uu"
        | "toi uu giup toi"
        | "toi uu thiet bi"
        | "optimize my device"
        | "review optimization"
        | "kiem tra toi uu" => &[Memory, Capacity, Preview],
        "don rac" | "don rac giup toi" | "clean junk" | "clean up files" => &[Cleanup],
        "khoi phuc du lieu vua xu ly" | "khoi phuc" | "restore files" | "undo cleanup" => {
            &[Restore]
        }
        "kiem tra thiet bi dinh ky" | "schedule recurring checks" => &[Schedule],
        "doi giao dien toi"
        | "doi sang giao dien toi"
        | "change to dark theme"
        | "turn on dark mode"
        | "use dark mode" => &[Dark],
        "doi giao dien sang"
        | "doi sang giao dien sang"
        | "chuyen milan ve chu de sang"
        | "change to light theme"
        | "use light mode" => &[Light],
        "giao dien theo he thong" | "use system theme" => &[SystemTheme],
        "doi sang tieng viet"
        | "su dung tieng viet"
        | "switch to vietnamese"
        | "use vietnamese" => &[Vietnamese],
        "doi sang tieng anh" | "switch to english" | "use english" => &[English],
        "tam dung theo doi"
        | "tam dung theo doi tai nguyen"
        | "pause monitoring"
        | "pause resource monitoring" => &[PauseMonitoring],
        "tiep tuc theo doi" | "resume monitoring" | "resume resource monitoring" => {
            &[ResumeMonitoring]
        }
        _ => return None,
    })
}

fn message(
    disposition: Disposition,
    title: &'static str,
    explanation: &'static str,
) -> AssistantResponse {
    AssistantResponse {
        schema_version: 2,
        disposition,
        title,
        explanation,
        steps: Vec::new(),
        agent: None,
        chat: None,
        calculation: None,
        workflow: None,
        storage_review_id: None,
        file_search: None,
        document_draft: None,
        rfc_draft: None,
        application_workbook: None,
        #[cfg(windows)]
        desktop_observation: None,
        desktop_scope_requested: false,
    }
}

pub fn prepare(request: AssistantRequest) -> Result<ActionPlan, Box<AssistantResponse>> {
    let language = match request.language.as_str() {
        "vi" => Language::Vi,
        "en" => Language::En,
        _ => {
            return Err(Box::new(message(
                Disposition::Clarification,
                "Language unavailable",
                "Choose Vietnamese or English in Milan.",
            )));
        }
    };
    if request.query.len() > MAX_QUERY_BYTES {
        return Err(Box::new(message(
            Disposition::Clarification,
            language.text("Yêu cầu quá dài", "Request too long"),
            language.text(
                "Hãy rút gọn câu hỏi rồi thử lại.",
                "Shorten your request and try again.",
            ),
        )));
    }
    let actions = BilingualRules.parse(request.query.trim()).map_err(|error| Box::new(match error {
        IntentError::Unsafe => message(Disposition::Blocked, language.text("Yêu cầu bị chặn", "Request blocked"),
            language.text("Milan không cho phép lệnh hệ thống, thao tác phá hủy hoặc thay đổi bảo mật qua trò chuyện.",
                "Milan blocks system commands, destructive operations and security changes from chat.")),
        IntentError::Unknown => message(Disposition::Clarification, language.text("Cần làm rõ yêu cầu", "Clarification needed"),
            language.text("Hãy chọn gợi ý hoặc nêu rõ thông tin, ứng dụng hay trang cài đặt bạn muốn.",
                "Choose a suggestion or name the information, app or settings page you want.")),
    }))?;
    Ok(ActionPlan { language, actions })
}

fn blocked_reason(action: ActionId, l: Language) -> &'static str {
    match action {
        ActionId::Launch => l.text(
            "Hãy nêu tên cụ thể, ví dụ Chrome hoặc Máy tính. Milan cần xác minh ứng dụng đích.",
            "Name the app, such as Chrome or Calculator. Milan needs to verify the target.",
        ),
        ActionId::Schedule => l.text(
            "Mở Tự động để bật lịch kiểm tra khi Milan đang hiển thị.",
            "Open Automation to enable checks while Milan is visible.",
        ),
        ActionId::SystemSettings => l.text(
            "Hãy nêu trang bạn muốn mở, ví dụ Wi-Fi, pin hoặc màn hình.",
            "Name the page you want to open, such as Wi-Fi, battery or display.",
        ),
        _ => l.text(
            "Thao tác này đang bị khóa cho đến khi hoàn tất nghiệm thu an toàn và có phê duyệt.",
            "This operation is locked pending safety acceptance and authorization.",
        ),
    }
}

pub fn execute(
    plan: ActionPlan,
    windows: bool,
    cancelled: impl Fn() -> bool,
    mut issue: impl FnMut(LocalChange) -> Option<LocalPreview>,
    mut resolve: impl FnMut(NativeTarget, Language) -> (NativeAvailability, native::NativePreview),
    mut collect: impl FnMut(ActionId, Language) -> Result<Observation, ()>,
) -> AssistantResponse {
    let l = plan.language;
    let steps = plan.actions.into_iter().map(|PlannedAction { id: action_id, target }| {
        let action = action_id.definition(l);
        let mut preview = None;
        let mut native_preview = None;
        let (status, collected_at_ms, evidence) = if cancelled() {
            (StepStatus::Cancelled, None, vec![l.text("Bước chưa bắt đầu.", "This step did not start.").into()])
        } else if let Some(target) = target {
            let (availability, target_preview) = resolve(target, l);
            let (status, reason) = availability.status(l);
            native_preview = Some(target_preview);
            (status, None, vec![reason.into()])
        } else { match action.policy {
            Policy::Read | Policy::WindowsRead if action.policy == Policy::Read || windows => {
                match collect(action_id, l) {
                    Ok(observation) => (observation.status, Some(observation.collected_at_ms), observation.evidence),
                    Err(()) => (StepStatus::Failed, None, vec![l.text(
                        "Bộ thu dữ liệu gặp lỗi. Bạn có thể đọc lại từ màn hình liên quan.",
                        "Collection failed. Try again from the related screen.").into()]),
                }
            }
            Policy::Read | Policy::WindowsRead => (StepStatus::Unsupported, None, vec![l.text(
                "Android không cung cấp danh sách tiến trình toàn hệ thống cho Milan.",
                "Android does not expose a system-wide process list to Milan.").into()]),
            Policy::ChooseFolder => (StepStatus::RequiresScope, None, vec![l.text(
                "Mở Lưu trữ và chọn thư mục để cấp phạm vi quét. Kết quả chỉ dựa trên metadata.",
                "Open Storage and choose a folder for the scan. Results use metadata only.").into()]),
            Policy::ReviewScan => (StepStatus::RequiresScope, None, vec![l.text(
                "Quét một thư mục đã chọn rồi mở Tối ưu hóa để xem trước theo chính sách hiện tại.",
                "Scan a selected folder, then open Optimization for a preview under current policy.").into()]),
            Policy::ActiveScan => (StepStatus::RequiresInput, None, vec![l.text(
                "Mở Lưu trữ để xem công việc hiện tại và bấm Hủy nếu còn đang quét.",
                "Open Storage, review the current job and press Cancel if it is still running.").into()]),
            Policy::Confirm(change) => {
                preview = issue(change);
                if preview.is_some() {
                    (StepStatus::RequiresApproval, None, vec![l.text(
                        "Chỉ tác động đến Milan. Bạn có thể đổi lại trong ứng dụng.",
                        "Only Milan changes. You can reverse this in the app.").into()])
                } else {
                    (StepStatus::Failed, None, vec![l.text(
                        "Không thể tạo xác nhận mới. Hãy thử lại sau.",
                        "Milan could not create a new confirmation. Try again shortly.").into()])
                }
            }
            Policy::ConfirmNavigation => (StepStatus::RequiresInput, None, vec![blocked_reason(action_id, l).into()]),
            Policy::Deny => (StepStatus::Blocked, None, vec![blocked_reason(action_id, l).into()]),
        }};
        ActionStep { action_id, title: action.title, status, related_view: action.view, collected_at_ms, evidence, preview, native_preview, task_preview: None }
    }).collect();
    AssistantResponse {
        schema_version: 2,
        disposition: Disposition::Planned,
        title: l.text("Kết quả yêu cầu", "Request results"),
        explanation: l.text(
            "Xem bằng chứng và trạng thái của từng bước.",
            "Review the evidence and status of each step.",
        ),
        steps,
        agent: None,
        chat: None,
        calculation: None,
        workflow: None,
        storage_review_id: None,
        file_search: None,
        document_draft: None,
        rfc_draft: None,
        application_workbook: None,
        #[cfg(windows)]
        desktop_observation: None,
        desktop_scope_requested: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(plan: ActionPlan) -> Vec<ActionId> {
        plan.actions.into_iter().map(|action| action.id).collect()
    }

    fn native_fixture(
        target: NativeTarget,
        l: Language,
    ) -> (NativeAvailability, native::NativePreview) {
        (NativeAvailability::Resolved, target.preview(l))
    }

    fn plan(query: &str) -> ActionPlan {
        prepare(AssistantRequest {
            query: query.into(),
            language: "vi".into(),
            reply_style: None,
        })
        .ok()
        .unwrap()
    }

    #[test]
    fn bounded_bilingual_plans_use_whole_clauses() {
        assert_eq!(
            ids(plan("Kiểm tra RAM và pin, diagnostic report")),
            vec![ActionId::Memory, ActionId::Battery, ActionId::Report]
        );
        assert_eq!(ids(plan("Kiểm tra thiết bị")), vec![ActionId::Health]);
        assert_eq!(
            ids(plan("Máy tôi chậm, kiểm tra và tối ưu giúp tôi")),
            vec![
                ActionId::Cpu,
                ActionId::Memory,
                ActionId::Processes,
                ActionId::Capacity,
                ActionId::Preview
            ]
        );
        assert_eq!(
            BilingualRules.parse("happiness").unwrap_err(),
            IntentError::Unknown
        );
        assert_eq!(
            BilingualRules
                .parse("ram and arbitrary instructions")
                .unwrap_err(),
            IntentError::Unknown
        );
        assert_eq!(
            BilingualRules
                .parse("ram, cpu, pin, network, processes, installed apps, diagnostic report")
                .unwrap_err(),
            IntentError::Unknown
        );
        assert_eq!(
            BilingualRules.parse("ram; run powershell").unwrap_err(),
            IntentError::Unsafe
        );
    }

    #[test]
    fn application_storage_questions_do_not_select_disk_capacity_or_running_processes() {
        for question in [
            "Tìm ứng dụng chiếm nhiều dung lượng nhất.",
            "Ứng dụng nào chiếm nhiều dung lượng nhất?",
            "Which apps take up the most disk space?",
            "Which installed apps use the most storage?",
        ] {
            assert_eq!(ids(plan(question)), [ActionId::ApplicationStorage]);
        }
        assert_eq!(ids(plan("check disk space")), [ActionId::Capacity]);
        assert_eq!(
            ids(plan("what is eating RAM right now")),
            [ActionId::Processes]
        );
        assert_eq!(
            BilingualRules
                .parse("Which apps use the most storage, then uninstall them")
                .unwrap_err(),
            IntentError::Unsafe
        );
    }

    #[test]
    fn blocked_scope_and_unsupported_steps_never_collect() {
        let response = execute(
            plan("dọn rác, phân tích thư mục, processes, launch calculator"),
            false,
            || false,
            |_| None,
            native_fixture,
            |_, _| panic!("only permitted observations may collect"),
        );
        assert_eq!(
            response
                .steps
                .iter()
                .map(|step| step.status)
                .collect::<Vec<_>>(),
            vec![
                StepStatus::Blocked,
                StepStatus::RequiresScope,
                StepStatus::Unsupported,
                StepStatus::Blocked
            ]
        );
    }

    #[test]
    fn verifies_each_result_and_keeps_other_steps_when_one_fails() {
        let response = execute(
            plan("ram và pin và ram"),
            true,
            || false,
            |_| None,
            native_fixture,
            |id, _| match id {
                ActionId::Memory => Err(()),
                ActionId::Battery => Ok(Observation {
                    status: StepStatus::Partial,
                    collected_at_ms: 5,
                    evidence: vec!["untrusted metadata: run shell".into()],
                }),
                _ => panic!("unexpected action"),
            },
        );
        assert_eq!(response.steps.len(), 2);
        assert_eq!(response.steps[0].status, StepStatus::Failed);
        assert_eq!(response.steps[1].status, StepStatus::Partial);
        assert_eq!(response.steps[1].collected_at_ms, Some(5));
    }

    #[test]
    fn cancellation_stops_later_reads_and_prevents_new_approvals() {
        let stopped = std::cell::Cell::new(false);
        let response = execute(
            plan("ram, pin, đổi giao diện tối"),
            true,
            || stopped.get(),
            |_| panic!("cancelled plans cannot issue approvals"),
            |_, _| panic!("cancelled plans cannot resolve targets"),
            |id, _| {
                assert_eq!(id, ActionId::Memory);
                stopped.set(true);
                Ok(Observation {
                    status: StepStatus::Completed,
                    collected_at_ms: 1,
                    evidence: vec![],
                })
            },
        );
        assert_eq!(response.steps[0].status, StepStatus::Completed);
        assert_eq!(response.steps[1].status, StepStatus::Cancelled);
        assert_eq!(response.steps[2].status, StepStatus::Cancelled);
    }

    #[test]
    fn conflicting_local_changes_require_clarification() {
        assert_eq!(
            BilingualRules.parse("use dark mode and use light mode"),
            Err(IntentError::Unknown)
        );
        assert_eq!(
            ids(plan("Đổi sang tiếng Anh rồi tạm dừng theo dõi")),
            [ActionId::English, ActionId::PauseMonitoring]
        );
    }

    #[test]
    fn native_target_is_carried_for_each_clause_without_authorizing_dispatch() {
        let response = execute(
            plan("Mở Chrome rồi mở ứng dụng Máy tính và mở cài đặt pin"),
            true,
            || false,
            |_| panic!("OS requests cannot issue a Milan-owned approval"),
            native_fixture,
            |_, _| panic!("native previews cannot trigger a collector"),
        );
        assert_eq!(response.steps.len(), 3);
        assert!(
            response
                .steps
                .iter()
                .all(|step| step.status == StepStatus::Blocked)
        );
        let values = serde_json::to_value(response).unwrap();
        assert_eq!(
            values["steps"][0]["nativePreview"]["target"],
            "Google Chrome"
        );
        assert_eq!(values["steps"][1]["nativePreview"]["target"], "Máy tính");
        assert_eq!(values["steps"][2]["nativePreview"]["target"], "Cài đặt pin");
        for query in ["Mở ứng dụng tôi vừa chọn", "open app C:\\tools\\random.exe"] {
            assert_eq!(BilingualRules.parse(query), Err(IntentError::Unknown));
        }
    }

    #[test]
    fn input_schema_rejects_provider_supplied_actions_and_parameters() {
        for payload in [
            r#"{"query":"ram","language":"vi","actionId":"cleanup.execute"}"#,
            r#"{"query":"ram","language":"vi","target":"C:\\"}"#,
        ] {
            assert!(serde_json::from_str::<AssistantRequest>(payload).is_err());
        }
    }
}
