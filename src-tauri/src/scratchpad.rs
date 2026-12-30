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
            computer::{Observation, Planner, Trace},
        },
        tasks::SCRATCHPAD_TEXT_LIMIT as MAX_TEXT,
    },
    desktop_com::Apartment,
    desktop_uia::{
        ControlRole, ControlTree, automation, editable_value, foreground_of, guard, has_class,
        last_input_tick, native_text_matches,
    },
};
const FLAG: &str = "--milan-scratchpad";
const TASK_BUDGET: Duration = Duration::from_secs(7);
// The Windows provider can expose nested controls for the owned window chrome.
// Search those nodes too so a truncated tree cannot hide a duplicate control.
const CONTROL_DEPTH_LIMIT: u8 = 4;
const CONTROL_COUNT_LIMIT: usize = 24;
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
    TextDispatched,
    TextVerified,
    ApplyDispatched,
    Applied,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub stage: Stage,
    pub error: Option<&'static str>,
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
    let input_tick = last_input_tick().ok_or("input_unavailable")?;
    let check = || {
        guard(target, pid, stopped, deadline)?;
        if last_input_tick() != Some(input_tick) {
            return Err("user_interrupted");
        }
        Ok(())
    };
    check()?;
    let tree = ControlTree::attach(&automation, target, pid)?;
    let control =
        |role| tree.find_native_role(role, CONTROL_DEPTH_LIMIT, CONTROL_COUNT_LIMIT, check);
    let entry = || control(ControlRole::EditableValue);
    let result = || control(ControlRole::ReadOnlyValue);
    let button = || control(ControlRole::InvokeButton);
    unsafe {
        let input = entry()?;
        let value = editable_value(&input, pid)?;
        if !value.CurrentValue().is_ok_and(|value| value.is_empty()) {
            return Err("control_changed");
        }
        let output_control = result()?;
        let output: IUIAutomationValuePattern = output_control
            .GetCurrentPatternAs(UIA_ValuePatternId)
            .map_err(|_| "control_unavailable")?;
        if !output.CurrentValue().is_ok_and(|value| value.is_empty()) {
            return Err("control_changed");
        }
        let apply_control = button()?;
        planner.choose(Observation::ScratchpadBlank, stopped, deadline)?;
        let current = entry()?;
        let value = editable_value(&current, pid)?;
        if !tree.same(&input, &current) || !value.CurrentValue().is_ok_and(|value| value.is_empty())
        {
            return Err("control_changed");
        }
        if !tree.same(&apply_control, &button()?) || !tree.same(&output_control, &result()?) {
            return Err("control_changed");
        }
        check()?;
        // Revalidation precedes a single semantic write. Uncertain results are never retried.
        *stage = Stage::TextDispatched;
        value
            .SetValue(&BSTR::from(text))
            .map_err(|_| "effect_unverified")?;
        check()?;
        let written = entry().map_err(|_| "effect_unverified")?;
        let native = written
            .CurrentNativeWindowHandle()
            .map_err(|_| "effect_unverified")?;
        if !tree.same(&input, &written)
            || !editable_value(&written, pid)
                .map_err(|_| "effect_unverified")?
                .CurrentValue()
                .is_ok_and(|actual| actual == text)
            || !native_text_matches(target, native, pid, text)
        {
            return Err("effect_unverified");
        }
        *stage = Stage::TextVerified;
        planner.choose(
            Observation::ScratchpadTextVerifiedWithApply,
            stopped,
            deadline,
        )?;
        let current_button = button()?;
        let current_input = entry()?;
        let current_output = result()?;
        let output: IUIAutomationValuePattern = current_output
            .GetCurrentPatternAs(UIA_ValuePatternId)
            .map_err(|_| "control_unavailable")?;
        if !tree.same(&apply_control, &current_button)
            || !tree.same(&input, &current_input)
            || !editable_value(&current_input, pid)?
                .CurrentValue()
                .is_ok_and(|actual| actual == text)
            || !tree.same(&output_control, &current_output)
            || !output.CurrentValue().is_ok_and(|actual| actual.is_empty())
        {
            return Err("control_changed");
        }
        let apply: IUIAutomationInvokePattern = current_button
            .GetCurrentPatternAs(UIA_InvokePatternId)
            .map_err(|_| "control_unavailable")?;
        check()?;
        *stage = Stage::ApplyDispatched;
        apply.Invoke().map_err(|_| "effect_unverified")?;
        // Invoke is asynchronous for some providers. Observe only, within the same task budget.
        loop {
            check()?;
            let current = result().map_err(|_| "effect_unverified")?;
            if !tree.same(&output_control, &current) {
                return Err("effect_unverified");
            }
            let output: IUIAutomationValuePattern = current
                .GetCurrentPatternAs(UIA_ValuePatternId)
                .map_err(|_| "effect_unverified")?;
            match output.CurrentValue() {
                Ok(actual) if actual == text => {
                    check()?;
                    break;
                }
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
