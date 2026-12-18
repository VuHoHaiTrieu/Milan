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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_com::Apartment;
    use std::{
        io::{BufRead, BufReader},
        process::{Child, Command, Stdio},
        sync::mpsc,
        time::Duration,
    };
    use windows::{
        Win32::{
            Foundation::{LPARAM, WPARAM},
            UI::WindowsAndMessaging::*,
        },
        core::{BSTR, w},
    };

    const FIXTURE: &str = "MILAN_UIA_TEST_CHILD";

    #[test]
    #[ignore = "child entry for the isolated native editor fixture"]
    fn native_edit_fixture_child() {
        if std::env::var_os(FIXTURE).as_deref() != Some("editor".as_ref()) {
            return;
        }
        // This process owns both windows. Creating them without activation prevents
        // the fixture from taking focus away from another application.
        unsafe {
            let root = CreateWindowExW(
                WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!("Milan isolated UIA fixture"),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                320,
                140,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let edit = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("EDIT"),
                w!(""),
                WS_CHILD | WS_VISIBLE | WS_BORDER,
                10,
                10,
                280,
                25,
                Some(root),
                None,
                None,
                None,
            )
            .unwrap();
            let _ = ShowWindow(root, SW_SHOWNOACTIVATE);
            println!("MILAN_FIXTURE_HWND={}", edit.0 as usize);
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    #[test]
    #[ignore = "run on Windows in a desktop session with a disposable child editor"]
    fn native_edit_fixture_verifies_process_identity_and_text_readback() {
        struct Fixture(Child);
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let mut fixture = Fixture(
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "desktop_uia::tests::native_edit_fixture_child",
                    "--nocapture",
                ])
                .env(FIXTURE, "editor")
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let pid = fixture.0.id();
        let stdout = fixture.0.stdout.take().unwrap();
        let (sender, receiver) = mpsc::sync_channel(1);
        let reader = std::thread::spawn(move || {
            let hwnd = BufReader::new(stdout)
                .lines()
                .map_while(Result::ok)
                .find_map(|line| {
                    line.strip_prefix("MILAN_FIXTURE_HWND=")?
                        .parse::<usize>()
                        .ok()
                });
            let _ = sender.send(hwnd);
        });
        let handle = receiver
            .recv_timeout(Duration::from_secs(8))
            .unwrap()
            .unwrap();
        reader.join().unwrap();
        let edit = HWND(handle as *mut _);
        let mut owner = 0;
        unsafe { GetWindowThreadProcessId(edit, Some(&mut owner)) };
        assert_eq!(owner, pid);
        assert!(has_class(edit, "Edit"));
        assert_eq!(
            guard(
                edit,
                pid,
                &AtomicBool::new(false),
                Instant::now() + Duration::from_secs(2)
            ),
            Err("target_changed"),
        );
        let _apartment = Apartment::enter().unwrap();
        let client = automation().unwrap();
        let element = unsafe { client.ElementFromHandle(edit) }.unwrap();
        assert!(matches!(
            editable_value(&element, std::process::id()),
            Err("control_changed")
        ));
        let value = editable_value(&element, pid).unwrap();
        let text = BSTR::from("Milan isolated UI Automation fixture");
        unsafe {
            assert!(value.CurrentValue().unwrap().is_empty());
            value.SetValue(&text).unwrap();
            assert_eq!(value.CurrentValue().unwrap(), text);
            let mut readback = [0u16; 96];
            let mut length = 0;
            assert_ne!(
                SendMessageTimeoutW(
                    edit,
                    WM_GETTEXT,
                    WPARAM(readback.len()),
                    LPARAM(readback.as_mut_ptr() as isize),
                    SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
                    700,
                    Some(&mut length),
                )
                .0,
                0
            );
            assert_eq!(
                String::from_utf16(&readback[..length]).unwrap(),
                "Milan isolated UI Automation fixture"
            );
        }
    }
}
