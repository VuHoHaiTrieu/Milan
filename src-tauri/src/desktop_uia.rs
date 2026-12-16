use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};

use windows::{
    Win32::{
        Foundation::HWND,
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        UI::{
            Accessibility::*,
            Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
            WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId},
        },
    },
    core::Interface,
};

pub(crate) fn automation() -> Result<IUIAutomation, &'static str> {
    unsafe {
        let client: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)
            .map_err(|_| "automation_unavailable")?;
        let limits: IUIAutomation2 = client.cast().map_err(|_| "automation_unavailable")?;
        limits
            .SetConnectionTimeout(700)
            .map_err(|_| "automation_unavailable")?;
        limits
            .SetTransactionTimeout(700)
            .map_err(|_| "automation_unavailable")?;
        Ok(client)
    }
}

pub(crate) fn foreground_of(pid: u32) -> Option<HWND> {
    let window = unsafe { GetForegroundWindow() };
    let mut actual = 0;
    (unsafe { GetWindowThreadProcessId(window, Some(&mut actual)) } != 0 && actual == pid)
        .then_some(window)
}

pub(crate) fn has_class(window: HWND, expected: &str) -> bool {
    let mut class = [0u16; 64];
    let length = unsafe { GetClassNameW(window, &mut class) };
    length > 0 && String::from_utf16_lossy(&class[..length as usize]) == expected
}

pub(crate) fn guard(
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

pub(crate) fn last_input_tick() -> Option<u32> {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe { GetLastInputInfo(&mut info) }
        .as_bool()
        .then_some(info.dwTime)
}

pub(crate) fn editable_value(
    element: &IUIAutomationElement,
    owner: u32,
) -> Result<IUIAutomationValuePattern, &'static str> {
    unsafe {
        if element.CurrentProcessId().ok() != Some(owner as i32)
            || element.CurrentControlType().ok() != Some(UIA_EditControlTypeId)
            || !element
                .CurrentIsEnabled()
                .is_ok_and(|enabled| enabled.as_bool())
            || !element
                .CurrentIsPassword()
                .is_ok_and(|password| !password.as_bool())
        {
            return Err("control_changed");
        }
        let value: IUIAutomationValuePattern = element
            .GetCurrentPatternAs(UIA_ValuePatternId)
            .map_err(|_| "control_unavailable")?;
        if !value
            .CurrentIsReadOnly()
            .is_ok_and(|readonly| !readonly.as_bool())
        {
            return Err("control_changed");
        }
        Ok(value)
    }
}
