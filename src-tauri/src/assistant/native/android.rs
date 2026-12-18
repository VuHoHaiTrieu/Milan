use super::{AppTarget, NativeAvailability, NativeTarget};
use jni::objects::{JObject, JString, JValue};

fn code(target: NativeTarget) -> &'static str {
    match target {
        NativeTarget::App(AppTarget::Calculator) => "calculator",
        NativeTarget::App(AppTarget::Chrome) => "chrome",
        NativeTarget::App(_) | NativeTarget::Settings | NativeTarget::Sound => "unsupported",
        NativeTarget::Wifi => "wifi",
        NativeTarget::Bluetooth => "bluetooth",
        NativeTarget::Battery => "battery",
        NativeTarget::Storage => "storage",
        NativeTarget::Display => "display",
        NativeTarget::AppDetails => "milanAppDetails",
        NativeTarget::Network => "network",
    }
}

pub(super) fn resolve(
    app: &tauri::AppHandle,
    target: NativeTarget,
) -> Result<String, NativeAvailability> {
    crate::platform::run_android_bridge(app, move |env, activity| {
        let arg = JObject::from(
            env.new_string(code(target))
                .map_err(|_| "target_unavailable")?,
        );
        let value = env
            .call_method(
                &activity,
                "resolveMilanNativeTarget",
                "(Ljava/lang/String;)Ljava/lang/String;",
                &[JValue::Object(&arg)],
            )
            .map_err(|_| "target_unavailable")?
            .l()
            .map_err(|_| "target_unavailable")?;
        if value.is_null() {
            return Err("target_unavailable".into());
        }
        env.get_string(&JString::from(value))
            .map(|s| s.to_string_lossy().into_owned())
            .map_err(|_| "target_unavailable".into())
    })
    .map_err(|_| NativeAvailability::Unavailable)
}

/// Success is acceptance by startActivity, without an observation of the destination UI.
#[allow(
    dead_code,
    reason = "Phase 6 activation has no production IPC while gated"
)]
pub(super) fn dispatch(
    app: &tauri::AppHandle,
    target: NativeTarget,
    expected_identity: String,
) -> Result<bool, NativeAvailability> {
    crate::platform::run_android_bridge(app, move |env, activity| {
        let arg = JObject::from(
            env.new_string(code(target))
                .map_err(|_| "dispatch_rejected")?,
        );
        let identity = JObject::from(
            env.new_string(expected_identity)
                .map_err(|_| "dispatch_rejected")?,
        );
        env.call_method(
            &activity,
            "dispatchMilanNativeTarget",
            "(Ljava/lang/String;Ljava/lang/String;)Z",
            &[JValue::Object(&arg), JValue::Object(&identity)],
        )
        .and_then(|value| value.z())
        .map_err(|_| "dispatch_rejected".into())
    })
    .map_err(|_| NativeAvailability::Unavailable)
}
