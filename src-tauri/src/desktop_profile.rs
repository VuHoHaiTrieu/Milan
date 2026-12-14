use crate::scan_windows::{PinnedPath, pin};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

pub struct DesktopProfile {
    pub storage: PinnedPath,
    _webview: PinnedPath,
}

fn configured_root() -> Result<Option<PathBuf>, &'static str> {
    if let Some(value) = std::env::var_os("MILAN_PROFILE_ROOT") {
        return Ok(Some(PathBuf::from(value)));
    }
    // Optional user-managed pointer, read with the same path for EXE and shortcuts.
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return Ok(None);
    };
    let pointer = PathBuf::from(local).join("Milan").join("profile-root.txt");
    match fs::symlink_metadata(&pointer) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Ok(metadata) if metadata.is_file() && metadata.len() <= 8192 => {}
        _ => return Err("invalid_profile_pointer"),
    }
    let mut value = String::new();
    crate::scan_windows::open_metadata(&pointer)
        .map_err(|_| "invalid_profile_pointer")?
        .take(8193)
        .read_to_string(&mut value)
        .map_err(|_| "invalid_profile_pointer")?;
    let value = value.trim().trim_start_matches('\u{feff}').trim();
    if value.len() > 8192 || value.contains(['\r', '\n', '\0']) {
        return Err("invalid_profile_pointer");
    }
    Ok(Some(value.into()))
}

fn profile_paths(root: &Path) -> Result<(PathBuf, PathBuf), &'static str> {
    if !root.is_absolute() || root.parent().is_none() {
        return Err("invalid_profile_root");
    }
    Ok((root.join("webview"), root.join("storage")))
}

pub fn configure(
    context: &mut tauri::Context<tauri::Wry>,
) -> Result<Option<DesktopProfile>, &'static str> {
    let Some(root) = configured_root()? else {
        return Ok(None);
    };
    let (webview, storage) = profile_paths(&root)?;
    let pinned_webview = pin(&webview).map_err(|_| "profile_webview_unavailable")?;
    let storage = pin(&storage).map_err(|_| "profile_storage_unavailable")?;
    if storage.identity == pinned_webview.identity {
        return Err("profile_paths_overlap");
    }
    if let Some(override_dir) = std::env::var_os("WEBVIEW2_USER_DATA_FOLDER") {
        let override_path =
            pin(Path::new(&override_dir)).map_err(|_| "profile_override_conflict")?;
        if override_path.identity != pinned_webview.identity {
            return Err("profile_override_conflict");
        }
    }
    for window in &mut context.config_mut().app.windows {
        window.data_directory = Some(webview.clone());
    }
    Ok(Some(DesktopProfile {
        storage,
        _webview: pinned_webview,
    }))
}

pub fn show_invalid_profile(reason: &'static str) {
    use windows::{
        Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW},
        core::{PCWSTR, w},
    };
    let message: Vec<_> = format!(
        "Milan profile could not open ({reason}). Check the configured local webview and storage directories.\n\nKhông thể mở thư mục dữ liệu Milan. Kiểm tra cấu hình webview và storage."
    ).encode_utf16().chain(Some(0)).collect();
    // No WebView is initialized when a configured profile cannot be used.
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(message.as_ptr()),
            w!("Milan"),
            MB_OK | MB_ICONERROR,
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configuration_needs_an_explicit_absolute_profile_directory() {
        assert!(profile_paths(Path::new("relative")).is_err());
        assert!(profile_paths(Path::new(r"D:\")).is_err());
        let root = Path::new(r"D:\MilanTools\custom-profile");
        let (webview, storage) = profile_paths(root).unwrap();
        assert_eq!(webview, root.join("webview"));
        assert_eq!(storage, root.join("storage"));
    }
}
