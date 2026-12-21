use super::{AppTarget, NativeAvailability, NativeTarget};
mod explorer;
use crate::desktop_com::WinRtApartment;
use ::windows::{
    ApplicationModel::AppInfo,
    Foundation::Uri,
    System::{LaunchQuerySupportStatus, LaunchQuerySupportType, Launcher, LauncherOptions},
    Win32::{
        Foundation::{CloseHandle, HANDLE, HWND, LPARAM},
        System::{
            Com::{CLSCTX_LOCAL_SERVER, CoCreateInstance},
            Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
        },
        UI::{
            Shell::{AO_NONE, ApplicationActivationManager, IApplicationActivationManager},
            WindowsAndMessaging::{
                EnumChildWindows, GetForegroundWindow, GetWindowThreadProcessId, IsWindowVisible,
            },
        },
    },
    core::{BOOL, HSTRING, PCWSTR},
};
use serde::Serialize;
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

const CALCULATOR_ID: &str = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";
const SYSTEM_SETTINGS: &str = "windows.immersivecontrolpanel_cw5n1h2txyewy";
const SYSTEM_SETTINGS_ID: &str =
    "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel";

fn settings_uri(target: NativeTarget) -> Result<&'static str, NativeAvailability> {
    Ok(match target {
        NativeTarget::Wifi => "ms-settings:network-wifi",
        NativeTarget::Bluetooth => "ms-settings:bluetooth",
        NativeTarget::Battery => "ms-settings:batterysaver",
        NativeTarget::Storage => "ms-settings:storagesense",
        NativeTarget::Display => "ms-settings:display",
        NativeTarget::Network => "ms-settings:network-status",
        NativeTarget::Sound => "ms-settings:sound",
        NativeTarget::Settings | NativeTarget::AppDetails | NativeTarget::App(_) => {
            return Err(NativeAvailability::Unsupported);
        }
    })
}

fn checked_package(id: &str) -> ::windows::core::Result<Option<String>> {
    let app = AppInfo::GetFromAppUserModelId(&HSTRING::from(id))?;
    let family = id.split_once('!').expect("fixed Windows AUMID").0;
    if !app
        .AppUserModelId()?
        .to_string_lossy()
        .eq_ignore_ascii_case(id)
        || !app
            .PackageFamilyName()?
            .to_string_lossy()
            .eq_ignore_ascii_case(family)
    {
        return Ok(None);
    }
    let package = app.Package()?.Id()?;
    if !package
        .FamilyName()?
        .to_string_lossy()
        .eq_ignore_ascii_case(family)
    {
        return Ok(None);
    }
    Ok(Some(package.FullName()?.to_string_lossy()))
}

fn inspect_settings_uri(
    value: &str,
) -> ::windows::core::Result<Result<String, NativeAvailability>> {
    let uri = Uri::CreateUri(&HSTRING::from(value))?;
    let handler = HSTRING::from(SYSTEM_SETTINGS);
    let Some(package) = checked_package(SYSTEM_SETTINGS_ID)? else {
        return Ok(Err(NativeAvailability::Unavailable));
    };
    let support = |specific| {
        let query = if specific {
            Launcher::QueryUriSupportWithPackageFamilyNameAsync(
                &uri,
                LaunchQuerySupportType::Uri,
                &handler,
            )?
        } else {
            Launcher::QueryUriSupportAsync(&uri, LaunchQuerySupportType::Uri)?
        };
        let deadline = Instant::now() + Duration::from_secs(2);
        while query.Status()?.0 == 0 {
            if Instant::now() >= deadline {
                let _ = query.Cancel();
                return Ok(false);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        Ok::<bool, ::windows::core::Error>(
            query.GetResults()? == LaunchQuerySupportStatus::Available,
        )
    };
    // Protocol support does not imply that Windows implements every page.
    if support(true)? {
        return Ok(Ok(format!("{package}|{value}")));
    }
    // Some Windows versions expose ms-settings as a system protocol without
    // reporting it as a package-specific association. Report that evidence,
    // but preserve the package requirement for dispatch.
    Ok(Err(if support(false)? {
        NativeAvailability::ProtocolOnly
    } else {
        NativeAvailability::Unavailable
    }))
}

pub(super) fn resolve(target: NativeTarget) -> Result<String, NativeAvailability> {
    match target {
        NativeTarget::App(AppTarget::Explorer) => explorer::Plan::prepare()
            .map(|plan| plan.executable)
            .ok_or(NativeAvailability::Unavailable),
        NativeTarget::App(AppTarget::Calculator) | NativeTarget::Settings => {
            let _runtime = WinRtApartment::enter().map_err(|_| NativeAvailability::Unavailable)?;
            let id = if target == NativeTarget::Settings {
                SYSTEM_SETTINGS_ID
            } else {
                CALCULATOR_ID
            };
            checked_package(id)
                .ok()
                .flatten()
                .ok_or(NativeAvailability::Unavailable)
        }
        _ => {
            let value = settings_uri(target)?;
            let _runtime = WinRtApartment::enter().map_err(|_| NativeAvailability::Unavailable)?;
            inspect_settings_uri(value).map_err(|_| NativeAvailability::Unavailable)?
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub(crate) enum LaunchPlan {
    Packaged {
        #[serde(skip)]
        target: NativeTarget,
        app_id: &'static str,
        package: String,
        page: Option<&'static str>,
    },
    Explorer(explorer::Plan),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum LaunchStage {
    Stopped,
    TargetChanged,
    Rejected,
    Requested,
    WindowVerified,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LaunchOutcome {
    stage: LaunchStage,
    process_id: Option<u32>,
    page_requested: bool,
    observation_stopped: bool,
}

impl LaunchPlan {
    #[cfg(test)]
    pub(crate) fn fixture() -> Self {
        Self::Packaged {
            target: NativeTarget::Settings,
            app_id: SYSTEM_SETTINGS_ID,
            package: "fixture".into(),
            page: None,
        }
    }

    pub(crate) fn prepare(target: NativeTarget) -> Result<Self, NativeAvailability> {
        let (app_id, page) = match target {
            NativeTarget::App(AppTarget::Explorer) => {
                return explorer::Plan::prepare()
                    .map(Self::Explorer)
                    .ok_or(NativeAvailability::Unavailable);
            }
            NativeTarget::Settings => (SYSTEM_SETTINGS_ID, None),
            NativeTarget::Sound => (SYSTEM_SETTINGS_ID, Some("ms-settings:sound")),
            NativeTarget::App(AppTarget::Calculator) => (CALCULATOR_ID, None),
            _ => return Err(NativeAvailability::Unsupported),
        };
        let identity = resolve(target)?;
        let package = if let Some(uri) = page {
            identity
                .strip_suffix(uri)
                .and_then(|value| value.strip_suffix('|'))
                .ok_or(NativeAvailability::Unavailable)?
                .to_owned()
        } else {
            identity
        };
        Ok(Self::Packaged {
            target,
            app_id,
            package,
            page,
        })
    }

    pub(crate) fn execute(self, owner: usize, stopped: &AtomicBool) -> LaunchOutcome {
        let (target, app_id, package, page) = match &self {
            Self::Explorer(plan) => return plan.execute(owner, stopped),
            Self::Packaged {
                target,
                app_id,
                package,
                page,
            } => (*target, *app_id, package, *page),
        };
        observe_launch(
            page.is_some(),
            stopped,
            Duration::from_secs(6),
            || {
                let current = Self::prepare(target).map_err(|_| LaunchStage::TargetChanged)?;
                if current != self {
                    return Err(LaunchStage::TargetChanged);
                }
                let _runtime = WinRtApartment::enter().map_err(|_| LaunchStage::Rejected)?;
                if let Some(page) = page {
                    let uri =
                        Uri::CreateUri(&HSTRING::from(page)).map_err(|_| LaunchStage::Rejected)?;
                    let options = LauncherOptions::new().map_err(|_| LaunchStage::Rejected)?;
                    options
                        .SetTargetApplicationPackageFamilyName(&HSTRING::from(SYSTEM_SETTINGS))
                        .map_err(|_| LaunchStage::Rejected)?;
                    require_foreground(owner, stopped)?;
                    let request = Launcher::LaunchUriWithOptionsAsync(&uri, &options)
                        .map_err(|_| LaunchStage::Rejected)?;
                    // After dispatch begins, a timeout or native failure cannot prove
                    // that Settings stayed closed. Preserve that uncertainty.
                    let deadline = Instant::now() + Duration::from_secs(4);
                    while request.Status().is_ok_and(|status| status.0 == 0) {
                        if stopped.load(Ordering::Acquire) || Instant::now() >= deadline {
                            let _ = request.Cancel();
                            return Ok(None);
                        }
                        std::thread::sleep(Duration::from_millis(30));
                    }
                    match request.GetResults() {
                        Ok(false) => Err(LaunchStage::Rejected),
                        _ => Ok(None),
                    }
                } else {
                    // SAFETY: COM is initialized, and the activation ID comes from the closed registry.
                    let manager = unsafe {
                        CoCreateInstance::<_, IApplicationActivationManager>(
                            &ApplicationActivationManager,
                            None,
                            CLSCTX_LOCAL_SERVER,
                        )
                    }
                    .map_err(|_| LaunchStage::Rejected)?;
                    let id = HSTRING::from(app_id);
                    require_foreground(owner, stopped)?;
                    let pid = unsafe {
                        manager.ActivateApplication(PCWSTR(id.as_ptr()), PCWSTR::null(), AO_NONE)
                    }
                    .map_err(|_| LaunchStage::Rejected)?;
                    Ok((pid != 0).then_some(pid))
                }
            },
            |activated_pid| {
                verified_foreground(|pid| {
                    activated_pid.is_none_or(|expected| expected == pid)
                        && package_process(pid, app_id, package)
                })
            },
        )
    }
}

fn require_foreground(owner: usize, stopped: &AtomicBool) -> Result<(), LaunchStage> {
    if stopped.load(Ordering::Acquire) {
        return Err(LaunchStage::Stopped);
    }
    if crate::desktop_uia::foreground_of(std::process::id()).map(|window| window.0 as usize)
        != Some(owner)
    {
        return Err(LaunchStage::TargetChanged);
    }
    Ok(())
}

fn observe_launch(
    page_requested: bool,
    stopped: &AtomicBool,
    wait: Duration,
    dispatch: impl FnOnce() -> Result<Option<u32>, LaunchStage>,
    observe: impl Fn(Option<u32>) -> Option<u32>,
) -> LaunchOutcome {
    let receipt = |stage, process_id, observation_stopped| LaunchOutcome {
        stage,
        process_id,
        page_requested,
        observation_stopped,
    };
    if stopped.load(Ordering::Acquire) {
        return receipt(LaunchStage::Stopped, None, false);
    }
    let expected = match dispatch() {
        Ok(pid) => pid,
        Err(stage) => return receipt(stage, None, false),
    };
    let deadline = Instant::now() + wait;
    loop {
        if stopped.load(Ordering::Acquire) {
            return receipt(LaunchStage::Requested, expected, true);
        }
        if let Some(pid) = observe(expected) {
            return if stopped.load(Ordering::Acquire) {
                receipt(LaunchStage::Requested, expected, true)
            } else {
                receipt(LaunchStage::WindowVerified, Some(pid), false)
            };
        }
        if Instant::now() >= deadline {
            return receipt(LaunchStage::Requested, expected, false);
        }
        std::thread::sleep(Duration::from_millis(80));
    }
}

fn verified_foreground(matches: impl Fn(u32) -> bool) -> Option<u32> {
    fn owner(window: HWND) -> Option<u32> {
        let mut pid = 0;
        (unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) } != 0 && pid != 0)
            .then_some(pid)
    }
    let window = unsafe { GetForegroundWindow() };
    if window.0.is_null() || !unsafe { IsWindowVisible(window) }.as_bool() {
        return None;
    }
    let pid = owner(window)?;
    if matches(pid) {
        return (unsafe { GetForegroundWindow() } == window && owner(window) == Some(pid))
            .then_some(pid);
    }
    if !crate::desktop_uia::has_class(window, "ApplicationFrameWindow") {
        return None;
    }
    struct Children {
        visited: usize,
        matches: Vec<(HWND, u32)>,
    }
    let mut children = Children {
        visited: 0,
        matches: Vec::new(),
    };
    unsafe extern "system" fn collect(child: HWND, data: LPARAM) -> BOOL {
        // SAFETY: EnumChildWindows is synchronous, with this stack-owned vector as the callback parameter.
        let children = unsafe { &mut *(data.0 as *mut Children) };
        if children.visited >= 32 {
            return BOOL(0);
        }
        children.visited += 1;
        if unsafe { IsWindowVisible(child) }.as_bool()
            && crate::desktop_uia::has_class(child, "Windows.UI.Core.CoreWindow")
            && let Some(pid) = owner(child)
        {
            children.matches.push((child, pid));
        }
        BOOL(1)
    }
    let _ = unsafe {
        EnumChildWindows(
            Some(window),
            Some(collect),
            LPARAM((&mut children as *mut Children) as isize),
        )
    };
    let (child, pid) = children
        .matches
        .into_iter()
        .find(|(_, pid)| matches(*pid))?;
    (unsafe { GetForegroundWindow() } == window && owner(child) == Some(pid)).then_some(pid)
}

fn package_process(pid: u32, id: &str, package: &str) -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetApplicationUserModelId(process: HANDLE, length: *mut u32, value: *mut u16) -> i32;
        fn GetPackageFullName(process: HANDLE, length: *mut u32, value: *mut u16) -> i32;
    }
    fn read(
        process: HANDLE,
        api: unsafe extern "system" fn(HANDLE, *mut u32, *mut u16) -> i32,
    ) -> Option<String> {
        let mut value = [0u16; 512];
        let mut length = value.len() as u32;
        // SAFETY: the live process handle and the writable buffer match the Windows API contract.
        if unsafe { api(process, &mut length, value.as_mut_ptr()) } != 0 {
            return None;
        }
        String::from_utf16(value.get(..length.checked_sub(1)? as usize)?).ok()
    }
    let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
    else {
        return false;
    };
    let matched = read(process, GetApplicationUserModelId)
        .is_some_and(|actual| actual.eq_ignore_ascii_case(id))
        && read(process, GetPackageFullName)
            .is_some_and(|actual| actual.eq_ignore_ascii_case(package));
    let _ = unsafe { CloseHandle(process) };
    matched
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_registry_resolves_only_reviewable_launch_targets() {
        assert_eq!(
            LaunchPlan::prepare(NativeTarget::App(AppTarget::Chrome)),
            Err(NativeAvailability::Unsupported)
        );
        assert_eq!(
            LaunchPlan::prepare(NativeTarget::Battery),
            Err(NativeAvailability::Unsupported)
        );
        assert_eq!(
            settings_uri(NativeTarget::Wifi),
            Ok("ms-settings:network-wifi")
        );
        assert_eq!(
            settings_uri(NativeTarget::AppDetails),
            Err(NativeAvailability::Unsupported)
        );
        assert!(!package_process(
            std::process::id(),
            SYSTEM_SETTINGS_ID,
            "windows.immersivecontrolpanel_fixture",
        ));
    }

    #[test]
    fn dispatch_receipt_requires_observation_and_stop_prevents_effects() {
        let stop = AtomicBool::new(false);
        let received = observe_launch(false, &stop, Duration::ZERO, || Ok(Some(42)), |_| None);
        assert_eq!(received.stage, LaunchStage::Requested);
        let verified = observe_launch(false, &stop, Duration::ZERO, || Ok(Some(42)), |pid| pid);
        assert_eq!(verified.stage, LaunchStage::WindowVerified);
        let changed = observe_launch(
            false,
            &stop,
            Duration::ZERO,
            || Err(LaunchStage::TargetChanged),
            |_| panic!("must not observe a rejected effect"),
        );
        assert_eq!(changed.stage, LaunchStage::TargetChanged);
        let after = observe_launch(
            false,
            &stop,
            Duration::ZERO,
            || {
                stop.store(true, Ordering::Release);
                Ok(Some(42))
            },
            |_| panic!("stop ends observation"),
        );
        assert_eq!(after.stage, LaunchStage::Requested);
        assert!(after.observation_stopped);
        let stopped = observe_launch(
            false,
            &stop,
            Duration::ZERO,
            || panic!("stop prevents dispatch"),
            |_| None,
        );
        assert_eq!(stopped.stage, LaunchStage::Stopped);
    }
}
