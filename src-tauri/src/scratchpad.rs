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
    Win32::{Foundation::HWND, UI::Accessibility::*},
    core::BSTR,
};

use crate::{
    assistant::{
        agent::{
            ModelMode,
            computer::{Action, Observation, Planner, Trace},
        },
        tasks::SCRATCHPAD_TEXT_LIMIT as MAX_TEXT,
    },
    desktop_com::Apartment,
    desktop_uia::{automation, editable_value, foreground_of, guard, has_class},
};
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
    planner: &mut Planner,
) -> Result<(), &'static str> {
    let _apartment = Apartment::enter().map_err(|_| "automation_unavailable")?;
    let automation = automation()?;
    unsafe {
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
        let value = editable_value(&input, pid)?;
        if !value.CurrentValue().is_ok_and(|value| value.is_empty()) {
            return Err("control_changed");
        }
        planner.choose(Observation::ScratchpadBlank, stopped, deadline)?;
        let current = entry()?;
        let value = editable_value(&current, pid)?;
        if !automation
            .CompareElements(&input, &current)
            .is_ok_and(|same| same.as_bool())
            || !value.CurrentValue().is_ok_and(|value| value.is_empty())
        {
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
        let apply_control = button()?;
        let _: IUIAutomationInvokePattern = apply_control
            .GetCurrentPatternAs(UIA_InvokePatternId)
            .map_err(|_| "control_unavailable")?;
        if planner.choose(
            Observation::ScratchpadTextVerifiedWithApply,
            stopped,
            deadline,
        )? == Action::Finish
        {
            return Err("goal_incomplete");
        }
        let current_button = button()?;
        if !automation
            .CompareElements(&apply_control, &current_button)
            .is_ok_and(|same| same.as_bool())
            || !automation
                .CompareElements(&input, &entry()?)
                .is_ok_and(|same| same.as_bool())
            || !value.CurrentValue().is_ok_and(|actual| actual == text)
            || !output.CurrentValue().is_ok_and(|actual| actual.is_empty())
        {
            return Err("control_changed");
        }
        let apply: IUIAutomationInvokePattern = current_button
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

pub(crate) fn execute(
    owner: usize,
    text: &str,
    mode: Option<ModelMode>,
    stopped: &AtomicBool,
) -> (Outcome, Trace) {
    let deadline = Instant::now()
        + if mode.is_some() {
            Duration::from_secs(43)
        } else {
            TASK_BUDGET
        };
    let mut planner = Planner::new(mode, stopped, deadline);
    let mut stage = Stage::Ready;
    let mut execute = || {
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
            if let Some(target) =
                foreground_of(pid).filter(|&target| has_class(target, "MilanScratchpad"))
            {
                break target;
            }
            if foreground_of(std::process::id()) != Some(owner) {
                return Err("target_changed");
            }
            std::thread::sleep(Duration::from_millis(35));
        };
        automate(
            target,
            pid,
            text,
            stopped,
            deadline,
            &mut stage,
            &mut planner,
        )
    };
    let error = execute().err();
    (Outcome { stage, error }, planner.trace)
}
