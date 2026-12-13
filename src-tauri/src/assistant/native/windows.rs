use super::{AppTarget, NativeAvailability, NativeTarget};
use ::windows::{
    ApplicationModel::AppInfo,
    Foundation::Uri,
    System::{LaunchQuerySupportStatus, LaunchQuerySupportType, Launcher, LauncherOptions},
    Win32::{
        System::{
            Com::{CLSCTX_LOCAL_SERVER, CoCreateInstance},
            WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
        },
        UI::Shell::{AO_NONE, ApplicationActivationManager, IApplicationActivationManager},
    },
    core::{HSTRING, PCWSTR, w},
};

const CALCULATOR: PCWSTR = w!("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App");
const CALCULATOR_ID: &str = "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App";
const SYSTEM_SETTINGS: &str = "windows.immersivecontrolpanel_cw5n1h2txyewy";

struct Runtime;

impl Runtime {
    fn enter() -> Result<Self, NativeAvailability> {
        // SAFETY: called on a blocking worker. Drop balances each successful
        // initialization on the same thread.
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }
            .map_err(|_| NativeAvailability::Unavailable)?;
        Ok(Self)
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        // SAFETY: this guard is created after successful initialization.
        unsafe { RoUninitialize() };
    }
}

fn settings_uri(target: NativeTarget) -> Result<&'static str, NativeAvailability> {
    Ok(match target {
        NativeTarget::Wifi => "ms-settings:network-wifi",
        NativeTarget::Bluetooth => "ms-settings:bluetooth",
        NativeTarget::Battery => "ms-settings:batterysaver",
        NativeTarget::Storage => "ms-settings:storagesense",
        NativeTarget::Display => "ms-settings:display",
        NativeTarget::Network => "ms-settings:network-status",
        NativeTarget::AppDetails | NativeTarget::App(_) => {
            return Err(NativeAvailability::Unsupported);
        }
    })
}

fn checked_calculator() -> ::windows::core::Result<Option<String>> {
    let app = AppInfo::GetFromAppUserModelId(&HSTRING::from(CALCULATOR_ID))?;
    if app.AppUserModelId()? != CALCULATOR_ID {
        return Ok(None);
    }
    Ok(Some(app.Package()?.Id()?.FullName()?.to_string_lossy()))
}

fn supported_uri(value: &str) -> ::windows::core::Result<bool> {
    let uri = Uri::CreateUri(&HSTRING::from(value))?;
    let handler = HSTRING::from(SYSTEM_SETTINGS);
    // The query proves protocol support for this package, not availability of
    // a particular page or device-specific feature.
    Ok(Launcher::QueryUriSupportWithPackageFamilyNameAsync(
        &uri,
        LaunchQuerySupportType::Uri,
        &handler,
    )?
    .get()?
        == LaunchQuerySupportStatus::Available)
}

pub(super) fn resolve(target: NativeTarget) -> Result<String, NativeAvailability> {
    match target {
        NativeTarget::App(AppTarget::Calculator) => {
            let _runtime = Runtime::enter()?;
            checked_calculator()
                .ok()
                .flatten()
                .ok_or(NativeAvailability::Unavailable)
        }
        _ => {
            let value = settings_uri(target)?;
            let _runtime = Runtime::enter()?;
            if supported_uri(value).unwrap_or(false) {
                Ok(value.into())
            } else {
                Err(NativeAvailability::Unavailable)
            }
        }
    }
}

/// Called only after external scope authorization and a bound single-use plan.
/// Success is OS acceptance, without an observation of the destination UI.
#[allow(
    dead_code,
    reason = "Phase 6 activation has no production IPC while gated"
)]
pub(super) fn dispatch(
    target: NativeTarget,
    expected_identity: &str,
) -> Result<bool, NativeAvailability> {
    if resolve(target)? != expected_identity {
        return Err(NativeAvailability::Unavailable);
    }
    let _runtime = Runtime::enter()?;
    let result = if target == NativeTarget::App(AppTarget::Calculator) {
        // SAFETY: fixed packaged application identity, no launch arguments.
        unsafe {
            CoCreateInstance::<_, IApplicationActivationManager>(
                &ApplicationActivationManager,
                None,
                CLSCTX_LOCAL_SERVER,
            )
            .and_then(|manager| manager.ActivateApplication(CALCULATOR, PCWSTR::null(), AO_NONE))
            .map(|_| true)
        }
    } else {
        (|| {
            let uri = Uri::CreateUri(&HSTRING::from(settings_uri(target).expect("resolved URI")))?;
            let options = LauncherOptions::new()?;
            options.SetTargetApplicationPackageFamilyName(&HSTRING::from(SYSTEM_SETTINGS))?;
            Launcher::LaunchUriWithOptionsAsync(&uri, &options)?.get()
        })()
    };
    result.map_err(|_| NativeAvailability::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_dispatch_rejects_wrong_identity_and_unsupported_targets_before_launch() {
        assert_eq!(
            dispatch(NativeTarget::App(AppTarget::Chrome), ""),
            Err(NativeAvailability::Unsupported)
        );
        assert_eq!(
            dispatch(NativeTarget::App(AppTarget::Calculator), ""),
            Err(NativeAvailability::Unavailable)
        );
        assert_eq!(
            dispatch(NativeTarget::Battery, ""),
            Err(NativeAvailability::Unavailable)
        );
        assert_eq!(
            settings_uri(NativeTarget::Wifi),
            Ok("ms-settings:network-wifi")
        );
        assert_eq!(
            settings_uri(NativeTarget::AppDetails),
            Err(NativeAvailability::Unsupported)
        );
    }
}
