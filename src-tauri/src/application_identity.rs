use std::{
    fs::File,
    io::Read,
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    process::Child,
};

use sha2::{Digest, Sha256};
use windows::{
    Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::{
            GetFileVersionInfoSizeW, GetFileVersionInfoW, GetFinalPathNameByHandleW,
            VOLUME_NAME_DOS, VS_FIXEDFILEINFO, VerQueryValueW,
        },
        System::{
            SystemInformation::GetSystemDirectoryW,
            Threading::{
                OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
                QueryFullProcessImageNameW,
            },
        },
    },
    core::{HSTRING, PWSTR, w},
};

use crate::{
    scan_windows::{self, Identity, PinnedPath},
    windows_signature::{Signature, verify},
};

// A discovery result contains no launch permission. Each specific authorization
// can bind an exact snapshot, even when the application survives an update.
pub(crate) struct PinnedExecutable {
    file: File,
    directory: PinnedPath,
    pub(crate) path: PathBuf,
    pub(crate) id: Identity,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ImageSnapshot {
    pub(crate) path: PathBuf,
    pub(crate) id: Identity,
    directory_id: Identity,
    pub(crate) digest: [u8; 32],
}

impl PinnedExecutable {
    pub(crate) fn open(path: &Path) -> Option<Self> {
        let name = path.file_name()?;
        if name.to_string_lossy().contains(':') || name.to_string_lossy().ends_with(['.', ' ']) {
            return None;
        }
        let directory = scan_windows::pin(path.parent()?).ok()?;
        let file = scan_windows::open_metadata(&directory.path.join(name)).ok()?;
        if !file.metadata().ok()?.is_file() {
            return None;
        }
        let id = scan_windows::identity(&file).ok()?;
        let handle = HANDLE(file.as_raw_handle());
        let mut buffer = [0u16; 4096];
        // The pinned file stays open throughout discovery and any later dispatch.
        let len =
            unsafe { GetFinalPathNameByHandleW(handle, &mut buffer, VOLUME_NAME_DOS) } as usize;
        if len == 0 || len >= buffer.len() {
            return None;
        }
        let path = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len]));
        Some(Self {
            file,
            directory,
            path,
            id,
        })
    }

    pub(crate) fn system_notepad() -> Option<Self> {
        let mut buffer = [0u16; 1024];
        let len = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
        if len == 0 || len >= buffer.len() {
            return None;
        }
        let directory = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len]));
        Self::open(&directory.join("notepad.exe"))
    }

    pub(crate) fn signature(&self) -> Option<Signature> {
        // Refuse unusually large files before passing them to native verification.
        if !(1..=64 * 1024 * 1024).contains(&self.file.metadata().ok()?.len()) {
            return None;
        }
        verify(
            &HSTRING::from(self.path.as_os_str()),
            self.file.as_raw_handle(),
        )
    }

    pub(crate) fn version(&self) -> Option<[u16; 4]> {
        let path = HSTRING::from(self.path.as_os_str());
        let size = unsafe { GetFileVersionInfoSizeW(&path, None) };
        if !(1..=128 * 1024).contains(&size) {
            return None;
        }
        let mut bytes = vec![0u8; size as usize];
        let mut info = std::ptr::null_mut();
        let mut len = 0;
        // The path is pinned, and the version API returns a view into this buffer.
        unsafe {
            GetFileVersionInfoW(&path, None, size, bytes.as_mut_ptr().cast()).ok()?;
            if !VerQueryValueW(bytes.as_ptr().cast(), w!("\\"), &mut info, &mut len).as_bool() {
                return None;
            }
        }
        let offset = (info as usize).checked_sub(bytes.as_ptr() as usize)?;
        if (len as usize) < size_of::<VS_FIXEDFILEINFO>()
            || offset.checked_add(size_of::<VS_FIXEDFILEINFO>())? > bytes.len()
        {
            return None;
        }
        let version = unsafe { info.cast::<VS_FIXEDFILEINFO>().read_unaligned() };
        (version.dwSignature == 0xfeef04bd).then_some([
            (version.dwFileVersionMS >> 16) as u16,
            version.dwFileVersionMS as u16,
            (version.dwFileVersionLS >> 16) as u16,
            version.dwFileVersionLS as u16,
        ])
    }

    pub(crate) fn snapshot(&self, size_limit: u64) -> Option<ImageSnapshot> {
        let size = self.file.metadata().ok()?.len();
        if !(1..=size_limit).contains(&size) {
            return None;
        }
        // Open a separate stream while the original prevents writes and deletion.
        let mut reader = scan_windows::open_metadata(&self.path).ok()?;
        if scan_windows::identity(&reader).ok()? != self.id {
            return None;
        }
        let mut hash = Sha256::new();
        let mut block = [0u8; 32 * 1024];
        let mut read_total = 0;
        loop {
            let read = reader.read(&mut block).ok()?;
            if read == 0 {
                break;
            }
            read_total += read as u64;
            if read_total > size {
                return None;
            }
            hash.update(&block[..read]);
        }
        (read_total == size).then(|| ImageSnapshot {
            path: self.path.clone(),
            id: self.id,
            directory_id: self.directory.identity,
            digest: hash.finalize().into(),
        })
    }

    pub(crate) fn matches_process(&self, child: &Child) -> bool {
        self.matches_process_handle(HANDLE(child.as_raw_handle()))
    }

    pub(crate) fn matches_pid(&self, pid: u32) -> bool {
        let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
        else {
            return false;
        };
        // OpenProcess transferred ownership of a new kernel handle.
        let process = unsafe { OwnedHandle::from_raw_handle(handle.0) };
        self.matches_process_handle(HANDLE(process.as_raw_handle()))
    }

    fn matches_process_handle(&self, process: HANDLE) -> bool {
        let mut path = [0u16; 4096];
        let mut len = path.len() as u32;
        // Query a concrete live process handle, never a PID supplied by the model.
        let result = unsafe {
            QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(path.as_mut_ptr()),
                &mut len,
            )
        };
        result.is_ok()
            && path.get(..len as usize).is_some_and(|path| {
                let image = PathBuf::from(std::ffi::OsString::from_wide(path));
                Self::open(&image).is_some_and(|image| {
                    image.id == self.id
                        && image.path == self.path
                        && image.directory.identity == self.directory.identity
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pinned_image_prevents_writes_and_a_later_snapshot_detects_new_bytes() {
        // Use the existing isolated fixture root selected by TEMP on drive D.
        let root = std::env::temp_dir().join(format!(
            "milan-image-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("editor.exe");
        std::fs::write(&path, b"first").unwrap();
        let executable = PinnedExecutable::open(&path).unwrap();
        let before = executable.snapshot(32).unwrap();
        assert!(executable.snapshot(4).is_none());
        assert!(executable.signature().is_none());
        assert!(std::fs::write(&path, b"later").is_err());
        drop(executable);
        std::fs::write(&path, b"later").unwrap();
        let after = PinnedExecutable::open(&path).unwrap().snapshot(32).unwrap();
        assert_eq!(before.id, after.id);
        assert_ne!(before.digest, after.digest);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&root).unwrap();
    }

    #[test]
    #[ignore = "requires the genuine System32 Notepad image and a usable local Windows trust store"]
    fn signed_system_application_is_discovered_without_the_host_pilot_digest() {
        let executable = PinnedExecutable::system_notepad().expect("System32 Notepad");
        let signature = executable.signature().expect("valid local signature");
        assert!(signature.microsoft_windows, "{signature:?}");
        assert!(executable.version().is_some());
        assert!(executable.snapshot(4 * 1024 * 1024).is_some());
    }
}
