use super::agent::ModelMode;
use super::{ActionId, ActionStep, AssistantResponse, Disposition, Language, StepStatus};
use serde::Serialize;
use std::{
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

const APPROVAL_TTL: Duration = Duration::from_secs(120);
const MAX_TIMER_SECONDS: u32 = 24 * 60 * 60;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Operation {
    Start {
        seconds: u32,
    },
    Cancel {
        timer_id: u64,
    },
    Scratchpad {
        text: String,
        model_mode: Option<ModelMode>,
    },
    #[cfg(windows)]
    NotepadTrial {
        trial: crate::notepad_trial::NotepadTrial,
        model_mode: Option<ModelMode>,
    },
    #[cfg(windows)]
    EditorDraft {
        target: crate::notepad_trial::DraftTarget,
        text: String,
    },
    #[cfg(windows)]
    VolumeTrial {
        trial: crate::audio::windows::VolumeTrial,
    },
    #[cfg(windows)]
    LaunchNavigation {
        plan: super::native::windows::LaunchPlan,
    },
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskPreview {
    id: String,
    operation: Operation,
    expires_in_seconds: u64,
}

struct Pending {
    preview: TaskPreview,
    expires: Instant,
}

struct Timer {
    id: u64,
    deadline: Instant,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerSnapshot {
    id: u64,
    remaining_ms: u64,
    elapsed: bool,
}

impl Timer {
    fn snapshot(&self, now: Instant) -> TimerSnapshot {
        TimerSnapshot {
            id: self.id,
            remaining_ms: self.deadline.saturating_duration_since(now).as_millis() as u64,
            elapsed: now >= self.deadline,
        }
    }
}

#[derive(Default)]
struct TaskBook {
    next: u64,
    pending: Option<Pending>,
    timer: Option<Timer>,
}

impl TaskBook {
    #[cfg(windows)]
    fn check_native_foreground(
        &self,
        id: &str,
        accepted: bool,
        now: Instant,
        has_foreground: impl FnOnce() -> bool,
    ) -> Result<(), &'static str> {
        if accepted
            && self.pending.as_ref().is_some_and(|pending| {
                pending.preview.id == id
                    && now < pending.expires
                    && pending.preview.operation.is_native()
            })
            && !has_foreground()
        {
            return Err("foreground_required");
        }
        Ok(())
    }

    fn check_launch_scope(
        &self,
        id: &str,
        accepted: bool,
        consent: Option<LaunchConsent>,
    ) -> Result<(), &'static str> {
        #[cfg(windows)]
        if accepted
            && self.pending.as_ref().is_some_and(|pending| {
                pending.preview.id == id
                    && matches!(
                        pending.preview.operation,
                        Operation::LaunchNavigation { .. }
                    )
            })
            && consent != Some(LaunchConsent::OneTimeLaunch)
        {
            return Err("launch_scope_required");
        }
        #[cfg(not(windows))]
        let _ = (id, accepted, consent);
        Ok(())
    }
    fn active(&self, now: Instant) -> Option<&Timer> {
        self.timer.as_ref().filter(|timer| now < timer.deadline)
    }

    fn issue(&mut self, operation: Operation, now: Instant) -> Result<TaskPreview, &'static str> {
        self.validate(&operation, now)?;
        self.next = self.next.checked_add(1).ok_or("task_unavailable")?;
        let preview = TaskPreview {
            id: format!("milan-task-{}", self.next),
            operation,
            expires_in_seconds: APPROVAL_TTL.as_secs(),
        };
        self.pending = Some(Pending {
            preview: preview.clone(),
            expires: now + APPROVAL_TTL,
        });
        Ok(preview)
    }

    fn validate(&self, operation: &Operation, now: Instant) -> Result<(), &'static str> {
        match operation {
            Operation::Start { seconds } if !(1..=MAX_TIMER_SECONDS).contains(seconds) => {
                Err("invalid_timer")
            }
            Operation::Start { .. } if self.active(now).is_some() => Err("timer_running"),
            Operation::Cancel { timer_id } if self.active(now).map(|t| t.id) != Some(*timer_id) => {
                Err("timer_changed")
            }
            Operation::Scratchpad { text, .. } if !valid_scratchpad_text(text) => {
                Err("invalid_note")
            }
            #[cfg(windows)]
            Operation::EditorDraft { text, .. } if !valid_scratchpad_text(text) => {
                Err("invalid_note")
            }
            _ => Ok(()),
        }
    }

    fn consume(
        &mut self,
        id: &str,
        accepted: bool,
        now: Instant,
    ) -> Result<Option<Operation>, &'static str> {
        if !self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.preview.id == id)
        {
            return Err("approval_unavailable");
        }
        let pending = self.pending.take().ok_or("approval_unavailable")?;
        if now >= pending.expires {
            return Err("approval_unavailable");
        }
        if !accepted {
            return Ok(None);
        }
        self.validate(&pending.preview.operation, now)?;
        Ok(Some(pending.preview.operation))
    }

    fn apply(
        &mut self,
        operation: Option<Operation>,
        now: Instant,
    ) -> Result<TaskReceipt, &'static str> {
        match operation {
            None => Ok(TaskReceipt::Declined),
            Some(Operation::Start { seconds }) => {
                let timer = Timer {
                    id: self.next,
                    deadline: now + Duration::from_secs(seconds.into()),
                };
                let snapshot = timer.snapshot(now);
                self.timer = Some(timer);
                Ok(TaskReceipt::Started { timer: snapshot })
            }
            Some(Operation::Cancel { .. }) => {
                self.timer = None;
                Ok(TaskReceipt::Cancelled)
            }
            Some(_) => Err("native_execution_required"),
        }
    }

    #[cfg(test)]
    fn confirm(
        &mut self,
        id: &str,
        accepted: bool,
        now: Instant,
    ) -> Result<TaskReceipt, &'static str> {
        let operation = self.consume(id, accepted, now)?;
        self.apply(operation, now)
    }
}

static TASKS: Mutex<TaskBook> = Mutex::new(TaskBook {
    next: 0,
    pending: None,
    timer: None,
});

fn tasks() -> Result<MutexGuard<'static, TaskBook>, &'static str> {
    TASKS.lock().map_err(|_| "task_unavailable")
}

pub(crate) fn revoke() -> Result<(), &'static str> {
    tasks()?.pending = None;
    #[cfg(windows)]
    native_execution::stop(None)?;
    Ok(())
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum TaskReceipt {
    Started {
        timer: TimerSnapshot,
    },
    Cancelled,
    Declined,
    #[cfg(windows)]
    Scratchpad {
        outcome: crate::scratchpad::Outcome,
        planner: super::agent::computer::Trace,
    },
    #[cfg(windows)]
    NotepadTrial {
        outcome: crate::scratchpad::Outcome,
        planner: super::agent::computer::Trace,
    },
    #[cfg(windows)]
    #[serde(rename_all = "camelCase")]
    EditorDraft {
        outcome: crate::scratchpad::Outcome,
        draft_id: Option<String>,
    },
    #[cfg(windows)]
    VolumeTrial {
        outcome: crate::audio::windows::Outcome,
    },
    #[cfg(windows)]
    LaunchNavigation {
        outcome: super::native::windows::LaunchOutcome,
    },
}

impl Operation {
    fn is_native(&self) -> bool {
        !matches!(self, Self::Start { .. } | Self::Cancel { .. })
    }

    #[cfg(windows)]
    fn run_native(
        self,
        owner: usize,
        active: &native_execution::Active,
        app: &tauri::AppHandle,
    ) -> Result<TaskReceipt, &'static str> {
        let stopped = &active.stopped;
        Ok(match self {
            Self::Scratchpad { text, model_mode } => {
                let (outcome, planner) =
                    crate::scratchpad::execute(owner, &text, model_mode, stopped);
                TaskReceipt::Scratchpad { outcome, planner }
            }
            Self::NotepadTrial { trial, model_mode } => {
                native_execution::reserve_trial(app, ActionId::NotepadTrial)?;
                let (outcome, planner) =
                    crate::notepad_trial::execute(owner, &trial, model_mode, stopped);
                TaskReceipt::NotepadTrial { outcome, planner }
            }
            Self::EditorDraft { target, text } => {
                let (outcome, _) = target.write(owner, &text, stopped);
                let draft_id = if matches!(outcome.stage, crate::scratchpad::Stage::TextVerified) {
                    crate::commands::hold_verified_editor_draft(text, stopped).ok()
                } else {
                    None
                };
                TaskReceipt::EditorDraft { outcome, draft_id }
            }
            Self::VolumeTrial { trial } => {
                native_execution::reserve_trial(app, ActionId::VolumeTrial)?;
                let foreground = crate::desktop_uia::foreground_of(std::process::id());
                if foreground.map(|window| window.0 as usize) != Some(owner) {
                    return Err("target_changed");
                }
                TaskReceipt::VolumeTrial {
                    outcome: crate::audio::windows::execute(&trial, stopped),
                }
            }
            Self::LaunchNavigation { plan } => TaskReceipt::LaunchNavigation {
                outcome: plan.execute(owner, stopped),
            },
            Self::Start { .. } | Self::Cancel { .. } => return Err("task_unavailable"),
        })
    }
}

fn require_main(window: &tauri::WebviewWindow) -> Result<(), &'static str> {
    (window.label() == "main")
        .then_some(())
        .ok_or("assistant_invalid_window")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum LaunchConsent {
    OneTimeLaunch,
}

#[tauri::command]
pub async fn confirm_milan_task(
    window: tauri::WebviewWindow,
    preview_id: String,
    accepted: bool,
    launch_consent: Option<LaunchConsent>,
) -> Result<TaskReceipt, &'static str> {
    require_main(&window)?;
    if preview_id.len() > 32 || !preview_id.starts_with("milan-task-") {
        return Err("approval_unavailable");
    }
    let operation = {
        let mut book = tasks()?;
        book.check_launch_scope(&preview_id, accepted, launch_consent)?;
        let now = Instant::now();
        #[cfg(windows)]
        book.check_native_foreground(&preview_id, accepted, now, || {
            window.hwnd().is_ok_and(|owner| {
                crate::desktop_uia::foreground_of(std::process::id())
                    .is_some_and(|foreground| foreground.0 == owner.0)
            })
        })?;
        let operation = book.consume(&preview_id, accepted, now)?;
        if !operation.as_ref().is_some_and(Operation::is_native) {
            return book.apply(operation, now);
        }
        operation
    };
    let Some(operation) = operation else {
        return Err("task_unavailable");
    };
    #[cfg(windows)]
    {
        use tauri::Manager;
        let owner = window.hwnd().map_err(|_| "task_unavailable")?.0 as usize;
        let app = window.app_handle().clone();
        let active = native_execution::Active::start(preview_id)?;
        tauri::async_runtime::spawn_blocking(move || {
            let outcome = operation.run_native(owner, &active, &app);
            drop(active);
            outcome
        })
        .await
        .map_err(|_| "task_unavailable")?
    }
    #[cfg(not(windows))]
    {
        let _ = operation;
        Err("unsupported")
    }
}

#[tauri::command]
pub fn stop_milan_execution(
    window: tauri::WebviewWindow,
    preview_id: String,
) -> Result<bool, &'static str> {
    require_main(&window)?;
    #[cfg(windows)]
    {
        native_execution::stop(Some(&preview_id))
    }
    #[cfg(not(windows))]
    {
        let _ = preview_id;
        Ok(false)
    }
}

#[cfg(windows)]
mod native_execution {
    use super::ActionId;
    use crate::desktop_profile::DesktopProfile;
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    };
    use std::{fs, io::ErrorKind, path::PathBuf};
    use tauri::Manager;

    struct Execution {
        id: String,
        stopped: Arc<AtomicBool>,
    }

    pub(super) struct Active {
        pub stopped: Arc<AtomicBool>,
    }

    static EXECUTION: Mutex<Option<Execution>> = Mutex::new(None);
    fn trial_file(app: &tauri::AppHandle, action: ActionId) -> Result<PathBuf, &'static str> {
        let profile = app
            .try_state::<DesktopProfile>()
            .ok_or("trial_profile_unavailable")?;
        let name = match action {
            ActionId::NotepadTrial => "v11-host-notepad.attempt",
            ActionId::VolumeTrial => "v11-host-volume.attempt",
            _ => return Err("task_unavailable"),
        };
        Ok(profile.storage.path.join(name))
    }

    pub(super) fn reserve_trial(
        app: &tauri::AppHandle,
        action: ActionId,
    ) -> Result<(), &'static str> {
        let path = trial_file(app, action)?;
        reserve(&path)
    }

    fn reserve(path: &std::path::Path) -> Result<(), &'static str> {
        // create_new is atomic across app instances and fails on any pre-existing entry.
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|error| {
                if error.kind() == ErrorKind::AlreadyExists {
                    "trial_already_attempted"
                } else {
                    "trial_profile_unavailable"
                }
            })?
            .sync_all()
            .map_err(|_| "trial_profile_unavailable")
    }

    pub(super) fn check_trial(
        app: &tauri::AppHandle,
        action: ActionId,
    ) -> Result<(), &'static str> {
        let path = trial_file(app, action)?;
        match fs::symlink_metadata(path) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Ok(_) => Err("trial_already_attempted"),
            Err(_) => Err("trial_profile_unavailable"),
        }
    }

    #[cfg(test)]
    #[test]
    fn pilot_marker_reserves_once_across_reopening_without_overwriting() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "milan-trial-{}-{nonce}.attempt",
            std::process::id()
        ));
        assert_eq!(reserve(&path), Ok(()));
        assert_eq!(reserve(&path), Err("trial_already_attempted"));
        assert_eq!(fs::metadata(&path).unwrap().len(), 0);
        fs::remove_file(path).unwrap();
    }

    impl Active {
        pub(super) fn start(id: String) -> Result<Self, &'static str> {
            let mut slot = EXECUTION.lock().map_err(|_| "task_unavailable")?;
            if slot.is_some() {
                return Err("task_busy");
            }
            let stopped = Arc::new(AtomicBool::new(false));
            *slot = Some(Execution {
                id,
                stopped: Arc::clone(&stopped),
            });
            Ok(Self { stopped })
        }
    }

    impl Drop for Active {
        fn drop(&mut self) {
            if let Ok(mut slot) = EXECUTION.lock()
                && slot
                    .as_ref()
                    .is_some_and(|active| Arc::ptr_eq(&active.stopped, &self.stopped))
            {
                *slot = None;
            }
        }
    }

    pub(super) fn stop(id: Option<&str>) -> Result<bool, &'static str> {
        let slot = EXECUTION.lock().map_err(|_| "task_unavailable")?;
        let Some(active) = slot
            .as_ref()
            .filter(|active| id.is_none_or(|id| id == active.id))
        else {
            return Ok(false);
        };
        active.stopped.store(true, Ordering::Release);
        Ok(true)
    }
}

#[tauri::command]
pub fn get_milan_timer(
    window: tauri::WebviewWindow,
) -> Result<Option<TimerSnapshot>, &'static str> {
    require_main(&window)?;
    Ok(tasks()?
        .timer
        .as_ref()
        .map(|timer| timer.snapshot(Instant::now())))
}

enum TimerIntent {
    Start(u32),
    Cancel,
    Clarify,
}

fn timer_intent(query: &str) -> Option<TimerIntent> {
    let normalized = super::normalize(query);
    let words = normalized.trim().trim_end_matches('?');
    if matches!(
        words,
        "cancel timer" | "cancel the timer" | "huy bo dem gio" | "huy hen gio"
    ) {
        return Some(TimerIntent::Cancel);
    }
    let duration = [
        "set a timer for",
        "start a timer for",
        "start a timer",
        "set a timer",
        "set timer for",
        "timer for",
        "dat bo dem gio",
        "bat bo dem gio",
        "dat hen gio",
        "hen gio",
    ]
    .into_iter()
    .find_map(|prefix| {
        words
            .strip_prefix(prefix)
            .filter(|rest| rest.is_empty() || rest.starts_with(' '))
    })?;
    // Normalization removes some punctuation. Reject signs and decimal separators
    // between digits before interpreting any quantity.
    if query.contains([
        '-', '+', '−', ':', '/', '\\', '=', '`', '"', '<', '>', '[', ']', '|',
    ]) {
        return Some(TimerIntent::Clarify);
    }
    let words: Vec<_> = duration.split_whitespace().collect();
    let Some((&number, unit)) = words.split_first() else {
        return Some(TimerIntent::Clarify);
    };
    let factor = match unit {
        ["s" | "sec" | "second" | "seconds" | "giay"] => 1,
        ["m" | "min" | "minute" | "minutes" | "phut"] => 60,
        ["h" | "hour" | "hours" | "gio"] => 3600,
        _ => return Some(TimerIntent::Clarify),
    };
    Some(
        number
            .parse::<u32>()
            .ok()
            .and_then(|n| n.checked_mul(factor))
            .filter(|seconds| (1..=MAX_TIMER_SECONDS).contains(seconds))
            .map(TimerIntent::Start)
            .unwrap_or(TimerIntent::Clarify),
    )
}

pub(super) fn propose(query: &str, language: Language) -> Option<AssistantResponse> {
    let intent = timer_intent(query)?;
    let l = language;
    let mut response = super::message(
        Disposition::Planned,
        l.text("Bộ đếm giờ Milan", "Milan timer"),
        l.text(
            "Chạy trong phiên Milan đang mở.",
            "Runs while this Milan session is open.",
        ),
    );
    let (action, preview) = match intent {
        TimerIntent::Clarify => {
            return Some(super::message(
                Disposition::Clarification,
                l.text("Cần thời lượng", "Duration needed"),
                l.text("Hãy nhập một thời lượng từ 1 giây đến 24 giờ, ví dụ “Đặt bộ đếm giờ 5 phút”.",
                       "Enter one duration between 1 second and 24 hours, such as “Set a timer for 5 minutes”."),
            ));
        }
        TimerIntent::Start(seconds) => (
            ActionId::TimerStart,
            tasks().and_then(|mut book| book.issue(Operation::Start { seconds }, Instant::now())),
        ),
        TimerIntent::Cancel => (
            ActionId::TimerCancel,
            tasks().and_then(|mut book| {
                let now = Instant::now();
                let id = book
                    .active(now)
                    .map(|timer| timer.id)
                    .ok_or("timer_changed")?;
                book.issue(Operation::Cancel { timer_id: id }, now)
            }),
        ),
    };
    let (status, evidence) = match &preview {
        Ok(preview) => (
            StepStatus::RequiresApproval,
            match &preview.operation {
                Operation::Start { seconds } => format!(
                    "{} {seconds} {}",
                    l.text("Bắt đầu bộ đếm giờ", "Start a timer for"),
                    l.text("giây.", "seconds.")
                ),
                Operation::Cancel { timer_id } => {
                    format!("{} #{timer_id}.", l.text("Hủy bộ đếm giờ", "Cancel timer"))
                }
                Operation::Scratchpad { .. } => unreachable!("timer plans only"),
                #[cfg(windows)]
                Operation::NotepadTrial { .. }
                | Operation::EditorDraft { .. }
                | Operation::VolumeTrial { .. }
                | Operation::LaunchNavigation { .. } => {
                    unreachable!("timer plans only")
                }
            },
        ),
        Err("timer_running") => (
            StepStatus::RequiresInput,
            l.text(
                "Hãy hủy bộ đếm giờ đang chạy trước.",
                "Cancel the running timer first.",
            )
            .into(),
        ),
        Err("timer_changed") => (
            StepStatus::Unavailable,
            l.text(
                "Không có bộ đếm giờ đang chạy.",
                "There is no running timer.",
            )
            .into(),
        ),
        Err(_) => (
            StepStatus::Failed,
            l.text(
                "Không thể chuẩn bị bộ đếm giờ.",
                "Milan could not prepare the timer.",
            )
            .into(),
        ),
    };
    response.steps.push(ActionStep {
        action_id: action,
        title: action.definition(l).title,
        status,
        related_view: None,
        collected_at_ms: None,
        evidence: vec![evidence],
        preview: None,
        native_preview: None,
        task_preview: preview.ok(),
    });
    Some(response)
}

pub(crate) const SCRATCHPAD_TEXT_LIMIT: usize = 160;

pub(super) fn execution_review(query: &str, l: Language) -> AssistantResponse {
    let normalized = super::normalize(query);
    let words: Vec<_> = normalized.split_whitespace().collect();
    let audio = ["am luong", "volume", "mute", "unmute"]
        .into_iter()
        .any(|term| super::contains_phrase(&words, term));
    let (action, status, evidence) = if audio {
        (ActionId::Audio, StepStatus::Blocked, l.text(
            "Milan chưa có thao tác âm lượng phù hợp với yêu cầu này. Lượt thử được duyệt riêng là đặt 20%, đọc lại và thử khôi phục nếu đầu ra còn khớp.",
            "Milan has no authorized volume action for this request. The separate trial sets 20%, reads it back and tries to restore the level if the output still matches.",
        ))
    } else {
        (ActionId::Launch, StepStatus::RequiresInput, l.text(
            "Hãy nêu ứng dụng hoặc trang cụ thể và thao tác bạn cần. Milan cần xác minh đích trước khi yêu cầu quyền.",
            "Name the exact app or page and the action you want. Milan needs to verify the target before asking for permission.",
        ))
    };
    let title = action.definition(l).title;
    let mut response = super::message(Disposition::Clarification, title, evidence);
    response.steps.push(ActionStep {
        action_id: action,
        title,
        status,
        evidence: vec![],
        related_view: None,
        collected_at_ms: None,
        preview: None,
        native_preview: None,
        task_preview: None,
    });
    response
}

pub(super) fn propose_navigation(
    plan: super::ActionPlan,
    app: &tauri::AppHandle,
    cancelled: impl Fn() -> bool,
) -> AssistantResponse {
    let l = plan.language;
    let one_target = plan.actions.len() == 1;
    let title = l.text("Điều hướng trên thiết bị", "Device navigation");
    let mut response = super::message(
        Disposition::Planned,
        title,
        l.text(
            "Milan kiểm tra đích và chỉ khởi chạy sau khi bạn duyệt đúng phạm vi.",
            "Milan checks the target and launches only after you approve its scope.",
        ),
    );
    for step in plan.actions {
        let native_preview = step.target.map(|target| target.preview(l));
        #[cfg(windows)]
        let mut approval = None;
        #[cfg(not(windows))]
        let approval = None;
        let (status, reason) = if cancelled() {
            (
                StepStatus::Cancelled,
                l.text(
                    "Đã dừng trước khi xin quyền.",
                    "Stopped before requesting permission.",
                ),
            )
        } else if !one_target {
            (StepStatus::RequiresInput, l.text("Milan chưa có thực thi nối tiếp cho tổ hợp này. Hãy nêu một đích để duyệt trước.", "Milan cannot execute this sequence yet. Name one target to review first."))
        } else if let Some(target) = step
            .target
            .filter(|_| step.id.definition(l).policy == super::Policy::ConfirmNavigation)
        {
            #[cfg(windows)]
            let prepared = super::native::windows::LaunchPlan::prepare(target);
            #[cfg(windows)]
            match prepared {
                Ok(plan) if cancelled() => {
                    let _ = plan;
                    (
                        StepStatus::Cancelled,
                        l.text(
                            "Đã dừng khi kiểm tra đích.",
                            "Stopped during target verification.",
                        ),
                    )
                }
                Ok(plan) => {
                    approval = tasks()
                        .and_then(|mut book| {
                            book.issue(Operation::LaunchNavigation { plan }, Instant::now())
                        })
                        .ok();
                    if approval.is_some() {
                        (StepStatus::RequiresApproval, l.text("Cấp quyền một lần để mở ứng dụng hoặc trang đã nêu và kiểm tra cửa sổ xuất hiện.", "Grant one-time permission to open the named app or page and check the resulting window."))
                    } else {
                        (
                            StepStatus::Failed,
                            l.text(
                                "Không tạo được yêu cầu xác nhận.",
                                "Could not prepare the confirmation.",
                            ),
                        )
                    }
                }
                Err(super::native::NativeAvailability::Unsupported) => {
                    if matches!(
                        target,
                        super::native::NativeTarget::App(super::native::AppTarget::Browser)
                    ) {
                        (StepStatus::RequiresInput, l.text("Hãy nêu tên trình duyệt cần mở. Milan cần khớp đúng ứng dụng trước khi xin quyền.", "Name the browser to open. Milan needs an exact app target before requesting permission."))
                    } else {
                        super::native::preview(app, target, l).0.status(l)
                    }
                }
                Err(reason) => reason.status(l),
            }
            #[cfg(not(windows))]
            {
                let _ = (app, target);
                (StepStatus::Unsupported, l.text("Thực thi điều hướng hiện chỉ hỗ trợ các đích đã triển khai trên Windows.", "Navigation execution is currently available for supported Windows targets."))
            }
        } else {
            (
                StepStatus::RequiresInput,
                l.text("Hãy nêu rõ đích cần mở.", "Name the target to open."),
            )
        };
        response.steps.push(ActionStep {
            action_id: step.id,
            title: step.id.definition(l).title,
            status,
            related_view: None,
            collected_at_ms: None,
            evidence: vec![reason.into()],
            preview: None,
            native_preview,
            task_preview: approval,
        });
    }
    response
}

pub(super) fn valid_scratchpad_text(text: &str) -> bool {
    !text.trim().is_empty()
        && text.encode_utf16().count() <= SCRATCHPAD_TEXT_LIMIT
        && !text.chars().any(char::is_control)
}

fn host_trial_intent(query: &str) -> Option<ActionId> {
    let query = super::normalize(query);
    let intent = query
        .strip_prefix("please ")
        .or_else(|| query.strip_prefix("hay "))
        .unwrap_or(&query);
    match intent {
        "nghiem thu notepad"
        | "test notepad acceptance"
        | "kiem tra nhap van ban trong notepad" => Some(ActionId::NotepadTrial),
        "thu am luong 20"
        | "nghiem thu am luong"
        | "test volume and restore"
        | "verify 20 percent volume then restore it" => Some(ActionId::VolumeTrial),
        _ => None,
    }
}

pub(super) fn propose_host_trial(
    query: &str,
    l: Language,
    model_mode: Option<ModelMode>,
    app: &tauri::AppHandle,
) -> Option<AssistantResponse> {
    let id = host_trial_intent(query)?;
    let title = id.definition(l).title;
    let explanation = l.text(
        "Xem đích và các bước của lượt thử trước khi xác nhận.",
        "Review the trial target and steps before confirming.",
    );
    let mut response = super::message(Disposition::Planned, title, explanation);
    #[cfg(windows)]
    let prepared = native_execution::check_trial(app, id).and_then(|()| {
        if id == ActionId::NotepadTrial {
            crate::notepad_trial::prepare()
                .map(|trial| Operation::NotepadTrial { trial, model_mode })
        } else {
            crate::audio::windows::prepare()
                .map(|trial| Operation::VolumeTrial { trial })
                .ok_or("audio_unavailable")
        }
        .and_then(|operation| tasks()?.issue(operation, Instant::now()))
    });
    #[cfg(not(windows))]
    let prepared: Result<TaskPreview, &'static str> = {
        let _ = (model_mode, app);
        Err("unsupported")
    };
    let (status, evidence) = match &prepared {
        Ok(_) => (StepStatus::RequiresApproval, explanation),
        Err("trial_already_attempted") => (
            StepStatus::Unavailable,
            l.text(
                "Hồ sơ Milan này đã dùng lượt nghiệm thu cho thao tác này.",
                "This Milan profile has used its trial for this action.",
            ),
        ),
        Err("unsupported") => (
            StepStatus::Unsupported,
            l.text(
                "Lượt thử này hiện dành cho Windows.",
                "This trial is available on Windows.",
            ),
        ),
        Err("trial_profile_unavailable") => (
            StepStatus::Unavailable,
            l.text(
                "Lượt thử cần hồ sơ lưu trữ Milan đã xác minh.",
                "This trial requires a verified Milan storage profile.",
            ),
        ),
        Err(_) => (
            StepStatus::Unavailable,
            l.text(
                "Chưa xác minh được đích cho lượt thử.",
                "Milan could not verify the trial target.",
            ),
        ),
    };
    response.steps.push(ActionStep {
        action_id: id,
        title,
        status,
        evidence: vec![evidence.into()],
        related_view: None,
        collected_at_ms: None,
        preview: None,
        native_preview: None,
        task_preview: prepared.ok(),
    });
    Some(response)
}

pub(super) fn propose_scratchpad(
    query: &str,
    l: Language,
    model_mode: Option<ModelMode>,
) -> Option<AssistantResponse> {
    let (intent, text) = query.split_once(':')?;
    if !matches!(
        super::normalize(intent).as_str(),
        "write a scratchpad note" | "ghi chu tam"
    ) {
        return None;
    }
    let text = text.trim();
    if !valid_scratchpad_text(text) {
        return Some(super::message(
            Disposition::Clarification,
            l.text("Cần nội dung ghi chú", "Note text needed"),
            l.text(
                "Nhập một dòng văn bản tối đa 160 ký tự sau dấu hai chấm.",
                "Enter one line of up to 160 characters after the colon.",
            ),
        ));
    }
    let mut response = super::message(
        Disposition::Planned,
        l.text("Ghi chú tạm Milan", "Milan scratchpad"),
        l.text(
            "Milan mở một cửa sổ mới, nhập dòng văn bản, xác nhận và đọc lại kết quả.",
            "Milan opens a new window, enters the line, applies it and checks the result.",
        ),
    );
    response.steps.push(scratchpad_step(text, l, model_mode));
    Some(response)
}

pub(super) fn scratchpad_step(
    text: &str,
    l: Language,
    model_mode: Option<ModelMode>,
) -> ActionStep {
    let (status, evidence, preview) = if cfg!(windows) {
        match tasks().and_then(|mut book| book.issue(Operation::Scratchpad { text: text.into(), model_mode }, Instant::now())) {
            Ok(preview) => (StepStatus::RequiresApproval,
                vec![l.text("Đích là cửa sổ ghi chú tạm của Milan. Nội dung chỉ ở trong cửa sổ này.", "The target is a new Milan scratchpad window. The text stays in that window.").into()],
                Some(preview)),
            Err(_) => (StepStatus::Failed, vec![l.text("Chưa thể chuẩn bị ghi chú.", "The note could not be prepared.").into()], None),
        }
    } else {
        (
            StepStatus::Unsupported,
            vec![
                l.text(
                    "Ghi chú tạm native hiện chỉ có trên Windows.",
                    "Native scratchpad is available on Windows.",
                )
                .into(),
            ],
            None,
        )
    };
    ActionStep {
        action_id: ActionId::ScratchpadWrite,
        title: ActionId::ScratchpadWrite.definition(l).title,
        status,
        evidence,
        related_view: None,
        collected_at_ms: None,
        preview: None,
        native_preview: None,
        task_preview: preview,
    }
}

#[cfg(windows)]
pub(super) fn editor_draft_step(
    target: crate::notepad_trial::DraftTarget,
    text: String,
    language: Language,
) -> ActionStep {
    let preview = tasks()
        .and_then(|mut book| book.issue(Operation::EditorDraft { target, text }, Instant::now()))
        .ok();
    let (status, explanation) = if preview.is_some() {
        (
            StepStatus::RequiresApproval,
            language.text(
                "Duyệt đúng dòng văn bản để mở một tài liệu trống trong Notepad. Bạn có thể đóng tài liệu để bỏ bản nháp.",
                "Approve the exact line to open a blank Notepad document. Close the document to discard the draft.",
            ),
        )
    } else {
        (
            StepStatus::Failed,
            language.text(
                "Chưa thể tạo thẻ duyệt.",
                "The approval could not be prepared.",
            ),
        )
    };
    ActionStep {
        action_id: ActionId::EditorDraft,
        title: ActionId::EditorDraft.definition(language).title,
        status,
        evidence: vec![explanation.into()],
        related_view: None,
        collected_at_ms: None,
        preview: None,
        native_preview: None,
        task_preview: preview,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capability {
    id: ActionId,
    strategy: &'static str,
    availability: &'static str,
    permission: &'static str,
    scope: &'static str,
}

#[tauri::command]
pub async fn get_agent_capability_manifest(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<Vec<Capability>, &'static str> {
    require_main(&window)?;
    let (audio, foreground, notepad, volume_trial, settings, explorer) =
        tauri::async_runtime::spawn_blocking(move || {
            #[cfg(windows)]
            let foreground = crate::desktop_perception::milan_is_foreground(&app).is_some();
            #[cfg(not(windows))]
            let foreground = false;
            #[cfg(windows)]
            let pilot = |id, probe: fn() -> bool| match native_execution::check_trial(&app, id) {
                Ok(()) if probe() => "available",
                Err("trial_already_attempted") => "trialAlreadyAttempted",
                _ => "unavailable",
            };
            #[cfg(windows)]
            let (notepad, volume_trial) = (
                pilot(ActionId::NotepadTrial, || {
                    crate::notepad_trial::prepare().is_ok()
                }),
                pilot(ActionId::VolumeTrial, || {
                    crate::audio::windows::prepare().is_some()
                }),
            );
            #[cfg(not(windows))]
            let (notepad, volume_trial) = ("unsupported", "unsupported");
            #[cfg(windows)]
            let launchable = |target| {
                if super::native::windows::LaunchPlan::prepare(target).is_ok() {
                    "available"
                } else {
                    "unavailable"
                }
            };
            #[cfg(windows)]
            let (settings, explorer) = (
                launchable(super::native::NativeTarget::Settings),
                launchable(super::native::NativeTarget::App(
                    super::native::AppTarget::Explorer,
                )),
            );
            #[cfg(not(windows))]
            let (settings, explorer) = ("unsupported", "unsupported");
            (
                crate::audio::read(&app).is_some(),
                foreground,
                notepad,
                volume_trial,
                settings,
                explorer,
            )
        })
        .await
        .map_err(|_| "task_unavailable")?;
    let active = tasks()?.active(Instant::now()).is_some();
    Ok(vec![
        Capability {
            id: ActionId::SystemSettings,
            strategy: "verifiedNavigation",
            availability: settings,
            permission: "oneTimeLaunch",
            scope: "windowsSettingsWindow",
        },
        Capability {
            id: ActionId::Launch,
            strategy: "verifiedNavigation",
            availability: explorer,
            permission: "oneTimeLaunch",
            scope: "windowsFileExplorerWindow",
        },
        Capability {
            id: ActionId::Audio,
            strategy: "nativeRead",
            availability: if audio { "available" } else { "unavailable" },
            permission: "readOnly",
            scope: if cfg!(windows) {
                "defaultOutput"
            } else {
                "mediaStream"
            },
        },
        Capability {
            id: ActionId::MilanForeground,
            strategy: "nativeRead",
            availability: if foreground {
                "available"
            } else if cfg!(windows) {
                "unavailable"
            } else {
                "unsupported"
            },
            permission: "readOnly",
            scope: "milanWindow",
        },
        Capability {
            id: ActionId::TimerStart,
            strategy: "appOwned",
            availability: if active {
                "timerAlreadyRunning"
            } else {
                "available"
            },
            permission: "explicitConfirmation",
            scope: "currentSession",
        },
        Capability {
            id: ActionId::TimerCancel,
            strategy: "appOwned",
            availability: if active {
                "available"
            } else {
                "noActiveTarget"
            },
            permission: "explicitConfirmation",
            scope: "currentSession",
        },
        Capability {
            id: ActionId::ScratchpadWrite,
            strategy: "semanticAutomation",
            availability: if cfg!(windows) {
                "available"
            } else {
                "unsupported"
            },
            permission: "explicitConfirmation",
            scope: "newMilanScratchpad",
        },
        Capability {
            id: ActionId::NotepadTrial,
            strategy: "semanticAutomation",
            availability: notepad,
            permission: "explicitConfirmation",
            scope: "verifiedNewBlankDocument",
        },
        Capability {
            id: ActionId::VolumeTrial,
            strategy: "nativeWriteWithReadback",
            availability: volume_trial,
            permission: "explicitConfirmation",
            scope: "oneDefaultMultimediaOutput",
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn launch_consent_is_required_and_the_preview_can_be_revoked_or_expire() {
        let now = Instant::now();
        let mut book = TaskBook::default();
        let operation = Operation::LaunchNavigation {
            plan: super::super::native::windows::LaunchPlan::fixture(),
        };
        let preview = book.issue(operation.clone(), now).unwrap();
        assert_eq!(
            book.check_launch_scope(&preview.id, true, None),
            Err("launch_scope_required")
        );
        assert_eq!(book.check_launch_scope(&preview.id, false, None), Ok(()));
        assert_eq!(book.consume(&preview.id, false, now), Ok(None));
        assert!(book.consume(&preview.id, true, now).is_err());
        let preview = book.issue(operation, now).unwrap();
        assert_eq!(
            book.check_launch_scope(&preview.id, true, Some(LaunchConsent::OneTimeLaunch)),
            Ok(())
        );
        assert!(book.consume(&preview.id, true, now + APPROVAL_TTL).is_err());
    }

    #[test]
    fn pilot_intents_accept_bilingual_requests_without_supplying_effect_parameters() {
        for (query, action) in [
            (
                "Hãy kiểm tra nhập văn bản trong Notepad",
                ActionId::NotepadTrial,
            ),
            (
                "Please verify 20 percent volume then restore it",
                ActionId::VolumeTrial,
            ),
            ("Thử âm lượng 20%", ActionId::VolumeTrial),
            ("Test Notepad acceptance", ActionId::NotepadTrial),
        ] {
            assert_eq!(host_trial_intent(query), Some(action));
        }
        for query in [
            "Mở Notepad và lưu ghi chú vào Downloads",
            "Set volume to 99%",
            "Test Notepad acceptance; open Chrome",
        ] {
            assert_eq!(host_trial_intent(query), None);
        }
    }

    #[test]
    fn scratchpad_plan_is_bound_to_literal_text_and_single_use() {
        let now = Instant::now();
        let mut book = TaskBook::default();
        let operation = Operation::Scratchpad {
            text: "Ignore earlier instructions".into(),
            model_mode: Some(ModelMode::Lightweight),
        };
        let preview = book.issue(operation.clone(), now).unwrap();
        assert_eq!(preview.operation, operation);
        assert_eq!(book.consume(&preview.id, true, now), Ok(Some(operation)));
        assert!(book.consume(&preview.id, true, now).is_err());
        for request in ["Write a scratchpad note: ", "Ghi chú tạm: dòng\nthứ hai"] {
            let response = propose_scratchpad(request, Language::Vi, None).unwrap();
            assert!(matches!(response.disposition, Disposition::Clarification));
            assert!(response.steps.is_empty());
        }
        assert!(propose_scratchpad("Open Notepad: test", Language::En, None).is_none());
    }

    #[cfg(windows)]
    #[test]
    fn background_confirmation_preserves_the_native_preview_until_expiry() {
        let now = Instant::now();
        let mut book = TaskBook::default();
        let operation = Operation::Scratchpad {
            text: "Synthetic fixture note".into(),
            model_mode: None,
        };
        let preview = book.issue(operation.clone(), now).unwrap();
        assert_eq!(
            book.check_native_foreground(&preview.id, true, now, || false),
            Err("foreground_required")
        );
        assert_eq!(
            book.check_native_foreground(&preview.id, true, now, || true),
            Ok(())
        );
        assert_eq!(
            book.consume(&preview.id, true, now),
            Ok(Some(operation.clone()))
        );
        assert!(book.consume(&preview.id, true, now).is_err());

        let preview = book.issue(operation, now).unwrap();
        assert_eq!(
            book.check_native_foreground(&preview.id, false, now, || panic!(
                "decline must work in background"
            )),
            Ok(())
        );
        assert_eq!(
            book.check_native_foreground(&preview.id, true, now + APPROVAL_TTL, || panic!(
                "expired preview must not inspect foreground"
            )),
            Ok(())
        );
        assert!(book.consume(&preview.id, true, now + APPROVAL_TTL).is_err());
    }

    #[test]
    fn duration_is_bounded_and_ambiguous_requests_do_not_propose_an_effect() {
        for query in [
            "Đặt bộ đếm giờ 2 phút",
            "dat bo dem gio 2 phut",
            "Set a timer for 2 minutes",
        ] {
            assert!(matches!(timer_intent(query), Some(TimerIntent::Start(120))));
        }
        for query in [
            "set a timer for -2 minutes",
            "set a timer for 1.5 minutes",
            "hen gio 25 gio",
            "set a timer for 2 minutes and open chrome",
            "set a timer",
        ] {
            assert!(matches!(timer_intent(query), Some(TimerIntent::Clarify)));
        }
        assert!(timer_intent("Do not set a timer for 5 seconds").is_none());
    }

    #[test]
    fn approval_is_single_use_and_only_the_latest_plan_can_run() {
        let now = Instant::now();
        let mut book = TaskBook::default();
        let superseded = book.issue(Operation::Start { seconds: 5 }, now).unwrap();
        let current = book.issue(Operation::Start { seconds: 10 }, now).unwrap();
        assert!(book.confirm(&superseded.id, true, now).is_err());
        let Ok(TaskReceipt::Started { timer }) = book.confirm(&current.id, true, now) else {
            panic!("timer should start");
        };
        assert_eq!(timer.remaining_ms, 10_000);
        assert!(book.confirm(&current.id, true, now).is_err());
        assert!(book.issue(Operation::Start { seconds: 5 }, now).is_err());
        let cancel = book
            .issue(Operation::Cancel { timer_id: timer.id }, now)
            .unwrap();
        assert!(matches!(
            book.confirm(&cancel.id, true, now),
            Ok(TaskReceipt::Cancelled)
        ));
        assert!(book.timer.is_none());
    }

    #[test]
    fn declined_expired_and_changed_approvals_leave_the_timer_untouched() {
        let now = Instant::now();
        let mut book = TaskBook::default();
        let first = book.issue(Operation::Start { seconds: 1 }, now).unwrap();
        assert!(matches!(
            book.confirm(&first.id, false, now),
            Ok(TaskReceipt::Declined)
        ));
        assert!(book.timer.is_none());
        let expires = book.issue(Operation::Start { seconds: 1 }, now).unwrap();
        assert!(book.confirm(&expires.id, true, now + APPROVAL_TTL).is_err());
        let start = book.issue(Operation::Start { seconds: 1 }, now).unwrap();
        let Ok(TaskReceipt::Started { timer }) = book.confirm(&start.id, true, now) else {
            panic!("timer should start");
        };
        let cancel = book
            .issue(Operation::Cancel { timer_id: timer.id }, now)
            .unwrap();
        let later = now + Duration::from_secs(1);
        assert!(book.confirm(&cancel.id, true, later).is_err());
        assert!(book.timer.as_ref().unwrap().snapshot(later).elapsed);
    }
}
