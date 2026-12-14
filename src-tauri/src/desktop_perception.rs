use tauri::Manager;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

/// Observe whether Milan owns the foreground window. The result carries no
/// foreign identity, title, control tree or text.
pub fn milan_is_foreground(app: &tauri::AppHandle) -> Option<bool> {
    let own = app.get_webview_window("main")?.hwnd().ok()?;
    let foreground = unsafe { GetForegroundWindow() };
    if foreground.0.is_null() {
        return None;
    }
    if foreground.0 != own.0 {
        return Some(false);
    }
    let mut process = 0;
    if unsafe { GetWindowThreadProcessId(foreground, Some(&mut process)) } == 0
        || process != std::process::id()
        || unsafe { GetForegroundWindow() } != foreground
    {
        return None;
    }
    Some(true)
}
