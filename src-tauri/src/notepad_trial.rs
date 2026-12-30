use std::{
    process::{Child, Command},
    sync::{Mutex, atomic::AtomicBool},
    time::{Duration, Instant},
};

use serde::Serialize;
use windows::{
    Win32::{Foundation::HWND, UI::Accessibility::UIA_EditControlTypeId},
    core::BSTR,
};

use crate::{
    application_identity::{ImageSnapshot, PinnedExecutable},
    assistant::agent::{
        ModelMode,
        computer::{Observation, Planner, Trace},
    },
    desktop_com::Apartment,
    desktop_uia::{
        ControlIdentity, ControlSelector, ControlTree, automation, editable_value, foreground_of,
        guard, has_class, last_input_tick, native_text_matches,
    },
    scratchpad::{Outcome, Stage},
};

pub(crate) const TEXT: &str = "Milan V11 acceptance";
// Catalog-signed Microsoft Windows image measured on the specifically approved host.
// An OS update or a Store redirection needs a fresh verified profile.
const CLASSIC_DIGEST: [u8; 32] = [
    0x46, 0x8f, 0xfe, 0x12, 0x9c, 0x39, 0x5a, 0xbf, 0x6b, 0x21, 0xa0, 0x9e, 0xfd, 0xf2, 0x61, 0x91,
    0x0a, 0x95, 0xfb, 0x98, 0xaa, 0x98, 0x2e, 0xad, 0x73, 0xca, 0xa7, 0xb2, 0xb6, 0x84, 0x57, 0x7e,
];
const BUDGET: Duration = Duration::from_secs(8);
static ACTIVE_WINDOW: Mutex<Option<Child>> = Mutex::new(None);

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct NotepadTrial {
    path: String,
    text: &'static str,
    #[serde(skip)]
    image: ImageSnapshot,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct DraftTarget {
    path: String,
    #[serde(skip)]
    image: ImageSnapshot,
}

impl DraftTarget {
    pub(crate) fn prepare() -> Result<Self, &'static str> {
        let (_, image) = verified_executable()?;
        Ok(Self {
            path: image.path.display().to_string(),
            image,
        })
    }

    pub(crate) fn write(&self, owner: usize, text: &str, stopped: &AtomicBool) -> (Outcome, Trace) {
        write_new_document(owner, &self.image, text, None, stopped)
    }
}

fn verified_executable() -> Result<(PinnedExecutable, ImageSnapshot), &'static str> {
    let executable = PinnedExecutable::system_notepad().ok_or("notepad_unavailable")?;
    let image = executable
        .snapshot(4 * 1024 * 1024)
        .ok_or("notepad_unverified")?;
    // The existing host pilot covers one exact image. Discovery of another
    // Microsoft-signed image never extends this grant.
    if image.digest != CLASSIC_DIGEST
        || !executable
            .signature()
            .is_some_and(|signature| signature.microsoft_windows)
    {
        return Err("notepad_unverified");
    }
    Ok((executable, image))
}

pub(crate) fn prepare() -> Result<NotepadTrial, &'static str> {
    let (_, image) = verified_executable()?;
    Ok(NotepadTrial {
        path: image.path.display().to_string(),
        text: TEXT,
        image,
    })
}

pub(crate) fn execute(
    owner: usize,
    trial: &NotepadTrial,
    mode: Option<ModelMode>,
    stopped: &AtomicBool,
) -> (Outcome, Trace) {
    write_new_document(owner, &trial.image, trial.text, mode, stopped)
}

fn write_new_document(
    owner: usize,
    expected_image: &ImageSnapshot,
    text: &str,
    mode: Option<ModelMode>,
    stopped: &AtomicBool,
) -> (Outcome, Trace) {
    let deadline = Instant::now()
        + if mode.is_some() {
            Duration::from_secs(43)
        } else {
            BUDGET
        };
    let initial_input = last_input_tick();
    let mut planner = Planner::new(mode, stopped, deadline);
    let mut stage = Stage::Ready;
    let mut run = || {
        let origin = HWND(owner as *mut _);
        guard(origin, std::process::id(), stopped, deadline)?;
        let initial_input = initial_input.ok_or("input_unavailable")?;
        let (executable, image) = verified_executable()?;
        if &image != expected_image {
            return Err("target_changed");
        }
        let mut slot = ACTIVE_WINDOW.try_lock().map_err(|_| "task_busy")?;
        if let Some(child) = slot.as_mut()
            && child.try_wait().map_err(|_| "task_unavailable")?.is_none()
        {
            return Err("notepad_trial_already_open");
        }
        guard(origin, std::process::id(), stopped, deadline)?;
        if last_input_tick() != Some(initial_input) {
            return Err("user_interrupted");
        }
        let child = Command::new(&image.path)
            .current_dir(image.path.parent().ok_or("notepad_unavailable")?)
            .spawn()
            .map_err(|_| "launch_failed")?;
        *slot = Some(child);
        stage = Stage::WindowOpened;
        let child = slot.as_ref().ok_or("launch_failed")?;
        let pid = child.id();
        let target = loop {
            if last_input_tick() != Some(initial_input) {
                return Err("user_interrupted");
            }
            if let Some(target) = foreground_of(pid).filter(|&target| has_class(target, "Notepad"))
            {
                guard(target, pid, stopped, deadline)?;
                break target;
            }
            guard(origin, std::process::id(), stopped, deadline)?;
            std::thread::sleep(Duration::from_millis(35));
        };
        if !executable.matches_process(child) {
            return Err("target_changed");
        }
        let _apartment = Apartment::enter().map_err(|_| "automation_unavailable")?;
        let client = automation()?;
        let check = || {
            guard(target, pid, stopped, deadline)?;
            if last_input_tick() != Some(initial_input) {
                return Err("user_interrupted");
            }
            Ok(())
        };
        check()?;
        let tree = ControlTree::attach(&client, target, pid)?;
        // The verified classic profile has one native Edit directly under the window.
        let editor = || {
            tree.find(
                ControlSelector {
                    kind: UIA_EditControlTypeId,
                    identity: ControlIdentity::ClassName("Edit"),
                },
                1,
                20,
                check,
            )
        };
        unsafe {
            let input = editor()?;
            let value = editable_value(&input, pid)?;
            let native = input
                .CurrentNativeWindowHandle()
                .map_err(|_| "control_changed")?;
            if !value
                .CurrentValue()
                .is_ok_and(|contents| contents.is_empty())
                || !native_text_matches(target, native, pid, "")
            {
                return Err("document_not_empty");
            }
            guard(target, pid, stopped, deadline)?;
            planner.choose(Observation::NotepadBlank, stopped, deadline)?;
            let current = editor()?;
            if !tree.same(&input, &current) {
                return Err("control_changed");
            }
            let value = editable_value(&current, pid)?;
            if current.CurrentNativeWindowHandle().ok() != Some(native)
                || !value
                    .CurrentValue()
                    .is_ok_and(|contents| contents.is_empty())
                || !native_text_matches(target, native, pid, "")
            {
                return Err("document_not_empty");
            }
            guard(target, pid, stopped, deadline)?;
            if last_input_tick() != Some(initial_input) {
                return Err("user_interrupted");
            }
            // One write to the empty document, with no implicit retries or file operations.
            stage = Stage::TextDispatched;
            value
                .SetValue(&BSTR::from(text))
                .map_err(|_| "effect_unverified")?;
            guard(target, pid, stopped, deadline)?;
            let checked = editor().map_err(|_| "effect_unverified")?;
            if !tree.same(&current, &checked)
                || checked.CurrentNativeWindowHandle().ok() != Some(native)
                || !editable_value(&checked, pid)
                    .map_err(|_| "effect_unverified")?
                    .CurrentValue()
                    .is_ok_and(|contents| contents == text)
                || !native_text_matches(target, native, pid, text)
            {
                return Err("effect_unverified");
            }
            check()?;
        }
        stage = Stage::TextVerified;
        Ok(())
    };
    let error = run().err();
    (Outcome { stage, error }, planner.trace)
}
