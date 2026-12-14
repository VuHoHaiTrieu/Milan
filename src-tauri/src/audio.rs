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
        muted: bool,
    },
}

#[cfg(windows)]
pub fn read(_app: &tauri::AppHandle) -> Option<AudioLevel> {
    use windows::Win32::{
        Media::Audio::{
            Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia,
            eRender,
        },
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoUninitialize,
        },
    };
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            // Balanced with the successful CoInitializeEx call on this thread.
            unsafe { CoUninitialize() };
        }
    }
    // The assistant and capability manifest call this from a blocking worker.
    unsafe {
        windows::Win32::System::Com::CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .ok()?;
        let _apartment = Apartment;
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER).ok()?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .ok()?;
        let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_INPROC_SERVER, None).ok()?;
        let scalar = endpoint.GetMasterVolumeLevelScalar().ok()?;
        if !(0.0..=1.0).contains(&scalar) {
            return None;
        }
        Some(AudioLevel::DefaultOutput {
            percent: (scalar * 100.0).round() as u8,
            muted: endpoint.GetMute().ok()?.as_bool(),
        })
    }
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
        let mut levels = [0; 3];
        env.get_int_array_region(&array, 0, &mut levels)
            .map_err(|_| "audio_unavailable")?;
        let [index, maximum, mute] = levels;
        if maximum <= 0 || !(0..=maximum).contains(&index) || !matches!(mute, 0 | 1) {
            return Err("audio_unavailable".into());
        }
        Ok(AudioLevel::Media {
            index,
            maximum,
            muted: mute == 1,
        })
    })
    .ok()
}

#[cfg(not(any(windows, target_os = "android")))]
pub fn read(_app: &tauri::AppHandle) -> Option<AudioLevel> {
    None
}
