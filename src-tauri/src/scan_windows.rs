//! Local-drive, metadata-only handles. Unsupported namespaces fail closed.
//! Ancestors stay pinned without WRITE/DELETE sharing during path-based enumeration.
//! This is not a snapshot and does not protect against a kernel/privileged adversary.
use std::os::windows::{
    fs::{MetadataExt, OpenOptionsExt},
    io::AsRawHandle,
};
use std::{
    fs::File,
    path::{Component, Path, PathBuf, Prefix},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity(pub u32, pub u64);

#[repr(C)]
#[derive(Default)]
struct HandleInfo {
    attributes: u32,
    creation: [u32; 2],
    access: [u32; 2],
    write: [u32; 2],
    volume: u32,
    size_high: u32,
    size_low: u32,
    links: u32,
    index_high: u32,
    index_low: u32,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetFileInformationByHandle(handle: *mut std::ffi::c_void, info: *mut HandleInfo) -> i32;
    fn GetDriveTypeW(root: *const u16) -> u32;
}

pub struct PinnedPath {
    handles: Vec<File>,
    pub path: PathBuf,
    pub identity: Identity,
}

pub fn open_metadata(path: &Path) -> Result<File, String> {
    let file = open_read_handle(path).map_err(|_| "inaccessible_entry".to_string())?;
    check_attributes(&file)?;
    Ok(file)
}

pub(crate) fn open_read_handle(path: &Path) -> std::io::Result<File> {
    open_shared_directory_handle(path, 1)
}

fn open_shared_directory_handle(path: &Path, share_mode: u32) -> std::io::Result<File> {
    std::fs::OpenOptions::new()
        // READ_ATTRIBUTES alone does not participate in Windows sharing checks.
        // Request READ_DATA/LIST_DIRECTORY to enforce the share lock, but never read content.
        .access_mode(0x81)
        .share_mode(share_mode)
        .custom_flags(0x00200000 | 0x02000000) // OPEN_REPARSE_POINT | BACKUP_SEMANTICS
        .open(path)
}

impl PinnedPath {
    /// Only used after Milan has created and opened a private history temp file.
    /// The ancestor pins and the leaf's no-delete protection stay in force.
    pub(crate) fn allow_history_commit(&mut self) -> Result<(), String> {
        let handle = open_shared_directory_handle(&self.path, 1 | 2)
            .map_err(|_| "app_data_unavailable".to_string())?;
        check_attributes(&handle)?;
        if !handle.metadata().map_err(|_| "metadata_error")?.is_dir()
            || identity(&handle)? != self.identity
        {
            return Err("app_data_unavailable".into());
        }
        *self.handles.last_mut().ok_or("app_data_unavailable")? = handle;
        Ok(())
    }
}

pub fn check_attributes(file: &File) -> Result<(), String> {
    let attributes = file
        .metadata()
        .map_err(|_| "metadata_error")?
        .file_attributes();
    // Reparse points, offline/cloud placeholders, recall-on-open/data-access.
    if attributes & (0x400 | 0x1000 | 0x40000 | 0x400000) != 0 {
        return Err("unsafe_link_or_placeholder".into());
    }
    Ok(())
}

fn handle_info(file: &File) -> Result<HandleInfo, String> {
    let mut info = HandleInfo::default();
    // SAFETY: File owns a live Windows HANDLE; info is correctly laid out writable storage.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err("identity_unavailable".into());
    }
    Ok(info)
}

pub fn identity(file: &File) -> Result<Identity, String> {
    let info = handle_info(file)?;
    Ok(Identity(
        info.volume,
        ((info.index_high as u64) << 32) | info.index_low as u64,
    ))
}

pub fn single_link(file: &File) -> Result<bool, String> {
    Ok(handle_info(file)?.links == 1)
}

pub fn pin(path: &Path) -> Result<PinnedPath, String> {
    if path.as_os_str().len() > super::scan_limits::MAX_PATH || !path.is_absolute() {
        return Err("invalid_scope".into());
    }
    let mut current = PathBuf::new();
    let mut handles = Vec::new();
    for component in path.components() {
        match component {
            Component::Prefix(p) => match p.kind() {
                Prefix::Disk(d) | Prefix::VerbatimDisk(d) => {
                    let root: Vec<u16> = format!("{}:\\\0", d as char).encode_utf16().collect();
                    // SAFETY: root is a NUL-terminated UTF-16 drive-root string.
                    // Reject mapped network/unknown drives; this adapter is local-only.
                    if !matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 2 | 3) {
                        return Err("unsupported_scope".into());
                    }
                    current.push(format!("\\\\?\\{}:\\", d as char))
                }
                _ => return Err("unsupported_scope".into()),
            },
            Component::RootDir => {
                let handle = open_metadata(&current)?;
                handles.push(handle);
            }
            Component::Normal(name) => {
                let text = name.to_string_lossy();
                if text.contains(':') || text.ends_with(['.', ' ']) || handles.len() >= 64 {
                    return Err("invalid_scope".into());
                }
                current.push(name);
                let handle = open_metadata(&current)?;
                if !handle.metadata().map_err(|_| "metadata_error")?.is_dir() {
                    return Err("invalid_scope".into());
                }
                handles.push(handle);
            }
            _ => return Err("invalid_scope".into()),
        }
    }
    let id = identity(handles.last().ok_or("invalid_scope")?)?;
    Ok(PinnedPath {
        handles,
        path: current,
        identity: id,
    })
}
