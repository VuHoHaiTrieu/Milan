use super::{LaunchOutcome, LaunchStage, observe_launch, require_foreground};
use crate::scan_windows::{self, Identity, PinnedPath};
use serde::Serialize;
use std::{fs::File, path::Path, process::Command, sync::atomic::AtomicBool, time::Duration};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND},
        System::{
            SystemInformation::GetWindowsDirectoryW,
            Threading::{
                OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
                QueryFullProcessImageNameW,
            },
        },
        UI::WindowsAndMessaging::{
            GetForegroundWindow, GetShellWindow, GetWindowThreadProcessId, IsWindowVisible,
        },
    },
    core::PWSTR,
};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Plan {
    pub(super) executable: String,
    #[serde(skip)]
    file: Identity,
    #[serde(skip)]
    directory: Identity,
}

impl Plan {
    pub(super) fn prepare() -> Option<Self> {
        prepare_pinned().map(|(plan, _, _)| plan)
    }

    pub(super) fn execute(&self, origin: usize, stopped: &AtomicBool) -> LaunchOutcome {
        observe_launch(
            false,
            stopped,
            Duration::from_secs(6),
            || {
                let (current, directory, _image) =
                    prepare_pinned().ok_or(LaunchStage::TargetChanged)?;
                if current != *self {
                    return Err(LaunchStage::TargetChanged);
                }
                require_foreground(origin, stopped)?;
                Command::new(directory.path.join("explorer.exe"))
                    .current_dir(&directory.path)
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
        if !matches_image(process, &self.executable) {
            return None;
        }
        let path = Path::new(&self.executable);
        let directory = scan_windows::pin(path.parent()?).ok()?;
        let file = scan_windows::open_metadata(path).ok()?;
        (directory.identity == self.directory
            && scan_windows::identity(&file).ok()? == self.file
            && unsafe { GetForegroundWindow() } == window
            && window_process(window) == Some(process))
        .then_some(process)
    }
}

fn prepare_pinned() -> Option<(Plan, PinnedPath, File)> {
    let mut path = [0u16; 1024];
    let length = unsafe { GetWindowsDirectoryW(Some(&mut path)) } as usize;
    if length == 0 || length >= path.len() {
        return None;
    }
    let windows = String::from_utf16(&path[..length]).ok()?;
    let windows = Path::new(&windows);
    let directory = scan_windows::pin(windows).ok()?;
    let executable = windows.join("explorer.exe").to_str()?.to_owned();
    let file = scan_windows::open_metadata(&directory.path.join("explorer.exe")).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    // The OS-designated desktop shell must be running this Windows image.
    // This probe does not enumerate or read the contents of user windows.
    let shell = window_process(unsafe { GetShellWindow() })?;
    if !matches_image(shell, &executable) {
        return None;
    }
    let plan = Plan {
        executable,
        file: scan_windows::identity(&file).ok()?,
        directory: directory.identity,
    };
    Some((plan, directory, file))
}

fn window_process(window: HWND) -> Option<u32> {
    if window.0.is_null() {
        return None;
    }
    let mut pid = 0;
    (unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) } != 0 && pid != 0).then_some(pid)
}

fn matches_image(pid: u32, expected: &str) -> bool {
    let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
    else {
        return false;
    };
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    let result = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        )
    };
    let _ = unsafe { CloseHandle(process) };
    result.is_ok()
        && path
            .get(..length as usize)
            .and_then(|value| String::from_utf16(value).ok())
            .is_some_and(|value| value.eq_ignore_ascii_case(expected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explorer_observer_does_not_confuse_the_milan_test_image_with_explorer() {
        let current = std::env::current_exe().unwrap();
        assert!(matches_image(std::process::id(), current.to_str().unwrap()));
        assert!(!matches_image(std::process::id(), "explorer.exe"));
        assert_eq!(window_process(HWND::default()), None);
    }
}
