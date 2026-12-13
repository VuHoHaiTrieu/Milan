use serde::Serialize;
use std::{
    collections::VecDeque,
    sync::Mutex,
    time::{Duration, Instant},
};

const LIFETIME: Duration = Duration::from_secs(120);
const MAX_PENDING: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LocalChange {
    ThemeDark,
    ThemeLight,
    ThemeSystem,
    LanguageVi,
    LanguageEn,
    PauseMonitoring,
    ResumeMonitoring,
}

impl LocalChange {
    pub fn target(self) -> &'static str {
        match self {
            Self::ThemeDark | Self::ThemeLight | Self::ThemeSystem => "appearance",
            Self::LanguageVi | Self::LanguageEn => "language",
            Self::PauseMonitoring | Self::ResumeMonitoring => "monitoring",
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalPreview {
    id: String,
    pub change: LocalChange,
    expires_in_seconds: u64,
}

struct Pending {
    preview: LocalPreview,
    window: String,
    expires: Instant,
}

#[derive(Default)]
struct ApprovalBook {
    sequence: u64,
    pending: VecDeque<Pending>,
}

impl ApprovalBook {
    fn issue(&mut self, window: &str, change: LocalChange, now: Instant) -> Option<LocalPreview> {
        self.pending.retain(|entry| {
            now < entry.expires
                && !(entry.window == window && entry.preview.change.target() == change.target())
        });
        if self.pending.len() == MAX_PENDING {
            return None;
        }
        self.sequence = self.sequence.checked_add(1)?;
        let preview = LocalPreview {
            id: format!("milan-local-{}", self.sequence),
            change,
            expires_in_seconds: LIFETIME.as_secs(),
        };
        self.pending.push_back(Pending {
            preview: preview.clone(),
            window: window.into(),
            expires: now + LIFETIME,
        });
        Some(preview)
    }

    fn consume(&mut self, window: &str, id: &str, now: Instant) -> Option<LocalChange> {
        self.pending.retain(|entry| now < entry.expires);
        let index = self
            .pending
            .iter()
            .position(|entry| entry.window == window && entry.preview.id == id)?;
        Some(self.pending.remove(index)?.preview.change)
    }
}

fn approvals() -> &'static Mutex<ApprovalBook> {
    static BOOK: std::sync::OnceLock<Mutex<ApprovalBook>> = std::sync::OnceLock::new();
    BOOK.get_or_init(|| Mutex::new(ApprovalBook::default()))
}

pub fn preview(window: &str, change: LocalChange) -> Option<LocalPreview> {
    approvals()
        .lock()
        .ok()?
        .issue(window, change, Instant::now())
}

pub fn approve(window: &str, id: &str) -> Option<LocalChange> {
    if id.len() > 32 || !id.starts_with("milan-local-") {
        return None;
    }
    approvals().lock().ok()?.consume(window, id, Instant::now())
}

pub fn clear_window(window: &str) -> Result<(), &'static str> {
    approvals()
        .lock()
        .map_err(|_| "approval_unavailable")?
        .pending
        .retain(|entry| entry.window != window);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approval_is_bound_to_window_and_exact_change_and_cannot_be_replayed() {
        let mut book = ApprovalBook::default();
        let now = Instant::now();
        let preview = book.issue("main", LocalChange::ThemeDark, now).unwrap();
        assert_eq!(book.consume("another-window", &preview.id, now), None);
        assert_eq!(
            book.consume("main", &preview.id, now),
            Some(LocalChange::ThemeDark)
        );
        assert_eq!(book.consume("main", &preview.id, now), None);
    }

    #[test]
    fn expiration_releases_quota_and_invalidates_the_plan() {
        let mut book = ApprovalBook::default();
        let now = Instant::now();
        let preview = book
            .issue("main", LocalChange::PauseMonitoring, now)
            .unwrap();
        for _ in 1..MAX_PENDING {
            let window = format!("fixture-{}", book.sequence);
            assert!(book.issue(&window, LocalChange::ThemeLight, now).is_some());
        }
        assert!(book.issue("main", LocalChange::ThemeLight, now).is_none());
        let expired = now + LIFETIME;
        assert_eq!(book.consume("main", &preview.id, expired), None);
        assert!(
            book.issue("main", LocalChange::ThemeLight, expired)
                .is_some()
        );
    }

    #[test]
    fn newer_plan_for_same_setting_supersedes_old_approval() {
        let mut book = ApprovalBook::default();
        let now = Instant::now();
        let old = book.issue("main", LocalChange::ThemeDark, now).unwrap();
        let fresh = book.issue("main", LocalChange::ThemeLight, now).unwrap();
        assert_eq!(book.consume("main", &old.id, now), None);
        assert_eq!(
            book.consume("main", &fresh.id, now),
            Some(LocalChange::ThemeLight)
        );
    }
}
