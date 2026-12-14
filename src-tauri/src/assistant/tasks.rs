use super::{ActionId, ActionStep, AssistantResponse, Disposition, Language, StepStatus};
use serde::Serialize;
use std::{
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

const APPROVAL_TTL: Duration = Duration::from_secs(120);
const MAX_TIMER_SECONDS: u32 = 24 * 60 * 60;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Operation {
    Start { seconds: u32 },
    Cancel { timer_id: u64 },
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
    fn active(&self, now: Instant) -> Option<&Timer> {
        self.timer.as_ref().filter(|timer| now < timer.deadline)
    }

    fn issue(&mut self, operation: Operation, now: Instant) -> Result<TaskPreview, &'static str> {
        self.validate(operation, now)?;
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

    fn validate(&self, operation: Operation, now: Instant) -> Result<(), &'static str> {
        match operation {
            Operation::Start { seconds } if !(1..=MAX_TIMER_SECONDS).contains(&seconds) => {
                Err("invalid_timer")
            }
            Operation::Start { .. } if self.active(now).is_some() => Err("timer_running"),
            Operation::Cancel { timer_id } if self.active(now).map(|t| t.id) != Some(timer_id) => {
                Err("timer_changed")
            }
            _ => Ok(()),
        }
    }

    fn confirm(
        &mut self,
        id: &str,
        accepted: bool,
        now: Instant,
    ) -> Result<TaskReceipt, &'static str> {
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
            return Ok(TaskReceipt::Declined);
        }
        self.validate(pending.preview.operation, now)?;
        match pending.preview.operation {
            Operation::Start { seconds } => {
                let timer = Timer {
                    id: self.next,
                    deadline: now + Duration::from_secs(seconds.into()),
                };
                let snapshot = timer.snapshot(now);
                self.timer = Some(timer);
                Ok(TaskReceipt::Started { timer: snapshot })
            }
            Operation::Cancel { .. } => {
                self.timer = None;
                Ok(TaskReceipt::Cancelled)
            }
        }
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
    Ok(())
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum TaskReceipt {
    Started { timer: TimerSnapshot },
    Cancelled,
    Declined,
}

fn require_main(window: &tauri::WebviewWindow) -> Result<(), &'static str> {
    (window.label() == "main")
        .then_some(())
        .ok_or("assistant_invalid_window")
}

#[tauri::command]
pub fn confirm_milan_task(
    window: tauri::WebviewWindow,
    preview_id: String,
    accepted: bool,
) -> Result<TaskReceipt, &'static str> {
    require_main(&window)?;
    if preview_id.len() > 32 || !preview_id.starts_with("milan-task-") {
        return Err("approval_unavailable");
    }
    tasks()?.confirm(&preview_id, accepted, Instant::now())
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
            match preview.operation {
                Operation::Start { seconds } => format!(
                    "{} {seconds} {}",
                    l.text("Bắt đầu bộ đếm giờ", "Start a timer for"),
                    l.text("giây.", "seconds.")
                ),
                Operation::Cancel { timer_id } => {
                    format!("{} #{timer_id}.", l.text("Hủy bộ đếm giờ", "Cancel timer"))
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
    let (audio, foreground) = tauri::async_runtime::spawn_blocking(move || {
        #[cfg(windows)]
        let foreground = crate::desktop_perception::milan_is_foreground(&app).is_some();
        #[cfg(not(windows))]
        let foreground = false;
        (crate::audio::read(&app).is_some(), foreground)
    })
    .await
    .map_err(|_| "task_unavailable")?;
    let active = tasks()?.active(Instant::now()).is_some();
    Ok(vec![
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
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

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
