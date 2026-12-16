mod window;

use serde::Serialize;
use std::{
    process::{Child, Command},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::HWND,
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize,
        },
        UI::{
            Accessibility::*,
            WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId},
        },
    },
    core::{BSTR, Interface},
};

use crate::assistant::tasks::SCRATCHPAD_TEXT_LIMIT as MAX_TEXT;
const FLAG: &str = "--milan-scratchpad";
const TASK_BUDGET: Duration = Duration::from_secs(7);
static SCRATCHPAD: Mutex<Option<Child>> = Mutex::new(None);

pub fn run_if_requested() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(FLAG.as_ref()) || args.next().is_some() {
        return false;
    }
    if let Err(error) = window::run() {
        eprintln!("Scratchpad startup failed ({})", error.code());
    }
    true
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Ready,
    WindowOpened,
    TextVerified,
    Applied,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub stage: Stage,
    pub error: Option<&'static str>,
}

struct Apartment;

impl Apartment {
    fn connect() -> Result<Self, &'static str> {
        // UI Automation clients use an MTA on a worker, away from the window's message pump.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
            .ok()
            .map(|()| Self)
            .map_err(|_| "automation_unavailable")
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

fn foreground_of(pid: u32) -> Option<HWND> {
    let window = unsafe { GetForegroundWindow() };
    let mut actual = 0;
    (unsafe { GetWindowThreadProcessId(window, Some(&mut actual)) } != 0 && actual == pid)
        .then_some(window)
}

fn is_scratchpad(window: HWND) -> bool {
    let mut class = [0u16; 32];
    let length = unsafe { GetClassNameW(window, &mut class) };
    length > 0 && String::from_utf16_lossy(&class[..length as usize]) == "MilanScratchpad"
}

fn guard(
    target: HWND,
    pid: u32,
    stopped: &AtomicBool,
    deadline: Instant,
) -> Result<(), &'static str> {
    if stopped.load(Ordering::Acquire) {
        return Err("stopped");
    }
    if Instant::now() >= deadline {
        return Err("timed_out");
    }
    if foreground_of(pid) != Some(target) {
        return Err("target_changed");
    }
    Ok(())
}

fn control(
    automation: &IUIAutomation,
    parent: &IUIAutomationElement,
    pid: u32,
    identity: &str,
    kind: UIA_CONTROLTYPE_ID,
) -> Result<IUIAutomationElement, &'static str> {
    // Search only direct controls in this authorized window, with a fixed element budget.
    unsafe {
        let walker = automation
            .ControlViewWalker()
            .map_err(|_| "control_unavailable")?;
        let mut next = walker.GetFirstChildElement(parent);
        for _ in 0..12 {
            let element = next.map_err(|_| "control_unavailable")?;
            if element.CurrentAutomationId().is_ok_and(|id| id == identity) {
                if element.CurrentProcessId().ok() != Some(pid as i32)
                    || element.CurrentControlType().ok() != Some(kind)
                    || !element
                        .CurrentIsEnabled()
                        .is_ok_and(|enabled| enabled.as_bool())
                    || !element
                        .CurrentIsPassword()
                        .is_ok_and(|password| !password.as_bool())
                {
                    return Err("control_changed");
                }
                return Ok(element);
            }
            next = walker.GetNextSiblingElement(&element);
        }
    }
    Err("control_unavailable")
}

fn automate(
    target: HWND,
    pid: u32,
    text: &str,
    stopped: &AtomicBool,
    deadline: Instant,
    stage: &mut Stage,
) -> Result<(), &'static str> {
    let _apartment = Apartment::connect()?;
    unsafe {
        let automation: IUIAutomation =
            CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)
                .map_err(|_| "automation_unavailable")?;
        let limits: IUIAutomation2 = automation.cast().map_err(|_| "automation_unavailable")?;
        limits
            .SetConnectionTimeout(700)
            .map_err(|_| "automation_unavailable")?;
        limits
            .SetTransactionTimeout(700)
            .map_err(|_| "automation_unavailable")?;
        guard(target, pid, stopped, deadline)?;
        let root = automation
            .ElementFromHandle(target)
            .map_err(|_| "target_changed")?;
        if root.CurrentProcessId().ok() != Some(pid as i32) {
            return Err("target_changed");
        }
        let entry = || {
            control(
                &automation,
                &root,
                pid,
                window::INPUT_ID,
                UIA_EditControlTypeId,
            )
        };
        let result = || {
            control(
                &automation,
                &root,
                pid,
                window::OUTPUT_ID,
                UIA_EditControlTypeId,
            )
        };
        let button = || {
            control(
                &automation,
                &root,
                pid,
                window::APPLY_ID,
                UIA_ButtonControlTypeId,
            )
        };
        let input = entry()?;
        let value: IUIAutomationValuePattern = input
            .GetCurrentPatternAs(UIA_ValuePatternId)
            .map_err(|_| "control_unavailable")?;
        if !value.CurrentValue().is_ok_and(|value| value.is_empty()) {
            return Err("control_changed");
        }
        guard(target, pid, stopped, deadline)?;
        // Revalidation precedes a single semantic write. Uncertain results are never retried.
        *stage = Stage::WindowOpened;
        value
            .SetValue(&BSTR::from(text))
            .map_err(|_| "effect_unverified")?;
        guard(target, pid, stopped, deadline)?;
        if !automation
            .CompareElements(&input, &entry()?)
            .is_ok_and(|same| same.as_bool())
            || !value.CurrentValue().is_ok_and(|actual| actual == text)
        {
            return Err("effect_unverified");
        }
        *stage = Stage::TextVerified;
        let output: IUIAutomationValuePattern = result()?
            .GetCurrentPatternAs(UIA_ValuePatternId)
            .map_err(|_| "control_unavailable")?;
        if !output.CurrentValue().is_ok_and(|value| value.is_empty()) {
            return Err("control_changed");
        }
        let apply: IUIAutomationInvokePattern = button()?
            .GetCurrentPatternAs(UIA_InvokePatternId)
            .map_err(|_| "control_unavailable")?;
        guard(target, pid, stopped, deadline)?;
        apply.Invoke().map_err(|_| "effect_unverified")?;
        // Invoke is asynchronous for some providers. Observe only, within the same task budget.
        loop {
            guard(target, pid, stopped, deadline)?;
            match output.CurrentValue() {
                Ok(actual) if actual == text => break,
                Ok(actual) if actual.is_empty() => std::thread::sleep(Duration::from_millis(35)),
                _ => return Err("effect_unverified"),
            }
        }
        *stage = Stage::Applied;
        Ok(())
    }
}

pub(crate) fn execute(owner: usize, text: &str, stopped: &AtomicBool) -> Outcome {
    let mut stage = Stage::Ready;
    let mut execute = || {
        let deadline = Instant::now() + TASK_BUDGET;
        let mut slot = SCRATCHPAD.try_lock().map_err(|_| "task_busy")?;
        if let Some(child) = slot.as_mut()
            && child.try_wait().map_err(|_| "task_unavailable")?.is_none()
        {
            return Err("scratchpad_open");
        }
        let owner = HWND(owner as *mut _);
        guard(owner, std::process::id(), stopped, deadline)?;
        let executable = std::env::current_exe().map_err(|_| "launch_failed")?;
        let directory = executable.parent().ok_or("launch_failed")?;
        let directory = crate::scan_windows::pin(directory).map_err(|_| "launch_failed")?;
        let executable = directory
            .path
            .join(executable.file_name().ok_or("launch_failed")?);
        let _image =
            crate::scan_windows::open_metadata(&executable).map_err(|_| "launch_failed")?;
        guard(owner, std::process::id(), stopped, deadline)?;
        let child = Command::new(executable)
            .arg(FLAG)
            .spawn()
            .map_err(|_| "launch_failed")?;
        let pid = child.id();
        *slot = Some(child);
        stage = Stage::WindowOpened;
        let target = loop {
            if stopped.load(Ordering::Acquire) {
                return Err("stopped");
            }
            if Instant::now() >= deadline {
                return Err("target_unavailable");
            }
            if let Some(target) = foreground_of(pid).filter(|&target| is_scratchpad(target)) {
                break target;
            }
            if foreground_of(std::process::id()) != Some(owner) {
                return Err("target_changed");
            }
            std::thread::sleep(Duration::from_millis(35));
        };
        automate(target, pid, text, stopped, deadline, &mut stage)
    };
    let error = execute().err();
    Outcome { stage, error }
}
