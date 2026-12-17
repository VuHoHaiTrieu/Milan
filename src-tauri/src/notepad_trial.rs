use std::{
    fs::File,
    io::Read,
    os::windows::io::AsRawHandle,
    path::PathBuf,
    process::{Child, Command},
    sync::{Mutex, atomic::AtomicBool},
    time::{Duration, Instant},
};

use serde::Serialize;
use sha2::{Digest, Sha256};
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND},
        System::{
            SystemInformation::GetSystemDirectoryW,
            Threading::{PROCESS_NAME_WIN32, QueryFullProcessImageNameW},
        },
        UI::Accessibility::{IUIAutomation, IUIAutomationElement, UIA_EditControlTypeId},
    },
    core::{BSTR, PWSTR},
};

use crate::{
    assistant::agent::{
        ModelMode,
        computer::{Observation, Planner, Trace},
    },
    desktop_com::Apartment,
    desktop_uia::{automation, editable_value, foreground_of, guard, has_class, last_input_tick},
    scan_windows::{self, Identity, PinnedPath},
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
    file: Identity,
}

fn verified_executable() -> Result<(PathBuf, PinnedPath, File, Identity), &'static str> {
    let mut buffer = [0u16; 1024];
    let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    if length == 0 || length >= buffer.len() {
        return Err("notepad_unavailable");
    }
    let directory = String::from_utf16(&buffer[..length]).map_err(|_| "notepad_unavailable")?;
    let pin =
        scan_windows::pin(PathBuf::from(directory).as_path()).map_err(|_| "notepad_unavailable")?;
    let path = pin.path.join("notepad.exe");
    let mut file = scan_windows::open_metadata(&path).map_err(|_| "notepad_unavailable")?;
    let len = file.metadata().map_err(|_| "notepad_unavailable")?.len();
    if !(1..=4 * 1024 * 1024).contains(&len) {
        return Err("notepad_unverified");
    }
    let mut hash = Sha256::new();
    let mut block = [0; 32 * 1024];
    loop {
        let read = file.read(&mut block).map_err(|_| "notepad_unverified")?;
        if read == 0 {
            break;
        }
        hash.update(&block[..read]);
    }
    if hash.finalize().as_slice() != CLASSIC_DIGEST {
        return Err("notepad_unverified");
    }
    let identity = scan_windows::identity(&file).map_err(|_| "notepad_unverified")?;
    Ok((path, pin, file, identity))
}

pub(crate) fn prepare() -> Result<NotepadTrial, &'static str> {
    let (path, _, _, file) = verified_executable()?;
    Ok(NotepadTrial {
        path: path.display().to_string(),
        text: TEXT,
        file,
    })
}

fn matches_image(child: &Child, expected: Identity) -> bool {
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    let read = unsafe {
        QueryFullProcessImageNameW(
            HANDLE(child.as_raw_handle().cast()),
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        )
    };
    read.is_ok()
        && String::from_utf16(&path[..len as usize])
            .ok()
            .and_then(|path| scan_windows::open_metadata(PathBuf::from(path).as_path()).ok())
            .and_then(|file| scan_windows::identity(&file).ok())
            == Some(expected)
}

fn editor(
    client: &IUIAutomation,
    root: &IUIAutomationElement,
) -> Result<IUIAutomationElement, &'static str> {
    // The verified classic profile has one native Edit, directly under the document window.
    unsafe {
        let walker = client
            .ControlViewWalker()
            .map_err(|_| "control_unavailable")?;
        let mut next = walker.GetFirstChildElement(root);
        let mut editor = None;
        for _ in 0..20 {
            let element = match next {
                Ok(element) => element,
                // A successful UIA call with a null interface becomes an empty windows-rs error.
                Err(error) if error.code().is_ok() => return editor.ok_or("control_unavailable"),
                Err(_) => return Err("control_changed"),
            };
            if element
                .CurrentControlType()
                .map_err(|_| "control_changed")?
                == UIA_EditControlTypeId
                && element.CurrentClassName().map_err(|_| "control_changed")? == "Edit"
            {
                if editor.is_some() {
                    return Err("control_changed");
                }
                editor = Some(element.clone());
            }
            next = walker.GetNextSiblingElement(&element);
        }
        Err("control_changed")
    }
}

pub(crate) fn execute(
    owner: usize,
    trial: &NotepadTrial,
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
        let (path, directory, _image, file) = verified_executable()?;
        if file != trial.file || path.to_str() != Some(&trial.path) {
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
        let child = Command::new(path)
            .current_dir(&directory.path)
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
        if !matches_image(child, file) {
            return Err("target_changed");
        }
        let _apartment = Apartment::enter().map_err(|_| "automation_unavailable")?;
        let client = automation()?;
        unsafe {
            let root = client
                .ElementFromHandle(target)
                .map_err(|_| "control_unavailable")?;
            if root.CurrentProcessId().ok() != Some(pid as i32) {
                return Err("control_changed");
            }
            let input = editor(&client, &root)?;
            let value = editable_value(&input, pid)?;
            if !value
                .CurrentValue()
                .is_ok_and(|contents| contents.is_empty())
            {
                return Err("document_not_empty");
            }
            guard(target, pid, stopped, deadline)?;
            planner.choose(Observation::NotepadBlank, stopped, deadline)?;
            let current = editor(&client, &root)?;
            if !client
                .CompareElements(&input, &current)
                .is_ok_and(|same| same.as_bool())
            {
                return Err("control_changed");
            }
            let value = editable_value(&current, pid)?;
            if !value
                .CurrentValue()
                .is_ok_and(|contents| contents.is_empty())
            {
                return Err("document_not_empty");
            }
            guard(target, pid, stopped, deadline)?;
            if last_input_tick() != Some(initial_input) {
                return Err("user_interrupted");
            }
            // One write to the empty document, with no implicit retries or file operations.
            value
                .SetValue(&BSTR::from(TEXT))
                .map_err(|_| "effect_unverified")?;
            guard(target, pid, stopped, deadline)?;
            let checked = editor(&client, &root)?;
            if !client
                .CompareElements(&current, &checked)
                .is_ok_and(|same| same.as_bool())
                || !editable_value(&checked, pid)?
                    .CurrentValue()
                    .is_ok_and(|contents| contents == TEXT)
            {
                return Err("effect_unverified");
            }
        }
        stage = Stage::TextVerified;
        Ok(())
    };
    let error = run().err();
    (Outcome { stage, error }, planner.trace)
}
