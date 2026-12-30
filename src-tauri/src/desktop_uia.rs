use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        UI::{
            Accessibility::*,
            Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
            WindowsAndMessaging::{
                FindWindowExW, GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId,
                IsChild, SMTO_ABORTIFHUNG, SMTO_ERRORONEXIT, SendMessageTimeoutW, WM_GETTEXT,
            },
        },
    },
    core::{Interface, PCWSTR, w},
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

#[derive(Clone, Copy)]
#[cfg(test)]
pub(crate) enum ControlIdentity<'a> {
    AutomationId(&'a str),
    Name(&'a str),
}

#[derive(Clone, Copy)]
#[cfg(test)]
pub(crate) struct ControlSelector<'a> {
    pub kind: UIA_CONTROLTYPE_ID,
    pub identity: ControlIdentity<'a>,
}

/// Semantic roles in a window the caller has already authorized for effects.
/// Discovery itself never returns an operation or a new permission.
#[derive(Clone, Copy)]
pub(crate) enum ControlRole {
    EditableValue,
    ReadOnlyValue,
    InvokeButton,
}

pub(crate) struct ControlTree<'a> {
    client: &'a IUIAutomation,
    root: IUIAutomationElement,
    window: HWND,
    owner: i32,
}

fn optional_element(
    result: windows::core::Result<IUIAutomationElement>,
) -> Result<Option<IUIAutomationElement>, &'static str> {
    match result {
        Ok(element) => Ok(Some(element)),
        Err(error) if error.code().is_ok() => Ok(None),
        Err(_) => Err("control_changed"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ControlKind {
    Button,
    Toggle,
    Menu,
    Tab,
    Input,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ControlState {
    Checked,
    Unchecked,
    Mixed,
    Selected,
    NotSelected,
    Expanded,
    Collapsed,
    PartiallyExpanded,
}

impl ControlState {
    pub(crate) fn text(self, language: crate::assistant::Language) -> &'static str {
        match self {
            Self::Checked => language.text("Đã đánh dấu", "Checked"),
            Self::Unchecked => language.text("Chưa đánh dấu", "Unchecked"),
            Self::Mixed => language.text("Chọn một phần", "Partially checked"),
            Self::Selected => language.text("Đang chọn", "Selected"),
            Self::NotSelected => language.text("Chưa chọn", "Not selected"),
            Self::Expanded => language.text("Đang mở rộng", "Expanded"),
            Self::Collapsed => language.text("Đang thu gọn", "Collapsed"),
            Self::PartiallyExpanded => language.text("Mở rộng một phần", "Partially expanded"),
        }
    }
}

fn control_state(element: &IUIAutomationElement, kind: UIA_CONTROLTYPE_ID) -> Option<ControlState> {
    // Pattern availability varies by provider. An unreadable property is absent,
    // never substituted with an unchecked, unselected or collapsed value.
    unsafe {
        if kind == UIA_CheckBoxControlTypeId {
            let toggle: IUIAutomationTogglePattern =
                element.GetCurrentPatternAs(UIA_TogglePatternId).ok()?;
            let state = toggle.CurrentToggleState().ok()?;
            if state == ToggleState_On {
                return Some(ControlState::Checked);
            }
            if state == ToggleState_Off {
                return Some(ControlState::Unchecked);
            }
            return (state == ToggleState_Indeterminate).then_some(ControlState::Mixed);
        }
        if kind == UIA_RadioButtonControlTypeId || kind == UIA_TabItemControlTypeId {
            let item: IUIAutomationSelectionItemPattern = element
                .GetCurrentPatternAs(UIA_SelectionItemPatternId)
                .ok()?;
            return Some(if item.CurrentIsSelected().ok()?.as_bool() {
                ControlState::Selected
            } else {
                ControlState::NotSelected
            });
        }
        if kind == UIA_MenuItemControlTypeId {
            let menu: IUIAutomationExpandCollapsePattern = element
                .GetCurrentPatternAs(UIA_ExpandCollapsePatternId)
                .ok()?;
            let state = menu.CurrentExpandCollapseState().ok()?;
            if state == ExpandCollapseState_Expanded {
                return Some(ControlState::Expanded);
            }
            if state == ExpandCollapseState_Collapsed {
                return Some(ControlState::Collapsed);
            }
            return (state == ExpandCollapseState_PartiallyExpanded)
                .then_some(ControlState::PartiallyExpanded);
        }
    }
    None
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct ControlLabel {
    pub kind: ControlKind,
    pub label: String,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<ControlState>,
}

pub(crate) struct ControlObservation {
    pub controls: Vec<ControlLabel>,
    pub truncated: bool,
}

impl<'a> ControlTree<'a> {
    pub(crate) fn same_root(&self, other: &Self) -> bool {
        self.same(&self.root, &other.root)
    }

    pub(crate) fn attach(
        client: &'a IUIAutomation,
        window: HWND,
        owner: u32,
    ) -> Result<Self, &'static str> {
        let root = unsafe { client.ElementFromHandle(window) }.map_err(|_| "target_changed")?;
        let owner = i32::try_from(owner).map_err(|_| "target_changed")?;
        if unsafe { root.CurrentProcessId() }.ok() != Some(owner) {
            return Err("target_changed");
        }
        Ok(Self {
            client,
            root,
            window,
            owner,
        })
    }

    pub(crate) fn same(
        &self,
        previous: &IUIAutomationElement,
        current: &IUIAutomationElement,
    ) -> bool {
        unsafe { self.client.CompareElements(previous, current) }.is_ok_and(|same| same.as_bool())
    }

    pub(crate) fn check_visual_privacy(
        &self,
        check: impl Fn() -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        let walker =
            unsafe { self.client.RawViewWalker() }.map_err(|_| "visual_privacy_unknown")?;
        let mut pending = vec![(self.root.clone(), 0)];
        let mut visited = 0;
        while let Some((element, depth)) = pending.pop() {
            check()?;
            if visited == 128
                || unsafe { element.CurrentProcessId() }.ok() != Some(self.owner)
                || !unsafe { element.CurrentIsPassword() }.is_ok_and(|value| !value.as_bool())
            {
                return Err("visual_privacy_unknown");
            }
            visited += 1;
            if depth > 0
                && let Some(sibling) =
                    optional_element(unsafe { walker.GetNextSiblingElement(&element) })?
            {
                pending.push((sibling, depth));
            }
            if let Some(child) = optional_element(unsafe { walker.GetFirstChildElement(&element) })?
            {
                if depth == 12 {
                    return Err("visual_privacy_unknown");
                }
                pending.push((child, depth + 1));
            }
        }
        check()
    }

    pub(crate) fn labels(
        &self,
        check: impl Fn() -> Result<(), &'static str>,
    ) -> Result<ControlObservation, &'static str> {
        check()?;
        let walker =
            unsafe { self.client.ControlViewWalker() }.map_err(|_| "control_unavailable")?;
        let first = optional_element(unsafe { walker.GetFirstChildElement(&self.root) })?;
        let mut pending: Vec<_> = first.into_iter().map(|element| (element, 1)).collect();
        let mut controls = Vec::new();
        let mut truncated = false;
        let mut visited = 0;
        while let Some((element, depth)) = pending.pop() {
            check()?;
            if visited == 72 || controls.len() == 24 {
                truncated = true;
                break;
            }
            visited += 1;
            if let Some(next) = optional_element(unsafe { walker.GetNextSiblingElement(&element) })?
            {
                pending.push((next, depth));
            }
            if unsafe { element.CurrentProcessId() }.ok() != Some(self.owner)
                || !unsafe { element.CurrentIsPassword() }.is_ok_and(|value| !value.as_bool())
            {
                continue;
            }
            let control_type =
                unsafe { element.CurrentControlType() }.map_err(|_| "control_changed")?;
            // Document, list and tree contents can contain customer data. Observe
            // only the chrome and the existence of editable controls.
            // Windows names these imported constants with PascalCase segments.
            #[allow(non_upper_case_globals)]
            let (kind, descend) = match control_type {
                UIA_ButtonControlTypeId => (Some(ControlKind::Button), false),
                UIA_CheckBoxControlTypeId | UIA_RadioButtonControlTypeId => {
                    (Some(ControlKind::Toggle), false)
                }
                UIA_MenuItemControlTypeId => (Some(ControlKind::Menu), false),
                UIA_TabItemControlTypeId => (Some(ControlKind::Tab), false),
                UIA_EditControlTypeId | UIA_ComboBoxControlTypeId => {
                    (Some(ControlKind::Input), false)
                }
                UIA_GroupControlTypeId
                | UIA_PaneControlTypeId
                | UIA_ToolBarControlTypeId
                | UIA_MenuBarControlTypeId
                | UIA_TabControlTypeId
                | UIA_CustomControlTypeId => (None, true),
                _ => (None, false),
            };
            if let Some(kind) = kind
                && unsafe { element.CurrentIsOffscreen() }.is_ok_and(|value| !value.as_bool())
            {
                let label = if kind == ControlKind::Input {
                    String::new()
                } else {
                    let name = unsafe { element.CurrentName() }.map_err(|_| "control_changed")?;
                    bounded_label(&name.to_string(), 72)
                };
                let enabled = unsafe { element.CurrentIsEnabled() }
                    .map_err(|_| "control_changed")?
                    .as_bool();
                check()?;
                controls.push(ControlLabel {
                    kind,
                    label,
                    enabled,
                    state: control_state(&element, control_type),
                });
            }
            if descend
                && let Some(child) =
                    optional_element(unsafe { walker.GetFirstChildElement(&element) })?
            {
                if depth == 6 {
                    truncated = true;
                } else {
                    pending.push((child, depth + 1));
                }
            }
        }
        check()?;
        Ok(ControlObservation {
            controls,
            truncated,
        })
    }

    #[cfg(test)]
    pub(crate) fn find(
        &self,
        selector: ControlSelector<'_>,
        max_depth: u8,
        max_nodes: usize,
        check: impl Fn() -> Result<(), &'static str>,
    ) -> Result<IUIAutomationElement, &'static str> {
        self.find_matching(selector.kind, max_depth, max_nodes, check, |element| {
            match selector.identity {
                ControlIdentity::AutomationId(id) => {
                    unsafe { element.CurrentAutomationId() }.map(|value| value == id)
                }
                ControlIdentity::Name(name) => {
                    unsafe { element.CurrentName() }.map(|value| value == name)
                }
            }
            .map_err(|_| "control_changed")
        })
    }

    pub(crate) fn single_direct_native_edit(
        &self,
        check: impl Fn() -> Result<(), &'static str>,
    ) -> Result<IUIAutomationElement, &'static str> {
        check()?;
        // Classic Win32 editors expose a direct Edit child. Unrelated UIA
        // branches such as menu items do not affect that uniqueness check.
        let locate =
            |after| unsafe { FindWindowExW(Some(self.window), after, w!("Edit"), PCWSTR::null()) };
        let handle = locate(None).map_err(|_| "control_unavailable")?;
        if locate(Some(handle)).is_ok() {
            return Err("control_ambiguous");
        }
        let element =
            unsafe { self.client.ElementFromHandle(handle) }.map_err(|_| "control_unavailable")?;
        if unsafe { element.CurrentNativeWindowHandle() }.ok() != Some(handle)
            || !unsafe { element.CurrentIsOffscreen() }.is_ok_and(|value| !value.as_bool())
        {
            return Err("control_changed");
        }
        editable_value(&element, self.owner as u32)?;
        check()?;
        Ok(element)
    }

    pub(crate) fn find_native_role(
        &self,
        role: ControlRole,
        max_depth: u8,
        max_nodes: usize,
        check: impl Fn() -> Result<(), &'static str>,
    ) -> Result<IUIAutomationElement, &'static str> {
        let kind = match role {
            ControlRole::EditableValue | ControlRole::ReadOnlyValue => UIA_EditControlTypeId,
            ControlRole::InvokeButton => UIA_ButtonControlTypeId,
        };
        self.find_matching(kind, max_depth, max_nodes, check, |element| unsafe {
            // The authorized surface is the app's native child content. The
            // title bar can expose actions such as Close using the same role.
            let child = element
                .CurrentNativeWindowHandle()
                .map_err(|_| "control_changed")?;
            if !IsChild(self.window, child).as_bool() {
                return Ok(false);
            }
            if element
                .CurrentIsPassword()
                .map_err(|_| "control_changed")?
                .as_bool()
                || element
                    .CurrentIsOffscreen()
                    .map_err(|_| "control_changed")?
                    .as_bool()
            {
                return Ok(false);
            }
            match role {
                ControlRole::InvokeButton => {
                    let pattern: IUIAutomationInvokePattern = element
                        .GetCurrentPatternAs(UIA_InvokePatternId)
                        .map_err(|_| "control_unavailable")?;
                    drop(pattern);
                    Ok(true)
                }
                ControlRole::EditableValue | ControlRole::ReadOnlyValue => {
                    let value: IUIAutomationValuePattern = element
                        .GetCurrentPatternAs(UIA_ValuePatternId)
                        .map_err(|_| "control_unavailable")?;
                    let readonly = value
                        .CurrentIsReadOnly()
                        .map_err(|_| "control_changed")?
                        .as_bool();
                    Ok(readonly == matches!(role, ControlRole::ReadOnlyValue))
                }
            }
        })
    }

    fn find_matching(
        &self,
        wanted_kind: UIA_CONTROLTYPE_ID,
        max_depth: u8,
        max_nodes: usize,
        check: impl Fn() -> Result<(), &'static str>,
        matches: impl Fn(&IUIAutomationElement) -> Result<bool, &'static str>,
    ) -> Result<IUIAutomationElement, &'static str> {
        check()?;
        if unsafe { self.root.CurrentProcessId() }.ok() != Some(self.owner) {
            return Err("target_changed");
        }
        let walker =
            unsafe { self.client.ControlViewWalker() }.map_err(|_| "control_unavailable")?;
        let first = optional_element(unsafe { walker.GetFirstChildElement(&self.root) })?;
        let mut pending: Vec<_> = first.into_iter().map(|element| (element, 1)).collect();
        let mut found = None;
        let mut visited = 0;
        while let Some((element, depth)) = pending.pop() {
            check()?;
            if visited == max_nodes || depth > max_depth {
                // A partial search cannot establish uniqueness.
                return Err("control_search_limit");
            }
            visited += 1;
            if let Some(next) = optional_element(unsafe { walker.GetNextSiblingElement(&element) })?
            {
                pending.push((next, depth));
            }
            if unsafe { element.CurrentProcessId() }.map_err(|_| "control_changed")? != self.owner {
                continue;
            }
            let kind = unsafe { element.CurrentControlType() }.map_err(|_| "control_changed")?;
            if kind == wanted_kind && matches(&element)? {
                if found.is_some() {
                    return Err("control_ambiguous");
                }
                if !unsafe { element.CurrentIsEnabled() }.is_ok_and(|value| value.as_bool())
                    || !unsafe { element.CurrentIsPassword() }.is_ok_and(|value| !value.as_bool())
                {
                    return Err("control_changed");
                }
                found = Some(element.clone());
            }
            if let Some(child) = optional_element(unsafe { walker.GetFirstChildElement(&element) })?
            {
                if depth == max_depth {
                    return Err("control_search_limit");
                }
                pending.push((child, depth + 1));
            }
        }
        check()?;
        found.ok_or("control_unavailable")
    }
}

pub(crate) fn bounded_label(text: &str, limit: usize) -> String {
    text.trim()
        .chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(limit)
        .collect()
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

pub(crate) fn native_text_matches(root: HWND, edit: HWND, pid: u32, expected: &str) -> bool {
    let mut owner = 0;
    if unsafe { GetWindowThreadProcessId(edit, Some(&mut owner)) } == 0
        || owner != pid
        || !unsafe { IsChild(root, edit) }.as_bool()
        || !has_class(edit, "Edit")
    {
        return false;
    }
    // Read one code unit beyond the approved line limit so matching prefixes fail.
    let mut buffer = [0u16; crate::assistant::tasks::SCRATCHPAD_TEXT_LIMIT + 2];
    let mut length = 0;
    (unsafe {
        SendMessageTimeoutW(
            edit,
            WM_GETTEXT,
            WPARAM(buffer.len()),
            LPARAM(buffer.as_mut_ptr() as isize),
            SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
            700,
            Some(&mut length),
        )
    })
    .0 != 0
        && buffer
            .get(..length)
            .is_some_and(|read| read.iter().copied().eq(expected.encode_utf16()))
}

#[cfg(test)]
pub(crate) mod tests {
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
    const EM_SETSEL: u32 = 0x00b1;

    #[test]
    #[ignore = "child entry for the isolated native editor fixture"]
    fn native_edit_fixture_child() {
        let mode = std::env::var(FIXTURE).unwrap_or_default();
        if !matches!(
            mode.as_str(),
            "editor" | "input" | "source" | "inventory" | "review"
        ) {
            return;
        }
        // This process owns both windows. Creating them without activation prevents
        // the fixture from taking focus away from another application.
        unsafe {
            let root = CreateWindowExW(
                WS_EX_NOACTIVATE,
                w!("STATIC"),
                match mode.as_str() {
                    "source" => w!("Synthetic event ledger"),
                    "input" => w!("Synthetic draft editor"),
                    "inventory" => w!("Inventory viewer"),
                    "review" => w!("Review form"),
                    _ => w!("Milan isolated UIA fixture"),
                },
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                320,
                380,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let widget = |class, label, style, parent, id, y| {
                CreateWindowExW(
                    WINDOW_EX_STYLE::default(),
                    class,
                    label,
                    WS_CHILD | WS_VISIBLE | style,
                    10,
                    y,
                    280,
                    25,
                    Some(parent),
                    Some(HMENU(id as *mut _)),
                    None,
                    None,
                )
                .unwrap()
            };
            if mode != "editor" {
                let (text, style) = if matches!(mode.as_str(), "source" | "inventory") {
                    widget(
                        w!("STATIC"),
                        w!("Event ledger"),
                        WINDOW_STYLE::default(),
                        root,
                        3000usize,
                        35,
                    );
                    let text = if mode == "source" {
                        w!("North terminal recorded 47 units")
                    } else {
                        w!("South depot has 63 parcels")
                    };
                    (text, WINDOW_STYLE(ES_READONLY as u32))
                } else {
                    if mode == "review" {
                        widget(
                            w!("BUTTON"),
                            w!("Review only"),
                            WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
                            root,
                            3010usize,
                            35,
                        );
                    }
                    (w!(""), WINDOW_STYLE::default())
                };
                let edit = widget(w!("EDIT"), text, WS_BORDER | style, root, 3001usize, 70);
                publish_fixture(root, edit);
                return;
            }
            let group = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("BUTTON"),
                w!("Synthetic form"),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_GROUPBOX as u32),
                5,
                5,
                305,
                80,
                Some(root),
                Some(HMENU(2000usize as *mut _)),
                None,
                None,
            )
            .unwrap();
            let edit = widget(w!("EDIT"), w!(""), WS_BORDER, group, 2001usize, 12);
            widget(w!("EDIT"), w!(""), WS_BORDER, group, 2077usize, 38);
            widget(w!("EDIT"), w!(""), WS_BORDER, root, 2077usize, 100);
            widget(
                w!("EDIT"),
                w!(""),
                WS_BORDER | WINDOW_STYLE(ES_PASSWORD as u32),
                root,
                2002usize,
                130,
            );
            widget(
                w!("BUTTON"),
                w!("Synthetic confirmation"),
                WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
                root,
                2009usize,
                156,
            );
            let options = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("LISTBOX"),
                w!(""),
                WS_CHILD | WS_VISIBLE | WS_BORDER | WINDOW_STYLE(LBS_NOTIFY as u32),
                10,
                188,
                280,
                60,
                Some(root),
                Some(HMENU(2010usize as *mut _)),
                None,
                None,
            )
            .unwrap();
            for (index, label) in [w!("Balanced"), w!("Detailed")].into_iter().enumerate() {
                assert_eq!(
                    SendMessageW(
                        options,
                        LB_ADDSTRING,
                        Some(WPARAM(0)),
                        Some(LPARAM(label.0 as isize))
                    )
                    .0,
                    index as isize,
                );
            }
            assert_eq!(
                SendMessageW(options, LB_SETCURSEL, Some(WPARAM(0)), Some(LPARAM(0))).0,
                0
            );
            widget(
                w!("EDIT"),
                w!(""),
                WS_BORDER | WINDOW_STYLE(ES_READONLY as u32),
                root,
                2011usize,
                250,
            );
            widget(
                w!("BUTTON"),
                w!("Apply synthetic form"),
                WS_TABSTOP,
                root,
                2012usize,
                280,
            );
            publish_fixture(root, edit);
        }
    }

    fn publish_fixture(root: HWND, edit: HWND) {
        unsafe {
            let _ = ShowWindow(root, SW_SHOWNOACTIVATE);
            println!("MILAN_FIXTURE_HWND={},{}", root.0 as usize, edit.0 as usize);
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).0 > 0 {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    pub(crate) struct Fixture(pub(crate) Child);

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    pub(crate) fn spawn_fixture(mode: &str) -> (Fixture, HWND, HWND) {
        let mut fixture = Fixture(
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "desktop_uia::tests::native_edit_fixture_child",
                    "--nocapture",
                ])
                .env(FIXTURE, mode)
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let stdout = fixture.0.stdout.take().unwrap();
        let (sender, receiver) = mpsc::sync_channel(1);
        let reader = std::thread::spawn(move || {
            let hwnd = BufReader::new(stdout)
                .lines()
                .map_while(Result::ok)
                .find_map(|line| {
                    let (root, edit) = line.strip_prefix("MILAN_FIXTURE_HWND=")?.split_once(',')?;
                    Some((root.parse::<usize>().ok()?, edit.parse::<usize>().ok()?))
                });
            let _ = sender.send(hwnd);
        });
        let (root, handle) = receiver
            .recv_timeout(Duration::from_secs(8))
            .unwrap()
            .unwrap();
        reader.join().unwrap();
        (fixture, HWND(root as *mut _), HWND(handle as *mut _))
    }

    #[test]
    #[ignore = "run on Windows in a desktop session with a disposable child editor"]
    fn native_edit_fixture_verifies_process_identity_and_text_readback() {
        let started = Instant::now();
        let (fixture, root, edit) = spawn_fixture("editor");
        let pid = fixture.0.id();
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
        assert!(matches!(
            ControlTree::attach(&client, root, std::process::id()),
            Err("target_changed")
        ));
        let tree = ControlTree::attach(&client, root, pid).unwrap();
        assert!(matches!(
            tree.single_direct_native_edit(|| Ok(())),
            Err("control_ambiguous")
        ));
        let (direct, direct_root, direct_edit) = spawn_fixture("input");
        let direct_tree = ControlTree::attach(&client, direct_root, direct.0.id()).unwrap();
        let selected = direct_tree.single_direct_native_edit(|| Ok(())).unwrap();
        assert_eq!(
            unsafe { selected.CurrentNativeWindowHandle() }.unwrap(),
            direct_edit
        );
        let selector = |id| ControlSelector {
            kind: UIA_EditControlTypeId,
            identity: ControlIdentity::AutomationId(id),
        };
        let stop = AtomicBool::new(false);
        let deadline = Instant::now() + Duration::from_secs(4);
        // The private fixture has a pinned child process and never takes desktop foreground.
        let check = || {
            if stop.load(Ordering::Acquire) {
                return Err("stopped");
            }
            if Instant::now() >= deadline {
                return Err("timed_out");
            }
            Ok(())
        };
        assert!(matches!(
            tree.find_native_role(ControlRole::EditableValue, 5, 40, check),
            Err("control_ambiguous")
        ));
        let readonly = tree
            .find_native_role(ControlRole::ReadOnlyValue, 5, 40, check)
            .unwrap();
        assert!(unsafe { readonly.CurrentAutomationId() }.is_ok_and(|id| id == "2011"));
        let apply = tree
            .find_native_role(ControlRole::InvokeButton, 5, 40, check)
            .unwrap();
        assert!(unsafe { apply.CurrentAutomationId() }.is_ok_and(|id| id == "2012"));
        assert!(matches!(
            tree.find(selector("2001"), 1, 20, check),
            Err("control_search_limit")
        ));
        // A directly visible match cannot hide a deeper duplicate past the depth limit.
        assert!(matches!(
            tree.find(selector("2077"), 1, 20, check),
            Err("control_search_limit")
        ));
        assert!(matches!(
            tree.find(selector("2001"), 3, 1, check),
            Err("control_search_limit")
        ));
        assert!(matches!(
            tree.find(selector("2077"), 3, 20, check),
            Err("control_ambiguous")
        ));
        assert!(matches!(
            tree.find(selector("2002"), 3, 20, check),
            Err("control_changed")
        ));
        stop.store(true, Ordering::Release);
        assert!(matches!(
            tree.find(selector("2001"), 3, 20, check),
            Err("stopped")
        ));
        stop.store(false, Ordering::Release);
        let element = tree.find(selector("2001"), 3, 20, check).unwrap();
        assert!(tree.same(
            &element,
            &unsafe { client.ElementFromHandle(edit) }.unwrap()
        ));
        assert!(matches!(
            editable_value(&element, std::process::id()),
            Err("control_changed")
        ));
        let checkbox_selector = ControlSelector {
            kind: UIA_CheckBoxControlTypeId,
            identity: ControlIdentity::AutomationId("2009"),
        };
        let checkbox = tree.find(checkbox_selector, 3, 20, check).unwrap();
        let checkbox_handle = unsafe { GetDlgItem(Some(root), 2009) }.unwrap();
        assert_eq!(
            control_state(&checkbox, UIA_CheckBoxControlTypeId),
            Some(ControlState::Unchecked)
        );
        let checkbox_before: IUIAutomationTogglePattern =
            unsafe { checkbox.GetCurrentPatternAs(UIA_TogglePatternId) }.unwrap();
        assert_eq!(
            unsafe { checkbox_before.CurrentToggleState() }.unwrap(),
            ToggleState_Off
        );
        check().unwrap();
        unsafe { checkbox_before.Toggle() }.unwrap();
        let refreshed = tree.find(checkbox_selector, 3, 20, check).unwrap();
        assert!(tree.same(&checkbox, &refreshed));
        assert_eq!(
            control_state(&refreshed, UIA_CheckBoxControlTypeId),
            Some(ControlState::Checked)
        );
        let checkbox_after: IUIAutomationTogglePattern =
            unsafe { refreshed.GetCurrentPatternAs(UIA_TogglePatternId) }.unwrap();
        assert_eq!(
            unsafe { checkbox_after.CurrentToggleState() }.unwrap(),
            ToggleState_On
        );
        let mut value_from_window = 0;
        assert_ne!(
            unsafe {
                SendMessageTimeoutW(
                    checkbox_handle,
                    BM_GETCHECK,
                    WPARAM(0),
                    LPARAM(0),
                    SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
                    700,
                    Some(&mut value_from_window),
                )
                .0
            },
            0
        );
        assert_eq!(value_from_window, 1);

        let options_window = unsafe { GetDlgItem(Some(root), 2010) }.unwrap();
        let options = ControlTree::attach(&client, options_window, pid).unwrap();
        let selected_option = ControlSelector {
            kind: UIA_ListItemControlTypeId,
            identity: ControlIdentity::Name("Detailed"),
        };
        let item = options.find(selected_option, 2, 4, check).unwrap();
        let pattern: IUIAutomationSelectionItemPattern =
            unsafe { item.GetCurrentPatternAs(UIA_SelectionItemPatternId) }.unwrap();
        let container = unsafe { pattern.CurrentSelectionContainer() }.unwrap();
        assert!(tree.same(
            &container,
            &unsafe { client.ElementFromHandle(options_window) }.unwrap()
        ));
        assert!(!unsafe { pattern.CurrentIsSelected() }.unwrap().as_bool());
        check().unwrap();
        unsafe { pattern.Select() }.unwrap();
        let refreshed_item = options.find(selected_option, 2, 4, check).unwrap();
        assert!(options.same(&item, &refreshed_item));
        let observed_selection: IUIAutomationSelectionItemPattern =
            unsafe { refreshed_item.GetCurrentPatternAs(UIA_SelectionItemPatternId) }.unwrap();
        assert!(
            unsafe { observed_selection.CurrentIsSelected() }
                .unwrap()
                .as_bool()
        );
        let mut selection_from_window = 0;
        assert_ne!(
            unsafe {
                SendMessageTimeoutW(
                    options_window,
                    LB_GETCURSEL,
                    WPARAM(0),
                    LPARAM(0),
                    SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
                    700,
                    Some(&mut selection_from_window),
                )
                .0
            },
            0,
        );
        assert_eq!(selection_from_window, 1);

        let value = editable_value(&element, pid).unwrap();
        let text = BSTR::from("Milan isolated UI Automation fixture");
        assert!(native_text_matches(root, edit, pid, ""));
        assert!(!native_text_matches(root, edit, std::process::id(), ""));
        unsafe {
            assert!(value.CurrentValue().unwrap().is_empty());
            value.SetValue(&text).unwrap();
            let verified = tree.find(selector("2001"), 3, 20, check).unwrap();
            assert!(tree.same(&element, &verified));
            assert_eq!(
                editable_value(&verified, pid)
                    .unwrap()
                    .CurrentValue()
                    .unwrap(),
                text
            );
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
            assert!(native_text_matches(
                root,
                edit,
                pid,
                "Milan isolated UI Automation fixture"
            ));
            assert!(!native_text_matches(root, edit, pid, "Milan isolated"));

            // Send the character only to the owned Edit. The system focus and
            // input queue belong to whichever application the user is using.
            assert_eq!(
                GetDlgItem(Some(GetParent(edit).unwrap()), 2001).unwrap(),
                edit
            );
            let mut owner = 0;
            GetWindowThreadProcessId(edit, Some(&mut owner));
            assert_eq!(owner, pid);
            check().unwrap();
            assert_ne!(
                SendMessageTimeoutW(
                    edit,
                    EM_SETSEL,
                    WPARAM(length),
                    LPARAM(length as isize),
                    SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
                    700,
                    None,
                )
                .0,
                0,
            );
            assert_ne!(
                SendMessageTimeoutW(
                    edit,
                    WM_CHAR,
                    WPARAM('!' as usize),
                    LPARAM(1),
                    SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
                    700,
                    None,
                )
                .0,
                0,
            );
            let edited = tree.find(selector("2001"), 3, 20, check).unwrap();
            assert!(tree.same(&verified, &edited));
            let expected = "Milan isolated UI Automation fixture!";
            assert_eq!(
                editable_value(&edited, pid)
                    .unwrap()
                    .CurrentValue()
                    .unwrap(),
                expected
            );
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
                0,
            );
            assert_eq!(String::from_utf16(&readback[..length]).unwrap(), expected);
        }
        println!(
            "Native UIA fixture list_selection_verified=true targeted_character_verified=true elapsed_ms={}",
            started.elapsed().as_millis()
        );
    }
}
