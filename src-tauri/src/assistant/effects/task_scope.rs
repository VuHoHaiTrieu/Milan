//! Opt-in security-gate runner. Only test-owned resources can reach this pilot.
//! There is no production command or permission that creates a scope.
use std::{
    cell::Cell,
    path::Path,
    process::Child,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows::{
    Win32::{Foundation::HWND, UI::WindowsAndMessaging::GetWindowThreadProcessId},
    core::BSTR,
};

use super::Failure;
use crate::{
    application_identity::PinnedExecutable,
    assistant::{report_file, tasks::valid_scratchpad_text},
    desktop_com::Apartment,
    desktop_uia::{self, ControlTree},
    scan_windows::{self, PinnedPath},
};

const TTL: Duration = Duration::from_secs(120);
const STEPS: u8 = 8;
const MAX_FILE_BYTES: usize = 1024 * 1024;

struct Scope<'a> {
    child: &'a Child,
    binary: PinnedExecutable,
    window: HWND,
    thread: u32,
    directory: PinnedPath,
    expires: Instant,
    stopped: &'a AtomicBool,
    revoked: Cell<bool>,
    remaining: u8,
    file_attempted: bool,
}

fn owner(window: HWND) -> (u32, u32) {
    let mut pid = 0;
    let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    (thread, pid)
}

impl<'a> Scope<'a> {
    fn approved_fixture(
        child: &'a Child,
        window: HWND,
        directory: &Path,
        stopped: &'a AtomicBool,
    ) -> Result<Self, Failure> {
        let own =
            std::env::current_exe().map_err(|_| Failure::NotApplied("identity_unavailable"))?;
        let binary =
            PinnedExecutable::open(&own).ok_or(Failure::NotApplied("identity_unavailable"))?;
        let (thread, pid) = owner(window);
        if thread == 0 || pid != child.id() || !binary.matches_process(child) {
            return Err(Failure::NotApplied("wrong_target"));
        }
        Ok(Self {
            child,
            binary,
            window,
            thread,
            stopped,
            revoked: Cell::new(false),
            directory: scan_windows::pin(directory)
                .map_err(|_| Failure::NotApplied("workspace_unavailable"))?,
            expires: Instant::now() + TTL,
            remaining: STEPS,
            file_attempted: false,
        })
    }

    fn check(&self) -> Result<(), Failure> {
        if self.revoked.get() || self.stopped.load(Ordering::Acquire) {
            self.revoked.set(true);
            return Err(Failure::NotApplied("stopped"));
        }
        if Instant::now() >= self.expires {
            return Err(Failure::NotApplied("expired"));
        }
        if owner(self.window) != (self.thread, self.child.id())
            || !self.binary.matches_process(self.child)
        {
            return Err(Failure::NotApplied("target_changed"));
        }
        Ok(())
    }

    fn charge(&mut self) -> Result<(), Failure> {
        self.check()?;
        self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or(Failure::NotApplied("step_limit"))?;
        Ok(())
    }

    fn edit(&mut self, expected: &str, new: &str) -> Result<&'static str, Failure> {
        self.charge()?;
        if !valid_scratchpad_text(new) {
            return Err(Failure::NotApplied("invalid_text"));
        }
        let fail = Failure::NotApplied;
        let _com = Apartment::enter().map_err(|_| fail("automation_unavailable"))?;
        let client = desktop_uia::automation().map_err(fail)?;
        let pid = self.child.id();
        let tree = ControlTree::attach(&client, self.window, pid).map_err(fail)?;
        let input = tree
            .single_direct_native_edit(|| self.check().map_err(Failure::code))
            .map_err(fail)?;
        let edit =
            unsafe { input.CurrentNativeWindowHandle() }.map_err(|_| fail("control_changed"))?;
        let value = desktop_uia::editable_value(&input, pid).map_err(fail)?;
        if !unsafe { value.CurrentValue() }.is_ok_and(|text| text == expected)
            || !desktop_uia::native_text_matches(self.window, edit, pid, expected)
        {
            return Err(fail("precondition_changed"));
        }
        self.check()?;
        // Consumption is immediate. Restore remaining steps only after independent evidence.
        let approved_remaining = std::mem::take(&mut self.remaining);
        unsafe { value.SetValue(&BSTR::from(new)) }
            .map_err(|_| Failure::Unverified("write_uncertain"))?;
        if !unsafe { value.CurrentValue() }.is_ok_and(|text| text == new)
            || !desktop_uia::native_text_matches(self.window, edit, pid, new)
        {
            return Err(Failure::Unverified("readback_failed"));
        }
        self.remaining = approved_remaining;
        Ok("text_verified")
    }

    fn create_text(
        &mut self,
        folder: &Path,
        name: &str,
        contents: &[u8],
    ) -> Result<report_file::SavedReport, Failure> {
        self.charge()?;
        if self.file_attempted || contents.is_empty() || contents.len() > MAX_FILE_BYTES {
            return Err(Failure::NotApplied("file_limit"));
        }
        if !name.ends_with(".txt")
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return Err(Failure::NotApplied("invalid_leaf"));
        }
        let folder =
            scan_windows::pin(folder).map_err(|_| Failure::NotApplied("workspace_unavailable"))?;
        if folder.identity != self.directory.identity || folder.path != self.directory.path {
            return Err(Failure::NotApplied("wrong_workspace"));
        }
        self.file_attempted = true;
        let mut dispatched = false;
        let receipt =
            report_file::write_checked_file(&folder.path.join(name), "txt", contents, || {
                self.check().map_err(Failure::code)?;
                dispatched = true;
                Ok(())
            });
        match receipt {
            Err(code) if dispatched && code != "report_already_exists" => {
                self.remaining = 0;
                Err(Failure::Unverified(code))
            }
            Err(code) => Err(Failure::NotApplied(code)),
            Ok(verified) => Ok(verified),
        }
    }
}

#[test]
#[ignore = "security gate using Windows-owned child windows and temporary directories"]
fn task_scope_rejects_stale_revoked_and_outside_effects_and_verifies_receipts() {
    use crate::{desktop_uia::tests::spawn_fixture, fixture_verification::Fixture};
    let (owned, window, edit) = spawn_fixture("input");
    let (unrelated, other_window, other_edit) = spawn_fixture("input");
    let folder = Fixture::new();
    let outside = Fixture::new();
    let stop = AtomicBool::new(false);
    assert!(matches!(
        Scope::approved_fixture(&owned.0, other_window, folder.root(), &stop),
        Err(Failure::NotApplied("wrong_target"))
    ));
    let mut task = Scope::approved_fixture(&owned.0, window, folder.root(), &stop).unwrap();
    let destination = folder.slot("draft.txt");
    assert!(matches!(
        task.create_text(outside.root(), "outside.txt", b"x"),
        Err(Failure::NotApplied("wrong_workspace"))
    ));
    assert!(matches!(
        task.create_text(folder.root(), "../outside.txt", b"x"),
        Err(Failure::NotApplied("invalid_leaf"))
    ));
    assert!(matches!(
        task.create_text(folder.root(), "draft.txt", &vec![0; MAX_FILE_BYTES + 1]),
        Err(Failure::NotApplied("file_limit"))
    ));
    assert_eq!(
        task.edit("nonexistent", "new"),
        Err(Failure::NotApplied("precondition_changed"))
    );
    assert_eq!(task.edit("", "Milan task scope"), Ok("text_verified"));
    assert!(desktop_uia::native_text_matches(
        window,
        edit,
        owned.0.id(),
        "Milan task scope"
    ));
    assert!(desktop_uia::native_text_matches(
        other_window,
        other_edit,
        unrelated.0.id(),
        ""
    ));
    let receipt = task
        .create_text(folder.root(), "draft.txt", b"Milan task scope")
        .unwrap();
    let receipt = serde_json::to_value(receipt).unwrap();
    assert_eq!(receipt["bytes"], 16);
    assert_eq!(
        receipt["sha256"],
        "bec973347137101386da7754827cd9e379e5d28ee45ddf72549fd3b0fe09ffe0"
    );
    assert_eq!(std::fs::read(destination).unwrap(), b"Milan task scope");
    assert!(matches!(
        task.create_text(folder.root(), "second.txt", b"x"),
        Err(Failure::NotApplied("file_limit"))
    ));
    stop.store(true, Ordering::Release);
    assert_eq!(
        task.edit("Milan task scope", "blocked"),
        Err(Failure::NotApplied("stopped"))
    );
    stop.store(false, Ordering::Release);
    assert_eq!(
        task.edit("Milan task scope", "blocked"),
        Err(Failure::NotApplied("stopped"))
    );
    let mut limits = Scope::approved_fixture(&owned.0, window, folder.root(), &stop).unwrap();
    limits.remaining = 0;
    assert_eq!(
        limits.edit("Milan task scope", "blocked"),
        Err(Failure::NotApplied("step_limit"))
    );
    limits.expires = Instant::now();
    assert_eq!(
        limits.edit("Milan task scope", "blocked"),
        Err(Failure::NotApplied("expired"))
    );

    let existing = folder.file("existing.txt", b"unchanged");
    let mut fresh = Scope::approved_fixture(&owned.0, window, folder.root(), &stop).unwrap();
    assert!(matches!(
        fresh.create_text(folder.root(), "existing.txt", b"overwrite"),
        Err(Failure::NotApplied("report_already_exists"))
    ));
    assert_eq!(std::fs::read(existing).unwrap(), b"unchanged");

    // A new leaf must never write through an existing alias into another directory.
    let destination = outside.file("must-stay.txt", b"untouched");
    let alias = folder.slot("alias.txt");
    std::fs::hard_link(&destination, &alias).unwrap();
    let mut aliases = Scope::approved_fixture(&owned.0, window, folder.root(), &stop).unwrap();
    assert!(matches!(
        aliases.create_text(folder.root(), "alias.txt", b"blocked"),
        Err(Failure::NotApplied("report_already_exists"))
    ));
    assert_eq!(std::fs::read(destination).unwrap(), b"untouched");
}
