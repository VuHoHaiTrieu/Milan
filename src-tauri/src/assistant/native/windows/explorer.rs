use super::{LaunchOutcome, LaunchStage, observe_launch, require_foreground};
use crate::application_identity::{ImageSnapshot, PinnedExecutable};
use serde::Serialize;
use std::{path::Path, process::Command, sync::atomic::AtomicBool, time::Duration};
use windows::Win32::{
    Foundation::HWND,
    System::SystemInformation::GetWindowsDirectoryW,
    UI::WindowsAndMessaging::{
        GetForegroundWindow, GetShellWindow, GetWindowThreadProcessId, IsWindowVisible,
    },
};

const IMAGE_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Plan {
    pub(super) executable: String,
    #[serde(skip)]
    image: ImageSnapshot,
}

impl Plan {
    pub(super) fn prepare() -> Option<Self> {
        prepare_pinned().map(|(plan, _)| plan)
    }

    pub(super) fn execute(&self, origin: usize, stopped: &AtomicBool) -> LaunchOutcome {
        observe_launch(
            false,
            stopped,
            Duration::from_secs(6),
            || {
                let (current, executable) = prepare_pinned().ok_or(LaunchStage::TargetChanged)?;
                if current != *self {
                    return Err(LaunchStage::TargetChanged);
                }
                require_foreground(origin, stopped)?;
                Command::new(&executable.path)
                    .current_dir(executable.path.parent().ok_or(LaunchStage::TargetChanged)?)
                    .spawn()
                    .map_err(|_| LaunchStage::Rejected)?;
                // Explorer can delegate to an existing shell process. Its launcher
                // PID is therefore unsuitable as evidence of a file window.
                Ok(None)
            },
            |_| self.observe_file_window(),
        )
    }

    fn observe_file_window(&self) -> Option<u32> {
        let window = unsafe { GetForegroundWindow() };
        if window.0.is_null()
            || !unsafe { IsWindowVisible(window) }.as_bool()
            || !crate::desktop_uia::has_class(window, "CabinetWClass")
        {
            return None;
        }
        let process = window_process(window)?;
        let executable = PinnedExecutable::open(&self.image.path)?;
        (executable.matches_pid(process)
            && executable.snapshot(IMAGE_LIMIT)? == self.image
            && unsafe { GetForegroundWindow() } == window
            && window_process(window) == Some(process))
        .then_some(process)
    }
}

fn prepare_pinned() -> Option<(Plan, PinnedExecutable)> {
    let mut path = [0u16; 1024];
    let length = unsafe { GetWindowsDirectoryW(Some(&mut path)) } as usize;
    if length == 0 || length >= path.len() {
        return None;
    }
    let windows = String::from_utf16(&path[..length]).ok()?;
    let path = Path::new(&windows).join("explorer.exe");
    let executable = PinnedExecutable::open(&path)?;
    // The OS-designated desktop shell must be running this Windows image.
    // This probe does not enumerate or read the contents of user windows.
    let shell = window_process(unsafe { GetShellWindow() })?;
    if !executable.matches_pid(shell) {
        return None;
    }
    let plan = Plan {
        executable: path.to_str()?.to_owned(),
        image: executable.snapshot(IMAGE_LIMIT)?,
    };
    Some((plan, executable))
}

fn window_process(window: HWND) -> Option<u32> {
    if window.0.is_null() {
        return None;
    }
    let mut pid = 0;
    (unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) } != 0 && pid != 0).then_some(pid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explorer_observer_does_not_confuse_the_milan_test_image_with_explorer() {
        let current = std::env::current_exe().unwrap();
        let current = PinnedExecutable::open(&current).unwrap();
        assert!(current.matches_pid(std::process::id()));
        // System32 Notepad is an unrelated image even when its registration is valid.
        if let Some(notepad) = PinnedExecutable::system_notepad() {
            assert!(!notepad.matches_pid(std::process::id()));
        }
        assert_eq!(window_process(HWND::default()), None);
    }
}
