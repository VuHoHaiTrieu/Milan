use windows::{
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{COLOR_WINDOW, GetSysColorBrush},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
    core::{PCWSTR, w},
};

pub(super) const CLASS: PCWSTR = w!("MilanScratchpad");
const INPUT: usize = 1001;
const APPLY: usize = 1002;
const OUTPUT: usize = 1003;
const EM_SETLIMITTEXT: u32 = 0x00C5;

pub(super) const INPUT_ID: &str = "1001";
pub(super) const APPLY_ID: &str = "1002";
pub(super) const OUTPUT_ID: &str = "1003";

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_DESTROY {
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    if message == WM_COMMAND && wparam.0 == APPLY && lparam.0 != 0 {
        unsafe {
            if let (Ok(input), Ok(output)) = (
                GetDlgItem(Some(hwnd), INPUT as i32),
                GetDlgItem(Some(hwnd), OUTPUT as i32),
            ) {
                let mut text = [0u16; super::MAX_TEXT + 1];
                let length = GetWindowTextW(input, &mut text);
                if length > 0 && length as usize <= super::MAX_TEXT {
                    let _ = SetWindowTextW(output, PCWSTR(text.as_ptr()));
                }
            }
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

pub(super) fn run() -> windows::core::Result<()> {
    // The scratchpad owns its GUI thread and shares no WebView or profile with the caller.
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hbrBackground: GetSysColorBrush(COLOR_WINDOW),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_win32());
        }
        let root = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            CLASS,
            w!("Milan · Ghi chú tạm / Scratchpad"),
            WS_CAPTION | WS_SYSMENU,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            570,
            245,
            None,
            None,
            Some(instance),
            None,
        )?;
        let control = |class, label, style, y, height, id| {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                class,
                label,
                WS_VISIBLE | WS_CHILD | style,
                16,
                y,
                520,
                height,
                Some(root),
                (id != 0).then_some(HMENU(id as *mut _)),
                Some(instance),
                None,
            )
        };
        control(
            w!("STATIC"),
            w!("Nội dung / Text"),
            WINDOW_STYLE::default(),
            14,
            22,
            0,
        )?;
        let input = control(w!("EDIT"), w!(""), WS_BORDER | WS_TABSTOP, 38, 30, INPUT)?;
        SendMessageW(input, EM_SETLIMITTEXT, Some(WPARAM(super::MAX_TEXT)), None);
        control(
            w!("BUTTON"),
            w!("Xác nhận / Apply"),
            WS_TABSTOP,
            78,
            32,
            APPLY,
        )?;
        control(
            w!("STATIC"),
            w!("Kết quả / Result"),
            WINDOW_STYLE::default(),
            124,
            22,
            0,
        )?;
        control(
            w!("EDIT"),
            w!(""),
            WS_BORDER | WINDOW_STYLE(ES_READONLY as u32),
            148,
            30,
            OUTPUT,
        )?;
        let _ = ShowWindow(root, SW_SHOW);
        let mut message = MSG::default();
        loop {
            match GetMessageW(&mut message, None, 0, 0).0 {
                -1 => return Err(windows::core::Error::from_win32()),
                0 => return Ok(()),
                _ => {
                    if !IsDialogMessageW(root, &message).as_bool() {
                        let _ = TranslateMessage(&message);
                        DispatchMessageW(&message);
                    }
                }
            }
        }
    }
}
