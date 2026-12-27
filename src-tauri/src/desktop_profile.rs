use crate::scan_windows::{PinnedPath, pin};
use std::{
    fs,
    io::Read,
    path::{Component, Path, PathBuf, Prefix},
};

const DRIVE_D_PROFILE: &str = r"D:\MilanTools\milan-data";
const DRIVE_D_TEMP: &str = r"D:\MilanTools\temp";
const DRIVE_D_MARKER: &str = r"D:\MilanTools\milan-data\require-drive-d";

pub struct DesktopProfile {
    pub storage: PinnedPath,
    pub webview: PathBuf,
    _webview: PinnedPath,
    _temp: Option<PinnedPath>,
}

fn drive_d_only() -> Result<bool, &'static str> {
    if std::env::var_os("MILAN_REQUIRE_DRIVE_D").is_some_and(|value| value == "1") {
        return Ok(true);
    }
    match fs::symlink_metadata(DRIVE_D_MARKER) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(true),
        _ => Err("invalid_drive_d_marker"),
    }
}

fn on_drive_d(path: &Path) -> bool {
    path.is_absolute()
        && matches!(path.components().next(), Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(d) | Prefix::VerbatimDisk(d) if d.eq_ignore_ascii_case(&b'D')))
}

fn configured_root(require_drive_d: bool) -> Result<Option<PathBuf>, &'static str> {
    if let Some(value) = std::env::var_os("MILAN_PROFILE_ROOT") {
        return Ok(Some(PathBuf::from(value)));
    }
    if require_drive_d {
        return Ok(Some(PathBuf::from(DRIVE_D_PROFILE)));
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

pub fn load() -> Result<Option<DesktopProfile>, &'static str> {
    let require_drive_d = drive_d_only()?;
    let Some(root) = configured_root(require_drive_d)? else {
        return Ok(None);
    };
    if require_drive_d {
        let executable = std::env::current_exe().map_err(|_| "drive_d_required")?;
        if !on_drive_d(&root) || !on_drive_d(&executable) {
            return Err("drive_d_required");
        }
        let parent = executable.parent().ok_or("drive_d_required")?;
        let _executable_directory = pin(parent).map_err(|_| "drive_d_required")?;
        crate::scan_windows::open_metadata(&executable).map_err(|_| "drive_d_required")?;
    }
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
    let temp = if require_drive_d {
        let directory = pin(Path::new(DRIVE_D_TEMP)).map_err(|_| "profile_temp_unavailable")?;
        // SAFETY: Modifying the process environment is safe on Windows. Do this
        // before creating the WebView and spawning any Milan workers.
        unsafe {
            std::env::set_var("TEMP", DRIVE_D_TEMP);
            std::env::set_var("TMP", DRIVE_D_TEMP);
            std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &webview);
        }
        Some(directory)
    } else {
        None
    };
    Ok(Some(DesktopProfile {
        storage,
        webview,
        _webview: pinned_webview,
        _temp: temp,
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

    #[test]
    fn strict_windows_profile_accepts_only_absolute_drive_d() {
        assert!(on_drive_d(Path::new(r"d:\MilanTools\milan-data")));
        assert!(on_drive_d(Path::new(r"\\?\D:\MilanTools\milan-data")));
        assert!(!on_drive_d(Path::new(r"C:\Milan")));
        assert!(!on_drive_d(Path::new(r"D:Milan")));
        assert!(!on_drive_d(Path::new(r"\\host\D\Milan")));
    }
}
