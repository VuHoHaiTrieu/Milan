use serde::Serialize;

#[derive(Serialize)]
#[serde(tag = "scope", rename_all = "camelCase")]
pub enum AudioLevel {
    #[cfg(windows)]
    DefaultOutput { percent: u8, muted: bool },
    #[cfg(target_os = "android")]
    Media {
        index: i32,
        maximum: i32,
        minimum: Option<i32>,
        muted: bool,
        fixed: bool,
    },
}

#[cfg(windows)]
pub(crate) mod windows;

#[cfg(windows)]
pub fn read(_app: &tauri::AppHandle) -> Option<AudioLevel> {
    windows::read()
}

#[cfg(target_os = "android")]
pub fn read(app: &tauri::AppHandle) -> Option<AudioLevel> {
    use jni::objects::JIntArray;
    crate::platform::run_android_bridge(app, |env, activity| {
        let object = env
            .call_method(activity, "milanReadMediaVolume", "()[I", &[])
            .and_then(|value| value.l())
            .map_err(|_| "audio_unavailable")?;
        let array = JIntArray::from(object);
        let mut levels = [0; 5];
        env.get_int_array_region(&array, 0, &mut levels)
            .map_err(|_| "audio_unavailable")?;
        let [index, maximum, minimum, mute, fixed] = levels;
        if maximum <= 0
            || !(-1..=index).contains(&minimum)
            || !(0..=maximum).contains(&index)
            || !matches!(mute, 0 | 1)
            || !matches!(fixed, 0 | 1)
        {
            return Err("audio_unavailable".into());
        }
        Ok(AudioLevel::Media {
            index,
            maximum,
            minimum: (minimum >= 0).then_some(minimum),
            muted: mute == 1,
            fixed: fixed == 1,
        })
    })
    .ok()
}

#[cfg(not(any(windows, target_os = "android")))]
pub fn read(_app: &tauri::AppHandle) -> Option<AudioLevel> {
    None
}
