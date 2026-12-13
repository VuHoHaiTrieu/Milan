use serde::{Deserialize, Serialize};

pub mod evidence;

const MAX_QUERY_BYTES: usize = 512;
const MAX_STEPS: usize = 6;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssistantRequest {
    query: String,
    language: String,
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
    #[serde(rename = "system.processes.read")]
    Processes,
    #[serde(rename = "system.applications.read")]
    Applications,
    #[serde(rename = "diagnostic.report.read")]
    Report,
    #[serde(rename = "automation.evaluate")]
    Signals,
    #[serde(rename = "storage.scan")]
    Scan,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Read,
    WindowsRead,
    ChooseFolder,
    ReviewScan,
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
                Policy::Deny,
            ),
            Schedule => (
                l.text("Lên lịch kiểm tra định kỳ", "Schedule recurring checks"),
                None,
                Policy::Deny,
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
    Completed,
    Partial,
    Unavailable,
    Failed,
    Unsupported,
    RequiresScope,
    Blocked,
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
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantResponse {
    schema_version: u8,
    title: &'static str,
    explanation: &'static str,
    steps: Vec<ActionStep>,
}

pub struct ActionPlan {
    language: Language,
    actions: Vec<ActionId>,
}

#[derive(Debug, PartialEq, Eq)]
enum IntentError {
    Unknown,
    Unsafe,
}

trait IntentProvider {
    fn parse(&self, query: &str) -> Result<Vec<ActionId>, IntentError>;
}

struct BilingualRules;

impl IntentProvider for BilingualRules {
    fn parse(&self, query: &str) -> Result<Vec<ActionId>, IntentError> {
        let normalized = normalize(query);
        // Whole words and phrases only. The parser has no route to invoke native APIs.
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
        ]
        .iter()
        .any(|phrase| contains_phrase(&normalized, phrase))
        {
            return Err(IntentError::Unsafe);
        }
        let clauses = normalized
            .replace("kiem tra va toi uu giup toi", "kiem tra toi uu")
            .replace(" and then ", "|")
            .replace(" sau do ", "|")
            .replace(" then ", "|")
            .replace(" and ", "|")
            .replace(" va ", "|");
        let mut actions = Vec::new();
        for clause in clauses.split('|') {
            for &action in intent(clause.trim()).ok_or(IntentError::Unknown)? {
                if !actions.contains(&action) {
                    actions.push(action);
                }
                if actions.len() > MAX_STEPS {
                    return Err(IntentError::Unknown);
                }
            }
        }
        Ok(actions)
    }
}

fn contains_phrase(text: &str, phrase: &str) -> bool {
    let count = phrase.split_whitespace().count();
    let words: Vec<_> = text.split_whitespace().collect();
    words
        .windows(count)
        .any(|window| window.iter().copied().eq(phrase.split_whitespace()))
}

fn normalize(query: &str) -> String {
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
        | "open device report"
        | "diagnostic report" => &[Report],
        "danh gia tin hieu" | "evaluate signals" | "evaluate automation" => &[Signals],
        "phan tich thu muc" | "quet thu muc" | "analyze storage" | "analyze a folder" => &[Scan],
        "tim thu muc lon" | "tim tep lon" | "find large folders" | "find large files" => &[Largest],
        "tim tep trung lap"
        | "tim tep co kha nang trung lap"
        | "find duplicate files"
        | "find potential duplicates" => &[Duplicates],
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
        value
            if value.starts_with("mo ung dung ")
                || value.starts_with("open app ")
                || value.starts_with("launch ") =>
        {
            &[Launch]
        }
        _ => return None,
    })
}

fn message(title: &'static str, explanation: &'static str) -> AssistantResponse {
    AssistantResponse {
        schema_version: 2,
        title,
        explanation,
        steps: Vec::new(),
    }
}

pub fn prepare(request: AssistantRequest) -> Result<ActionPlan, AssistantResponse> {
    let language = match request.language.as_str() {
        "vi" => Language::Vi,
        "en" => Language::En,
        _ => {
            return Err(message(
                "Language unavailable",
                "Choose Vietnamese or English in Milan.",
            ));
        }
    };
    if request.query.len() > MAX_QUERY_BYTES {
        return Err(message(
            language.text("Yêu cầu quá dài", "Request too long"),
            language.text(
                "Hãy rút gọn câu hỏi rồi thử lại.",
                "Shorten your request and try again.",
            ),
        ));
    }
    let actions = BilingualRules.parse(request.query.trim()).map_err(|error| match error {
        IntentError::Unsafe => message(language.text("Yêu cầu bị chặn", "Request blocked"),
            language.text("Milan không cho phép lệnh hệ thống, thao tác phá hủy hoặc thay đổi bảo mật qua trò chuyện.",
                "Milan blocks system commands, destructive operations and security changes from chat.")),
        IntentError::Unknown => message(language.text("Cần làm rõ yêu cầu", "Clarification needed"),
            language.text("Hãy chọn gợi ý hoặc hỏi cụ thể về thiết bị, RAM, pin, dung lượng hay thư mục.",
                "Choose a suggestion or ask specifically about the device, memory, battery, capacity or a folder.")),
    })?;
    Ok(ActionPlan { language, actions })
}

fn blocked_reason(action: ActionId, l: Language) -> &'static str {
    match action {
        ActionId::Launch => l.text(
            "Chưa có bộ mở ứng dụng đã xác minh cho mục tiêu này.",
            "Milan has no verified launch adapter for this target.",
        ),
        ActionId::Schedule => l.text(
            "Milan chỉ đánh giá tín hiệu theo yêu cầu. Lịch chạy nền chưa khả dụng.",
            "Milan evaluates signals on demand. Background schedules are unavailable.",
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
    mut collect: impl FnMut(ActionId, Language) -> Result<Observation, ()>,
) -> AssistantResponse {
    let l = plan.language;
    let steps = plan.actions.into_iter().map(|action_id| {
        let action = action_id.definition(l);
        let (status, collected_at_ms, evidence) = match action.policy {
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
            Policy::Deny => (StepStatus::Blocked, None, vec![blocked_reason(action_id, l).into()]),
        };
        ActionStep { action_id, title: action.title, status, related_view: action.view, collected_at_ms, evidence }
    }).collect();
    AssistantResponse {
        schema_version: 2,
        title: l.text("Kết quả yêu cầu", "Request results"),
        explanation: l.text(
            "Xem bằng chứng và trạng thái của từng bước.",
            "Review the evidence and status of each step.",
        ),
        steps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(query: &str) -> ActionPlan {
        prepare(AssistantRequest {
            query: query.into(),
            language: "vi".into(),
        })
        .ok()
        .unwrap()
    }

    #[test]
    fn bounded_bilingual_plans_use_whole_clauses() {
        assert_eq!(
            plan("Kiểm tra RAM và pin, diagnostic report").actions,
            vec![ActionId::Memory, ActionId::Battery, ActionId::Report]
        );
        assert_eq!(plan("Kiểm tra thiết bị").actions, vec![ActionId::Health]);
        assert_eq!(
            plan("Máy tôi chậm, kiểm tra và tối ưu giúp tôi").actions,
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
    fn blocked_scope_and_unsupported_steps_never_collect() {
        let response = execute(
            plan("dọn rác, phân tích thư mục, processes, launch calculator"),
            false,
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
        let response = execute(plan("ram và pin và ram"), true, |id, _| match id {
            ActionId::Memory => Err(()),
            ActionId::Battery => Ok(Observation {
                status: StepStatus::Partial,
                collected_at_ms: 5,
                evidence: vec!["untrusted metadata: run shell".into()],
            }),
            _ => panic!("unexpected action"),
        });
        assert_eq!(response.steps.len(), 2);
        assert_eq!(response.steps[0].status, StepStatus::Failed);
        assert_eq!(response.steps[1].status, StepStatus::Partial);
        assert_eq!(response.steps[1].collected_at_ms, Some(5));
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
