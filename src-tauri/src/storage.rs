use crate::{
    domain::{
        AgeSummary, CategorySummary, MetadataDuplicateGroup, ScanEntry, ScanIssue, ScanJob,
        ScanProgress, ScanRequest, ScanResult, ScanScope, ScanStatus,
    },
    file_search, platform,
    scan_limits::*,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tauri::Manager;

// These fixtures share the real process-wide scan quota. Quota tests use their own registry.
#[cfg(all(test, windows))]
pub(crate) static SCAN_FIXTURE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Clone)]
struct JobControl {
    cancel: Arc<AtomicBool>,
    state: Arc<Mutex<ScanJob>>,
    android: bool,
    #[cfg(windows)]
    duplicate_plan: Arc<Mutex<Option<crate::duplicates::Plan>>>,
    #[cfg(windows)]
    duplicate_verification: Arc<crate::duplicates::Verification>,
}
#[derive(Clone)]
enum ScopeTarget {
    #[cfg(windows)]
    Windows(std::path::PathBuf, crate::scan_windows::Identity),
    #[allow(dead_code)]
    AndroidUri(String),
}
struct StorageState {
    scopes: HashMap<String, (ScanScope, ScopeTarget, Instant)>,
    scope_order: VecDeque<String>,
    jobs: HashMap<String, JobControl>,
    order: VecDeque<String>,
    next_id: u64,
}
impl StorageState {
    fn new() -> Self {
        Self {
            scopes: HashMap::new(),
            scope_order: VecDeque::new(),
            jobs: HashMap::new(),
            order: VecDeque::new(),
            next_id: 1,
        }
    }
    fn reserve(&mut self, android: bool) -> Result<(ScanJob, JobControl), String> {
        let active = self
            .jobs
            .values()
            .filter(|c| c.state.lock().map(|j| !terminal(&j.status)).unwrap_or(true))
            .count();
        if active >= MAX_ACTIVE {
            return Err("job_quota".into());
        }
        // Retained jobs include active jobs; never retain more than eight in total.
        while self.jobs.len() >= MAX_HISTORY {
            let index = self
                .order
                .iter()
                .position(|id| {
                    self.jobs
                        .get(id)
                        .is_some_and(|c| c.state.lock().is_ok_and(|j| terminal(&j.status)))
                })
                .ok_or("job_quota")?;
            let id = self.order.remove(index).ok_or("job_quota")?;
            self.jobs.remove(&id);
        }
        let id = format!("scan-{}", self.next_id);
        self.next_id += 1;
        let job = ScanJob {
            job_id: id.clone(),
            status: ScanStatus::Pending,
            progress: empty_progress(),
            result: None,
            error: None,
        };
        let control = JobControl {
            cancel: Arc::new(AtomicBool::new(false)),
            state: Arc::new(Mutex::new(job.clone())),
            android,
            #[cfg(windows)]
            duplicate_plan: Arc::new(Mutex::new(None)),
            #[cfg(windows)]
            duplicate_verification: Arc::new(crate::duplicates::Verification::default()),
        };
        self.order.push_back(id.clone());
        self.jobs.insert(id, control.clone());
        Ok((job, control))
    }

    fn resolve_scope(&self, id: &str) -> Result<(ScanScope, ScopeTarget), String> {
        let (scope, target, at) = self.scopes.get(id).ok_or("invalid_scope")?;
        if at.elapsed() > Duration::from_secs(600) {
            return Err("stale_scope".into());
        }
        Ok((scope.clone(), target.clone()))
    }
}
fn state() -> &'static Mutex<StorageState> {
    static STATE: OnceLock<Mutex<StorageState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(StorageState::new()))
}
fn terminal(status: &ScanStatus) -> bool {
    matches!(
        status,
        ScanStatus::Completed | ScanStatus::Cancelled | ScanStatus::Failed
    )
}
fn empty_progress() -> ScanProgress {
    ScanProgress {
        files_processed: 0,
        directories_processed: 0,
        bytes_known: 0,
        inaccessible_entries: 0,
        unknown_size_entries: 0,
        is_indeterminate: true,
    }
}
pub fn capabilities() -> Vec<String> {
    vec![
        "read_only_scan".into(),
        "bounded_jobs".into(),
        "logical_size_only".into(),
    ]
}

fn insert_scope(target: ScopeTarget, display_name: String) -> Result<ScanScope, String> {
    let mut s = state().lock().map_err(|_| "state_unavailable")?;
    while s.scopes.len() >= MAX_SCOPES {
        if let Some(id) = s.scope_order.pop_front() {
            s.scopes.remove(&id);
        } else {
            return Err("scope_quota".into());
        }
    }
    let epoch = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "clock_unavailable")?
        .as_nanos();
    let id = format!("scope-v2-{}-{epoch}-{}", std::process::id(), s.next_id);
    s.next_id += 1;
    let scope = ScanScope {
        scope_id: id.clone(),
        display_name,
        platform: std::env::consts::OS.into(),
    };
    s.scope_order.push_back(id.clone());
    s.scopes.insert(id, (scope.clone(), target, Instant::now()));
    Ok(scope)
}
#[cfg(windows)]
pub fn register_selected_windows_scope(path: &std::path::Path) -> Result<ScanScope, String> {
    let pinned = crate::scan_windows::pin(path)?;
    insert_scope(
        ScopeTarget::Windows(pinned.path, pinned.identity),
        path.display().to_string(),
    )
}
pub fn register_android_scope(uri: String) -> Result<ScanScope, String> {
    if !cfg!(target_os = "android") || !uri.starts_with("content://") || uri.len() > MAX_PATH {
        return Err("invalid_scope".into());
    }
    insert_scope(ScopeTarget::AndroidUri(uri), "SAF".into())
}
pub fn start_scan(request: ScanRequest, app: Option<tauri::AppHandle>) -> Result<ScanJob, String> {
    if request.top_n == 0 || request.top_n > MAX_TOP_N {
        return Err("invalid_top_n".into());
    }
    let search = request
        .search
        .map(file_search::Query::validate)
        .transpose()?;
    let (scope, target, job, control) = {
        let mut s = state().lock().map_err(|_| "state_unavailable")?;
        let (scope, target) = s.resolve_scope(&request.scope_id)?;
        let (job, control) = s.reserve(matches!(target, ScopeTarget::AndroidUri(_)))?;
        (scope, target, job, control)
    };
    if control.android {
        let prepared = app
            .as_ref()
            .ok_or_else(|| "bridge_unavailable".to_string())
            .and_then(|a| platform::prepare_android_storage_scan(a, &job.job_id));
        if let Err(e) = prepared {
            fail(&control, &e);
            return Err(e);
        }
    }
    let id = job.job_id.clone();
    let fallback = control.clone();
    let fallback_app = app.clone();
    let spawn = std::thread::Builder::new()
        .name("milan-scan".into())
        .spawn(move || {
            if let Ok(mut j) = control.state.lock()
                && !control.cancel.load(Ordering::Acquire)
            {
                j.status = ScanStatus::Running;
            }
            match target {
                #[cfg(windows)]
                ScopeTarget::Windows(root, identity) => {
                    run_windows(scope, root, identity, request.top_n, search, &control)
                }
                ScopeTarget::AndroidUri(uri) => {
                    let payload = app
                        .as_ref()
                        .ok_or_else(|| "bridge_unavailable".into())
                        .and_then(|a| {
                            platform::scan_android_storage(
                                a,
                                &id,
                                &uri,
                                request.top_n,
                                search.as_ref(),
                            )
                        });
                    finish_android(scope, payload, search.is_some(), &control);
                    if let Some(a) = app.as_ref()
                        && platform::release_android_storage_scan(a, &id).is_err()
                    {
                        fail(&control, "bridge_cleanup_error");
                    }
                }
            }
        });
    if spawn.is_err() {
        fail(&fallback, "worker_unavailable");
        if fallback.android
            && let Some(a) = fallback_app.as_ref()
        {
            platform::release_android_storage_scan(a, &job.job_id)?;
        }
        return Err("worker_unavailable".into());
    }
    Ok(job)
}
fn control(id: &str) -> Result<JobControl, String> {
    state()
        .lock()
        .map_err(|_| "state_unavailable")?
        .jobs
        .get(id)
        .cloned()
        .ok_or_else(|| "invalid_job".into())
}

#[cfg(windows)]
pub fn duplicate_state(id: &str) -> Result<Arc<crate::duplicates::Verification>, String> {
    Ok(control(id)?.duplicate_verification)
}

#[cfg(windows)]
pub fn duplicate_input(
    id: &str,
) -> Result<
    (
        crate::duplicates::Plan,
        Arc<crate::duplicates::Verification>,
        Instant,
    ),
    String,
> {
    let c = control(id)?;
    if !matches!(
        c.state.lock().map_err(|_| "state_unavailable")?.status,
        ScanStatus::Completed
    ) {
        return Err("verification_requires_completed_scan".into());
    }
    let plan = c
        .duplicate_plan
        .lock()
        .map_err(|_| "state_unavailable")?
        .clone()
        .ok_or("no_verifiable_candidates")?;
    let s = state().lock().map_err(|_| "state_unavailable")?;
    s.resolve_scope(plan.scope_id())?;
    let (_, _, created_at) = s.scopes.get(plan.scope_id()).ok_or("invalid_scope")?;
    Ok((
        plan,
        c.duplicate_verification,
        *created_at + Duration::from_secs(600),
    ))
}
pub fn get_job(id: &str, app: Option<&tauri::AppHandle>) -> Result<ScanJob, String> {
    let c = control(id)?;
    let current = c.state.lock().map_err(|_| "state_unavailable")?.clone();
    if c.android
        && !terminal(&current.status)
        && let Some(a) = app
        && let Some(json) = platform::android_storage_progress(a, id)?
    {
        let progress: ScanProgress = serde_json::from_str(&json).map_err(|_| "invalid_progress")?;
        let mut j = c.state.lock().map_err(|_| "state_unavailable")?;
        if !terminal(&j.status) {
            j.progress = progress;
        }
    }
    let job = c.state.lock().map_err(|_| "state_unavailable")?.clone();
    Ok(job)
}
pub fn cancel_job(id: &str, app: Option<&tauri::AppHandle>) -> Result<ScanJob, String> {
    let c = control(id)?;
    {
        let mut j = c.state.lock().map_err(|_| "state_unavailable")?;
        if terminal(&j.status) {
            return Ok(j.clone());
        }
        c.cancel.store(true, Ordering::Release);
        j.status = ScanStatus::Cancelling;
    }
    if c.android {
        let a = app.ok_or("bridge_unavailable")?;
        // Do not swallow JNI errors; UI can retry cancellation.
        platform::cancel_android_storage_scan(a, id)?;
    }
    get_job(id, None)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StorageSnapshot {
    pub schema_version: u16,
    pub snapshot_id: String,
    pub created_at_ms: u128,
    pub scope_id: String,
    pub files_processed: u64,
    pub directories_processed: u64,
    pub bytes_known: u64,
    pub partial: bool,
    pub categories: Vec<CategorySummary>,
}

const MAX_SNAPSHOTS: usize = 20;
const MAX_SNAPSHOT_HISTORY_BYTES: u64 = 512 * 1024;
// Windows readers keep FILE_SHARE_DELETE disabled. Serialize the app's readers
// with atomic replacement to avoid rejecting a commit because of our own handle.
static SNAPSHOT_IO: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct SnapshotLocation {
    path: std::path::PathBuf,
    #[cfg(windows)]
    pin: Option<crate::scan_windows::PinnedPath>,
}

#[cfg(windows)]
fn drive_d_snapshot_directory(profile: &str) -> Result<Option<std::path::PathBuf>, String> {
    use std::path::PathBuf;
    if profile == "1" {
        return Ok(Some(PathBuf::from(r"D:\MilanTools\milan-data\storage")));
    }
    let Some(id) = profile.strip_prefix("review-") else {
        return Ok(None);
    };
    if id.len() != 32
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err("app_data_unavailable".into());
    }
    Ok(Some(
        PathBuf::from(r"D:\MilanTools\temp")
            .join(format!("milan-ui-{id}"))
            .join("storage"),
    ))
}

fn snapshot_directory(app: &tauri::AppHandle) -> Result<(std::path::PathBuf, bool), String> {
    #[cfg(windows)]
    if let Some(profile) = app.try_state::<crate::desktop_profile::DesktopProfile>() {
        return Ok((profile.storage.path.clone(), true));
    }
    #[cfg(windows)]
    if let Some(directory) =
        drive_d_snapshot_directory(&std::env::var("MILAN_DRIVE_D_PROFILE").unwrap_or_default())?
    {
        return Ok((directory, true));
    }
    app.path()
        .app_data_dir()
        .map(|directory| (directory, false))
        .map_err(|_| "app_data_unavailable".into())
}

fn snapshot_location(app: &tauri::AppHandle) -> Result<SnapshotLocation, String> {
    let (directory, _portable) = snapshot_directory(app)?;
    #[cfg(windows)]
    if _portable {
        let dir = crate::scan_windows::pin(&directory).map_err(|_| "app_data_unavailable")?;
        return Ok(SnapshotLocation {
            path: dir.path.join("storage-snapshots.json"),
            pin: Some(dir),
        });
    }
    Ok(SnapshotLocation {
        path: directory.join("storage-snapshots.json"),
        #[cfg(windows)]
        pin: None,
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotStorageInfo {
    directory: String,
    retention: usize,
    error: Option<String>,
}

pub fn snapshot_storage_info(app: &tauri::AppHandle) -> Result<SnapshotStorageInfo, String> {
    Ok(SnapshotStorageInfo {
        directory: snapshot_directory(app)?.0.to_string_lossy().into_owned(),
        retention: MAX_SNAPSHOTS,
        error: snapshot_history(app).err(),
    })
}

pub fn save_snapshot(app: &tauri::AppHandle, job_id: &str) -> Result<StorageSnapshot, String> {
    let job = get_job(job_id, Some(app))?;
    let result = job.result.ok_or("no_scan_result")?;
    let created_at_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "clock_unavailable")?
        .as_millis();
    let snapshot = StorageSnapshot {
        schema_version: 2,
        snapshot_id: format!("snapshot-{created_at_ms}-{job_id}"),
        created_at_ms,
        scope_id: result.scope.scope_id,
        files_processed: result.progress.files_processed,
        directories_processed: result.progress.directories_processed,
        bytes_known: result.progress.bytes_known,
        partial: result.partial,
        categories: result.categories,
    };
    let _write = SNAPSHOT_IO
        .lock()
        .map_err(|_| "snapshot_storage_unavailable")?;
    let location = snapshot_location(app)?;
    let mut history = read_snapshot_history(&location.path)?;
    let job_suffix = format!("-{job_id}");
    if let Some(existing) = history.iter().find(|entry| {
        entry.scope_id == snapshot.scope_id && entry.snapshot_id.ends_with(&job_suffix)
    }) {
        return Ok(existing.clone());
    }
    history.push(snapshot.clone());
    if history.len() > MAX_SNAPSHOTS {
        history.drain(..history.len() - MAX_SNAPSHOTS);
    }
    let text = serde_json::to_vec(&history).map_err(|_| "snapshot_encode_error")?;
    write_snapshot_file(&location, &text)?;
    Ok(snapshot)
}

fn read_snapshot_history(path: &std::path::Path) -> Result<Vec<StorageSnapshot>, String> {
    #[cfg(windows)]
    let data = {
        use std::io::Read;
        match std::fs::symlink_metadata(path) {
            Ok(_) => {
                let file = crate::scan_windows::open_read_handle(path)
                    .map_err(|error| snapshot_io_error("snapshot_read_error", error))?;
                crate::scan_windows::check_attributes(&file)
                    .map_err(|_| "snapshot_unsafe_history")?;
                if !crate::scan_windows::single_link(&file).unwrap_or(false) {
                    return Err("snapshot_read_error".into());
                }
                let mut bytes = Vec::new();
                file.take(MAX_SNAPSHOT_HISTORY_BYTES + 1)
                    .read_to_end(&mut bytes)
                    .map(|_| bytes)
            }
            Err(error) => Err(error),
        }
    };
    #[cfg(not(windows))]
    let data = {
        use std::io::Read;
        std::fs::File::open(path).and_then(|file| {
            let mut bytes = Vec::new();
            file.take(MAX_SNAPSHOT_HISTORY_BYTES + 1)
                .read_to_end(&mut bytes)
                .map(|_| bytes)
        })
    };
    match data {
        Ok(bytes) => {
            if bytes.len() as u64 > MAX_SNAPSHOT_HISTORY_BYTES {
                return Err("snapshot_history_overflow".into());
            }
            let history: Vec<StorageSnapshot> =
                serde_json::from_slice(&bytes).map_err(|_| "snapshot_decode_error")?;
            validate_snapshot_history(&history)?;
            Ok(history)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(snapshot_io_error("snapshot_read_error", error)),
    }
}

#[cfg(windows)]
fn commit_snapshot_file(
    temp: &std::path::Path,
    destination: &std::path::Path,
) -> Result<(), String> {
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt};
    use windows::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };

    let source: Vec<u16> = OsStr::new(temp)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let target: Vec<u16> = OsStr::new(destination)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // Replace the app-owned history file atomically; do not remove it first.
    unsafe {
        MoveFileExW(
            windows::core::PCWSTR::from_raw(source.as_ptr()),
            windows::core::PCWSTR::from_raw(target.as_ptr()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    }
    .map_err(|error| {
        snapshot_io_error(
            "snapshot_commit_error",
            std::io::Error::from_raw_os_error(error.code().0 & 0xffff),
        )
    })
}

#[cfg(windows)]
fn commit_pinned_history(file: &std::fs::File) -> Result<(), String> {
    use std::{
        mem::{offset_of, size_of},
        os::windows::io::AsRawHandle,
    };
    use windows::Win32::{
        Foundation::{HANDLE, NTSTATUS, RtlNtStatusToDosError},
        Storage::FileSystem::FILE_RENAME_INFO,
    };

    #[repr(C)]
    struct IoStatusBlock {
        status_or_pointer: usize,
        information: usize,
    }

    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtSetInformationFile(
            file: HANDLE,
            result: *mut IoStatusBlock,
            buffer: *const std::ffi::c_void,
            size: u32,
            class: u32,
        ) -> NTSTATUS;
    }

    const FILE_RENAME_INFORMATION: u32 = 10;
    #[repr(C)]
    struct RenameInfo {
        replace: u32,
        root: HANDLE,
        name_len: u32,
        name: [u16; crate::scan_limits::MAX_PATH + 1],
    }
    const _: () = assert!(offset_of!(RenameInfo, name) == offset_of!(FILE_RENAME_INFO, FileName));
    let name = "storage-snapshots.json".encode_utf16().collect::<Vec<_>>();
    let mut info = RenameInfo {
        replace: 1,
        root: HANDLE::default(),
        name_len: 0,
        name: [0; crate::scan_limits::MAX_PATH + 1],
    };
    if name.len() >= info.name.len() {
        return Err("snapshot_commit_error".into());
    }
    info.name[..name.len()].copy_from_slice(&name);
    info.name_len = (name.len() * size_of::<u16>()) as u32;
    let mut result = IoStatusBlock {
        status_or_pointer: 0,
        information: 0,
    };
    // SAFETY: the synchronous CREATE_NEW source has DELETE access. The native
    // simple-name form with a null root renames within the pinned source parent.
    let status = unsafe {
        NtSetInformationFile(
            HANDLE(file.as_raw_handle()),
            &mut result,
            (&raw const info).cast(),
            size_of::<RenameInfo>() as u32,
            FILE_RENAME_INFORMATION,
        )
    };
    if status.0 == 0 {
        return Ok(());
    }
    // SAFETY: translates the NTSTATUS value and does not access a handle or buffer.
    let error = unsafe { RtlNtStatusToDosError(status) };
    Err(snapshot_io_error(
        "snapshot_commit_error",
        std::io::Error::from_raw_os_error(error as i32),
    ))
}

#[cfg(not(windows))]
fn commit_snapshot_file(
    temp: &std::path::Path,
    destination: &std::path::Path,
) -> Result<(), String> {
    std::fs::rename(temp, destination)
        .map_err(|error| snapshot_io_error("snapshot_commit_error", error))
}

fn snapshot_io_error(stage: &str, error: std::io::Error) -> String {
    use std::io::ErrorKind;
    let reason = match error.kind() {
        ErrorKind::StorageFull => "space",
        ErrorKind::PermissionDenied => "permission",
        ErrorKind::AlreadyExists => "occupied",
        ErrorKind::NotFound => "missing",
        _ => "io",
    };
    match error.raw_os_error() {
        Some(code) => format!("{stage}:{reason}:{code}"),
        None => format!("{stage}:{reason}"),
    }
}

fn validate_snapshot_history(history: &[StorageSnapshot]) -> Result<(), String> {
    if history.len() > MAX_SNAPSHOTS {
        return Err("snapshot_history_overflow".into());
    }
    let mut snapshot_ids = std::collections::HashSet::new();
    if history.iter().any(|snapshot| {
        !matches!(snapshot.schema_version, 1 | 2)
            || (snapshot.schema_version == 2 && !snapshot.scope_id.starts_with("scope-v2-"))
            || snapshot.snapshot_id.is_empty()
            || snapshot.scope_id.is_empty()
            || !snapshot_ids.insert(&snapshot.snapshot_id)
            || snapshot
                .categories
                .iter()
                .any(|category| category.category.is_empty())
    }) {
        return Err("snapshot_schema_or_identity_error".into());
    }
    Ok(())
}

pub fn snapshot_history(app: &tauri::AppHandle) -> Result<Vec<StorageSnapshot>, String> {
    let _read = SNAPSHOT_IO
        .lock()
        .map_err(|_| "snapshot_storage_unavailable")?;
    let location = snapshot_location(app)?;
    read_snapshot_history(&location.path)
}

/// Clear only Milan's app-owned aggregate snapshot history through the same
/// atomic replacement path used for normal snapshot commits.
pub fn clear_snapshot_history(app: &tauri::AppHandle) -> Result<(), String> {
    let _write = SNAPSHOT_IO
        .lock()
        .map_err(|_| "snapshot_storage_unavailable")?;
    let location = snapshot_location(app)?;
    write_snapshot_file(&location, b"[]")
}

fn write_snapshot_file(location: &SnapshotLocation, data: &[u8]) -> Result<(), String> {
    use std::{
        io::Write,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = &location.path;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| snapshot_io_error("snapshot_storage_unavailable", error))?;
    }
    let temp = path.with_extension(format!(
        "{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(windows)]
    if location.pin.is_some() {
        use std::os::windows::fs::OpenOptionsExt;
        use windows::Win32::{Foundation::GENERIC_WRITE, Storage::FileSystem::DELETE};
        options
            .access_mode(GENERIC_WRITE.0 | DELETE.0)
            .share_mode(0);
    }
    let mut file = options
        .open(&temp)
        .map_err(|error| snapshot_io_error("snapshot_write_error", error))?;
    file.write_all(data)
        .and_then(|_| file.sync_all())
        .map_err(|error| snapshot_io_error("snapshot_write_error", error))?;
    #[cfg(windows)]
    if location.pin.is_some() {
        return commit_pinned_history(&file);
    }
    drop(file);
    commit_snapshot_file(&temp, path)
}
fn fail(c: &JobControl, error: &str) {
    if let Ok(mut j) = c.state.lock() {
        j.status = ScanStatus::Failed;
        j.error = Some(error.chars().take(128).collect());
    }
}
#[cfg(any(windows, test))]
fn record_error(errors: &mut Vec<ScanIssue>, error: &str) {
    if errors.len() < MAX_ERRORS {
        errors.push(ScanIssue {
            code: error.chars().take(64).collect(),
            relative_path: None,
        });
    } else if let Some(last) = errors.last_mut() {
        *last = ScanIssue {
            code: "errors_truncated".into(),
            relative_path: None,
        };
    }
}
#[cfg(windows)]
fn record_path_error(
    errors: &mut Vec<ScanIssue>,
    code: &str,
    root: &std::path::Path,
    path: &std::path::Path,
) {
    let index = errors.len();
    record_error(errors, code);
    if index < MAX_ERRORS {
        errors[index].relative_path = path
            .strip_prefix(root)
            .ok()
            .map(|r| r.to_string_lossy().chars().take(MAX_PATH).collect());
    }
}

#[cfg(windows)]
fn age_bucket(modified_at_ms: Option<u128>, now_ms: u128) -> &'static str {
    let Some(value) = modified_at_ms else {
        return "unknown";
    };
    let age = now_ms.saturating_sub(value);
    match age {
        0..=604_800_000 => "0-7d",
        604_800_001..=2_592_000_000 => "8-30d",
        2_592_000_001..=7_776_000_000 => "31-90d",
        7_776_000_001..=31_536_000_000 => "91-365d",
        _ => "365d+",
    }
}
#[cfg(any(windows, test))]
fn publish(c: &JobControl, p: &ScanProgress) {
    if let Ok(mut j) = c.state.lock() {
        j.progress = p.clone();
    }
}
#[allow(clippy::too_many_arguments)]
fn finish(
    scope: ScanScope,
    progress: ScanProgress,
    files: Vec<ScanEntry>,
    duplicate_candidates: Vec<MetadataDuplicateGroup>,
    duplicate_candidates_truncated: bool,
    search: Option<file_search::Report>,
    errors: Vec<ScanIssue>,
    cancelled: bool,
    failure: Option<String>,
    c: &JobControl,
) {
    finish_with_analysis(
        scope,
        progress,
        files,
        vec![],
        vec![],
        vec![],
        duplicate_candidates,
        duplicate_candidates_truncated,
        search,
        errors,
        cancelled,
        failure,
        c,
    );
}

#[allow(clippy::too_many_arguments)]
fn finish_with_analysis(
    scope: ScanScope,
    progress: ScanProgress,
    files: Vec<ScanEntry>,
    directories: Vec<ScanEntry>,
    categories: Vec<CategorySummary>,
    ages: Vec<AgeSummary>,
    duplicate_candidates: Vec<MetadataDuplicateGroup>,
    duplicate_candidates_truncated: bool,
    search: Option<file_search::Report>,
    errors: Vec<ScanIssue>,
    cancelled: bool,
    failure: Option<String>,
    c: &JobControl,
) {
    let result = ScanResult {
        scope,
        progress: progress.clone(),
        largest_files: files,
        largest_directories: directories,
        categories,
        ages,
        duplicate_candidates,
        duplicate_candidates_truncated,
        search,
        partial: cancelled
            || failure.is_some()
            || !errors.is_empty()
            || progress.inaccessible_entries > 0
            || progress.unknown_size_entries > 0,
        errors,
    };
    if let Ok(mut j) = c.state.lock() {
        j.progress = progress;
        j.result = Some(result);
        j.error = failure;
        j.status = if j.error.is_some() {
            ScanStatus::Failed
        } else if cancelled {
            ScanStatus::Cancelled
        } else {
            ScanStatus::Completed
        };
    }
}

#[cfg(any(windows, test))]
struct DuplicateTracker {
    groups: HashMap<u64, Vec<ScanEntry>>,
    entries: usize,
    truncated: bool,
}

#[cfg(any(windows, test))]
impl DuplicateTracker {
    fn new() -> Self {
        Self {
            groups: HashMap::new(),
            entries: 0,
            truncated: false,
        }
    }

    fn observe(&mut self, entry: ScanEntry) -> bool {
        let Some(size) = entry.size_bytes else {
            return false;
        };
        if size == 0 || self.entries >= MAX_DUPLICATE_ENTRIES {
            if self.entries >= MAX_DUPLICATE_ENTRIES {
                self.truncated = true;
            }
            return false;
        }
        if !self.groups.contains_key(&size) && self.groups.len() >= MAX_DUPLICATE_BUCKETS {
            self.truncated = true;
            return false;
        }
        let group = self.groups.entry(size).or_default();
        group.push(entry);
        self.entries += 1;
        true
    }

    fn finish(mut self) -> (Vec<MetadataDuplicateGroup>, bool) {
        let mut groups: Vec<_> = self
            .groups
            .drain()
            .filter_map(|(size, entries)| (entries.len() > 1).then_some((size, entries)))
            .collect();
        groups.sort_by(|(left_size, left), (right_size, right)| {
            right_size
                .saturating_mul(right.len().saturating_sub(1) as u64)
                .cmp(&left_size.saturating_mul(left.len().saturating_sub(1) as u64))
                .then_with(|| right_size.cmp(left_size))
        });
        let truncated = self.truncated || groups.len() > MAX_DUPLICATE_GROUPS;
        groups.truncate(MAX_DUPLICATE_GROUPS);
        (
            groups
                .into_iter()
                .map(|(logical_size_bytes, entries)| MetadataDuplicateGroup {
                    logical_size_bytes,
                    entries,
                    content_hash_verified: false,
                })
                .collect(),
            truncated,
        )
    }
}
#[cfg(windows)]
fn run_windows(
    scope: ScanScope,
    root: std::path::PathBuf,
    expected: crate::scan_windows::Identity,
    top_n: usize,
    search: Option<file_search::Query>,
    c: &JobControl,
) {
    use crate::scan_windows::{open_metadata, pin};
    let root_guard = match pin(&root) {
        Ok(g) if g.identity == expected => g,
        _ => {
            fail(c, "stale_or_unsafe_scope");
            return;
        }
    };
    let mut p = empty_progress();
    let mut errors = Vec::new();
    let mut top = Vec::<(Option<u64>, String, Option<String>, Option<u128>)>::new();
    let mut pending = vec![root_guard.path.clone()];
    let mut last = Instant::now();
    let mut quota = false;
    let mut root_failed = false;
    let mut visited = 0u64;
    let mut categories = std::collections::HashMap::<String, (u64, u64)>::new();
    let mut ages = std::collections::HashMap::<String, (u64, u64)>::new();
    let mut directory_sizes = std::collections::HashMap::<String, u64>::new();
    let mut duplicate_tracker = DuplicateTracker::new();
    let mut search = search.map(file_search::Collector::new);
    let mut content_candidates = Vec::new();
    let mut content_limited = false;
    let scan_now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    while let Some(path) = pending.pop() {
        if c.cancel.load(Ordering::Acquire) || quota {
            break;
        }
        // Re-pin every ancestor while root_guard stays alive. Never enumerate an unpinned path.
        let dir_guard = match pin(&path) {
            Ok(g) if g.path.starts_with(&root_guard.path) => g,
            _ => {
                p.inaccessible_entries += 1;
                record_path_error(
                    &mut errors,
                    "unsafe_or_inaccessible_directory",
                    &root_guard.path,
                    &path,
                );
                continue;
            }
        };
        let entries = match std::fs::read_dir(&dir_guard.path) {
            Ok(e) => e,
            Err(_) => {
                root_failed |= path == root_guard.path;
                p.inaccessible_entries += 1;
                record_path_error(
                    &mut errors,
                    "inaccessible_directory",
                    &root_guard.path,
                    &path,
                );
                continue;
            }
        };
        p.directories_processed += 1;
        if p.directories_processed == 1 || last.elapsed() >= Duration::from_millis(100) {
            publish(c, &p);
            last = Instant::now();
        }
        for entry in entries {
            if c.cancel.load(Ordering::Acquire) {
                break;
            }
            if visited >= MAX_ENTRIES {
                quota = true;
                record_error(&mut errors, "entry_quota");
                break;
            }
            visited += 1;
            let entry = match entry {
                Ok(e) => e,
                Err(_) => {
                    p.inaccessible_entries += 1;
                    record_error(&mut errors, "inaccessible_entry");
                    continue;
                }
            };
            let path = entry.path();
            if path.as_os_str().len() > MAX_PATH {
                p.inaccessible_entries += 1;
                record_path_error(&mut errors, "path_quota", &root_guard.path, &path);
                continue;
            }
            let file = match open_metadata(&path) {
                Ok(f) => f,
                Err(e) => {
                    p.inaccessible_entries += 1;
                    record_path_error(&mut errors, &e, &root_guard.path, &path);
                    continue;
                }
            };
            let meta = match file.metadata() {
                Ok(m) => m,
                Err(_) => {
                    p.inaccessible_entries += 1;
                    record_path_error(&mut errors, "metadata_error", &root_guard.path, &path);
                    continue;
                }
            };
            if meta.is_dir() {
                if !push_bounded(&mut pending, path.clone(), MAX_PENDING) {
                    p.inaccessible_entries += 1;
                    record_path_error(&mut errors, "queue_quota", &root_guard.path, &path);
                }
            } else if meta.is_file() {
                p.files_processed += 1;
                let size = meta.len();
                p.bytes_known = match p.bytes_known.checked_add(size) {
                    Some(total) => total,
                    None => {
                        record_path_error(&mut errors, "size_overflow", &root_guard.path, &path);
                        u64::MAX
                    }
                };
                let relative_path = match path.strip_prefix(&root_guard.path) {
                    Ok(r) => r,
                    Err(_) => {
                        record_error(&mut errors, "scope_escape");
                        continue;
                    }
                };
                let relative = relative_path.to_string_lossy().into_owned();
                let modified_at_ms = meta
                    .modified()
                    .ok()
                    .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_millis());
                let ext = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(str::to_ascii_lowercase);
                let category = file_search::category(ext.as_deref()).to_string();
                let observed = ScanEntry {
                    relative_path: relative.clone(),
                    is_directory: false,
                    size_bytes: Some(size),
                    category: Some(category.clone()),
                    modified_at_ms,
                };
                if let Some(search) = &mut search {
                    let filename = path
                        .file_name()
                        .map(|name| name.to_string_lossy())
                        .unwrap_or_default();
                    search.observe(&observed, &filename, ext.as_deref());
                }
                let tracked = duplicate_tracker.observe(observed);
                if tracked {
                    match crate::duplicates::Candidate::observe(relative_path, &file, &meta) {
                        Some(candidate) => content_candidates.push(candidate),
                        None => content_limited = true,
                    }
                }
                let entry = categories.entry(category.clone()).or_default();
                entry.0 = entry.0.saturating_add(1);
                entry.1 = entry.1.saturating_add(size);
                let age = age_bucket(modified_at_ms, scan_now_ms).to_string();
                let age_entry = ages.entry(age).or_default();
                age_entry.0 = age_entry.0.saturating_add(1);
                age_entry.1 = age_entry.1.saturating_add(size);
                let mut parent = std::path::Path::new(&relative).parent();
                while let Some(value) = parent.filter(|path| !path.as_os_str().is_empty()) {
                    let total = directory_sizes
                        .entry(value.to_string_lossy().into_owned())
                        .or_default();
                    *total = total.saturating_add(size);
                    parent = value.parent();
                }
                retain_largest(
                    &mut top,
                    (Some(size), relative, Some(category), modified_at_ms),
                    top_n,
                );
            }
            if last.elapsed() >= Duration::from_millis(100) {
                publish(c, &p);
                last = Instant::now();
            }
        }
    }
    let files = top
        .into_iter()
        .map(
            |(size_bytes, relative_path, category, modified_at_ms)| ScanEntry {
                relative_path,
                is_directory: false,
                size_bytes,
                category,
                modified_at_ms,
            },
        )
        .collect();
    let mut directory_top = Vec::new();
    for (path, size) in directory_sizes {
        retain_largest(&mut directory_top, (Some(size), path), top_n);
    }
    let directories = directory_top
        .into_iter()
        .map(|(size_bytes, relative_path)| ScanEntry {
            relative_path,
            is_directory: true,
            size_bytes,
            category: None,
            modified_at_ms: None,
        })
        .collect();
    let categories = categories
        .into_iter()
        .map(|(category, (file_count, logical_bytes))| CategorySummary {
            category,
            file_count,
            logical_bytes,
        })
        .collect();
    let ages = ages
        .into_iter()
        .map(|(bucket, (file_count, logical_bytes))| AgeSummary {
            bucket,
            file_count,
            logical_bytes,
        })
        .collect();
    let (duplicate_candidates, duplicate_candidates_truncated) = duplicate_tracker.finish();
    if let Ok(mut slot) = c.duplicate_plan.lock() {
        *slot = crate::duplicates::Plan::new(
            scope.clone(),
            root_guard.path.clone(),
            root_guard.identity,
            content_candidates,
            content_limited || duplicate_candidates_truncated || !errors.is_empty(),
        );
    }
    finish_with_analysis(
        scope,
        p,
        files,
        directories,
        categories,
        ages,
        duplicate_candidates,
        duplicate_candidates_truncated,
        search.map(file_search::Collector::finish),
        errors,
        c.cancel.load(Ordering::Acquire),
        root_failed.then(|| "permission_denied".into()),
        c,
    );
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AndroidPayload {
    progress: ScanProgress,
    largest_files: Vec<ScanEntry>,
    #[serde(default)]
    duplicate_candidates: Vec<MetadataDuplicateGroup>,
    #[serde(default)]
    duplicate_candidates_truncated: bool,
    #[serde(default)]
    search: Option<file_search::Report>,
    errors: Vec<ScanIssue>,
    cancelled: bool,
    failure: Option<String>,
}
fn finish_android(
    scope: ScanScope,
    payload: Result<String, String>,
    searched: bool,
    c: &JobControl,
) {
    match payload.and_then(|text| {
        if text.len() > 2_000_000 {
            return Err("payload_quota".into());
        }
        serde_json::from_str::<AndroidPayload>(&text).map_err(|_| "invalid_provider_result".into())
    }) {
        Ok(p)
            if p.largest_files.len() <= MAX_TOP_N
                && p.errors.len() <= MAX_ERRORS
                && p.search.is_some() == searched
                && p.search.as_ref().is_none_or(|report| {
                    report.entries.len() <= file_search::RESULT_LIMIT
                        && report.matched >= report.entries.len() as u64
                        && report.matched.saturating_add(report.unknown_metadata)
                            <= p.progress.files_processed
                }) =>
        {
            finish(
                scope,
                p.progress,
                p.largest_files,
                p.duplicate_candidates,
                p.duplicate_candidates_truncated,
                p.search,
                p.errors,
                p.cancelled || c.cancel.load(Ordering::Acquire),
                p.failure,
                c,
            )
        }
        Ok(_) => fail(c, "payload_quota"),
        Err(e) => fail(c, &e),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scope() -> ScanScope {
        ScanScope {
            scope_id: "fixture".into(),
            display_name: "fixture".into(),
            platform: "test".into(),
        }
    }
    #[test]
    #[cfg(windows)]
    fn assistant_criteria_reach_the_scoped_scanner_and_preserve_order() {
        use crate::fixture_verification::Fixture;
        let folder = Fixture::new();
        folder.file("eligible-z.pdf", &[1; 40]);
        folder.file("eligible-a.pdf", &[2; 30]);
        folder.file("eligible-small.txt", &[3; 35]);
        folder.file("eligible-too-small.pdf", &[4; 20]);
        folder.file("eligible-too-large.pdf", &[4; 60]);
        let sibling = Fixture::new();
        sibling.file("outside.pdf", &[5; 50]);
        let query = crate::file_search::intent::prepare(
            "Tìm tệp PDF lớn hơn 20 byte nhỏ hơn 60 byte sắp theo tên",
            0,
        )
        .unwrap()
        .unwrap();
        let root = folder.root().to_owned();
        let pin = crate::scan_windows::pin(&root).unwrap();
        let (_, control) = StorageState::new().reserve(false).unwrap();
        run_windows(scope(), root, pin.identity, 20, Some(query), &control);
        let state = control.state.lock().unwrap();
        assert!(matches!(state.status, ScanStatus::Completed));
        let result = state.result.as_ref().unwrap();
        assert!(!result.partial);
        let search = result.search.as_ref().unwrap();
        assert_eq!(search.matched, 2);
        assert_eq!(
            search
                .entries
                .iter()
                .map(|file| file.relative_path.as_str())
                .collect::<Vec<_>>(),
            ["eligible-a.pdf", "eligible-z.pdf"],
        );
    }
    #[test]
    fn metadata_duplicate_tracker_only_reports_unverified_same_size_candidates() {
        let mut tracker = DuplicateTracker::new();
        for (path, size) in [
            ("a.bin", 10),
            ("b.bin", 10),
            ("single.bin", 20),
            ("empty", 0),
        ] {
            tracker.observe(ScanEntry {
                relative_path: path.into(),
                is_directory: false,
                size_bytes: Some(size),
                category: None,
                modified_at_ms: None,
            });
        }
        let (groups, truncated) = tracker.finish();
        assert!(!truncated);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].logical_size_bytes, 10);
        assert_eq!(groups[0].entries.len(), 2);
        assert!(!groups[0].content_hash_verified);
    }
    fn snapshot(schema_version: u16, snapshot_id: &str) -> StorageSnapshot {
        StorageSnapshot {
            schema_version,
            snapshot_id: snapshot_id.into(),
            created_at_ms: 1,
            scope_id: "scope-1".into(),
            files_processed: 1,
            directories_processed: 1,
            bytes_known: 1,
            partial: false,
            categories: vec![],
        }
    }
    #[test]
    fn snapshot_history_rejects_unknown_schema_and_invalid_identity() {
        assert!(validate_snapshot_history(&[snapshot(1, "ok")]).is_ok());
        let mut current = snapshot(2, "current");
        current.scope_id = "scope-v2-123-1700000000000000000-1".into();
        assert!(validate_snapshot_history(&[snapshot(1, "legacy"), current]).is_ok());
        assert!(validate_snapshot_history(&[snapshot(3, "future")]).is_err());
        assert_eq!(
            validate_snapshot_history(&[snapshot(2, "future")]).unwrap_err(),
            "snapshot_schema_or_identity_error"
        );
        assert_eq!(
            validate_snapshot_history(&[snapshot(1, "")]).unwrap_err(),
            "snapshot_schema_or_identity_error"
        );
        let too_many = vec![snapshot(1, "ok"); MAX_SNAPSHOTS + 1];
        assert_eq!(
            validate_snapshot_history(&too_many).unwrap_err(),
            "snapshot_history_overflow"
        );
        assert_eq!(
            validate_snapshot_history(&[snapshot(1, "same"), snapshot(1, "same")]).unwrap_err(),
            "snapshot_schema_or_identity_error"
        );
    }
    #[test]
    fn quotas_and_independent_cancellation() {
        let mut s = StorageState::new();
        let (_, a) = s.reserve(false).unwrap();
        let (_, b) = s.reserve(false).unwrap();
        assert!(s.reserve(false).is_err());
        a.cancel.store(true, Ordering::Release);
        assert!(!b.cancel.load(Ordering::Acquire));
        fail(&a, "fixture");
        fail(&b, "fixture");
        for _ in 0..40 {
            let (_, c) = s.reserve(false).unwrap();
            fail(&c, "fixture");
            assert!(s.jobs.len() <= MAX_HISTORY);
        }
    }
    #[test]
    fn errors_and_progress_are_bounded_and_observable_before_terminal() {
        let (_, c) = StorageState::new().reserve(false).unwrap();
        let mut errors = vec![];
        for _ in 0..1000 {
            record_error(&mut errors, &"a".repeat(500));
        }
        assert_eq!(errors.len(), MAX_ERRORS);
        assert_eq!(errors[0].code.len(), 64);
        assert_eq!(errors.last().unwrap().code, "errors_truncated");
        let mut p = empty_progress();
        p.files_processed = 42;
        publish(&c, &p);
        assert_eq!(c.state.lock().unwrap().progress.files_processed, 42);
        assert!(!terminal(&c.state.lock().unwrap().status));
        finish(
            scope(),
            p,
            vec![],
            vec![],
            false,
            None,
            errors,
            true,
            None,
            &c,
        );
        let j = c.state.lock().unwrap();
        assert!(matches!(j.status, ScanStatus::Cancelled));
        assert!(j.result.as_ref().unwrap().partial);
    }
    #[test]
    fn revoked_permission_cannot_be_success() {
        let (_, c) = StorageState::new().reserve(true).unwrap();
        let json = r#"{"progress":{"filesProcessed":0,"directoriesProcessed":0,"bytesKnown":0,"inaccessibleEntries":1,"unknownSizeEntries":0,"isIndeterminate":true},"largestFiles":[],"errors":[{"code":"permission_denied","relativePath":null}],"cancelled":false,"failure":"permission_denied"}"#;
        finish_android(scope(), Ok(json.into()), false, &c);
        assert!(matches!(c.state.lock().unwrap().status, ScanStatus::Failed));
    }
    #[test]
    fn invalid_scope_and_unknown_request_fields_rejected() {
        assert!(
            start_scan(
                ScanRequest {
                    search: None,
                    scope_id: "missing".into(),
                    top_n: 20
                },
                None
            )
            .is_err()
        );
        assert!(
            serde_json::from_str::<ScanRequest>(r#"{"scopeId":"x","topN":2,"path":"outside"}"#)
                .is_err()
        );
        #[cfg(windows)]
        assert!(register_selected_windows_scope(std::path::Path::new("relative")).is_err());
    }
    #[test]
    fn scope_expiry_is_enforced_without_opening_a_provider() {
        let mut s = StorageState::new();
        let record = scope();
        s.scopes.insert(
            record.scope_id.clone(),
            (
                record,
                ScopeTarget::AndroidUri("content://fixture".into()),
                Instant::now() - Duration::from_secs(601),
            ),
        );
        assert!(matches!(s.resolve_scope("fixture"), Err(e) if e == "stale_scope"));
        assert!(matches!(s.resolve_scope("missing"), Err(e) if e == "invalid_scope"));
    }
    #[test]
    fn concurrent_reservations_cannot_exceed_worker_quota() {
        let shared = Arc::new(Mutex::new(StorageState::new()));
        let start = Arc::new(std::sync::Barrier::new(12));
        let workers: Vec<_> = (0..12)
            .map(|_| {
                let shared = shared.clone();
                let start = start.clone();
                std::thread::spawn(move || {
                    start.wait();
                    shared.lock().unwrap().reserve(false).is_ok()
                })
            })
            .collect();
        let accepted = workers
            .into_iter()
            .filter_map(|worker| worker.join().ok())
            .filter(|ok| *ok)
            .count();
        assert_eq!(accepted, MAX_ACTIVE);
        assert_eq!(shared.lock().unwrap().jobs.len(), MAX_ACTIVE);
    }
    #[test]
    #[cfg(windows)]
    fn snapshot_commit_replaces_existing_app_owned_file() {
        let root = std::env::temp_dir().join(format!(
            "milan-snapshot-commit-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let destination = root.join("storage-snapshots.json");
        let temporary = root.join("storage-snapshots.json.tmp");
        std::fs::write(&temporary, b"first").unwrap();
        commit_snapshot_file(&temporary, &destination).unwrap();
        std::fs::write(&temporary, b"second").unwrap();
        commit_snapshot_file(&temporary, &destination).unwrap();
        assert_eq!(std::fs::read(&destination).unwrap(), b"second");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[cfg(windows)]
    fn review_profile_is_fixed_to_an_isolated_storage_directory() {
        let good = drive_d_snapshot_directory("review-0123456789abcdef0123456789abcdef")
            .unwrap()
            .unwrap();
        assert_eq!(
            good,
            std::path::Path::new(
                r"D:\MilanTools\temp\milan-ui-0123456789abcdef0123456789abcdef\storage"
            )
        );
        assert!(drive_d_snapshot_directory(r"review-..\..\elsewhere").is_err());
        assert!(drive_d_snapshot_directory("review-0123456789ABcdef0123456789abcdef").is_err());
    }

    #[test]
    #[cfg(windows)]
    fn snapshot_commit_reports_a_busy_history_and_retries_on_the_same_volume() {
        let root = std::env::temp_dir().join(format!(
            "milan-history-sharing-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        // A portable DesktopProfile keeps a separate pin for the entire process.
        let profile_pin = crate::scan_windows::pin(&root).unwrap();
        let location = || {
            let pin = crate::scan_windows::pin(&root).unwrap();
            SnapshotLocation {
                path: pin.path.join("storage-snapshots.json"),
                pin: Some(pin),
            }
        };
        let destination = location().path;
        let first = serde_json::to_vec(&[snapshot(1, "first")]).unwrap();
        let second = serde_json::to_vec(&[snapshot(1, "second")]).unwrap();
        write_snapshot_file(&location(), &first).unwrap();
        let reader = crate::scan_windows::open_metadata(&destination).unwrap();
        let error = write_snapshot_file(&location(), &second).unwrap_err();
        assert!(error.starts_with("snapshot_commit_error:"), "{error}");
        assert!(error.ends_with(":5") || error.ends_with(":32"), "{error}");
        eprintln!("snapshot fixture atomic replacement while a read handle is open: {error}");
        assert_eq!(
            read_snapshot_history(&destination).unwrap()[0].snapshot_id,
            "first"
        );
        drop(reader);
        write_snapshot_file(&location(), &second).unwrap();
        assert_eq!(
            read_snapshot_history(&destination).unwrap()[0].snapshot_id,
            "second"
        );
        drop(profile_pin);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    #[cfg(windows)]
    fn fixture_completes_without_mutation_or_silent_timeout() {
        let _scan = SCAN_FIXTURE_LOCK.lock().unwrap();
        let fixture_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .join(".milan-test-temp")
            .join("fixtures");
        std::fs::create_dir_all(&fixture_root).unwrap();
        let root = fixture_root.join(format!(
            "milan-remediation-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(root.join("Unicode-越南")).unwrap();
        std::fs::write(root.join("Unicode-越南/data.txt"), b"milan").unwrap();
        std::fs::write(root.join("Unicode-越南/data-copy.txt"), b"milan").unwrap();
        let scope = register_selected_windows_scope(&root).unwrap();
        let job = start_scan(
            ScanRequest {
                search: None,
                scope_id: scope.scope_id,
                top_n: 20,
            },
            None,
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        let result = loop {
            let j = get_job(&job.job_id, None).unwrap();
            if terminal(&j.status) {
                break j;
            }
            assert!(Instant::now() < deadline, "fixture scan timed out");
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(
            matches!(result.status, ScanStatus::Completed),
            "{:?}",
            result.error
        );
        let scan_result = result.result.unwrap();
        assert_eq!(scan_result.progress.files_processed, 2);
        assert_eq!(scan_result.duplicate_candidates.len(), 1);
        assert_eq!(scan_result.duplicate_candidates[0].entries.len(), 2);
        assert!(!scan_result.duplicate_candidates[0].content_hash_verified);
        assert_eq!(
            std::fs::read(root.join("Unicode-越南/data.txt")).unwrap(),
            b"milan"
        );
        // Isolated fixture only. Retained on assertion failure for diagnosis.
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[cfg(windows)]
    fn scoped_search_finds_a_small_nested_file_beyond_the_largest_sample() {
        let _scan = SCAN_FIXTURE_LOCK.lock().unwrap();
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let fixture =
            std::env::temp_dir().join(format!("milan-search-{}-{nonce}", std::process::id()));
        let root = fixture.join("scope");
        std::fs::create_dir_all(root.join("nested")).unwrap();
        std::fs::write(root.join("large.bin"), [0; 256]).unwrap();
        std::fs::write(root.join("nested/Báo cáo.PDF"), [1; 10]).unwrap();
        std::fs::write(fixture.join("Báo cáo.pdf"), [1; 20]).unwrap();
        let scope = register_selected_windows_scope(&root).unwrap();
        let search = serde_json::from_str(
            r#"{"nameContains":"BÁO CÁO","kind":"documents","minBytes":5,"maxBytes":100}"#,
        )
        .unwrap();
        let job = start_scan(
            ScanRequest {
                scope_id: scope.scope_id,
                top_n: 1,
                search: Some(search),
            },
            None,
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        let result = loop {
            let job = get_job(&job.job_id, None).unwrap();
            if terminal(&job.status) {
                assert!(
                    matches!(job.status, ScanStatus::Completed),
                    "{:?}",
                    job.error
                );
                break job.result.unwrap();
            }
            assert!(Instant::now() < deadline, "fixture search timed out");
            std::thread::sleep(Duration::from_millis(10));
        };
        assert_eq!(result.largest_files[0].relative_path, "large.bin");
        let report = result.search.unwrap();
        assert_eq!(report.matched, 1);
        assert_eq!(report.entries[0].relative_path, r"nested\Báo cáo.PDF");
        assert_eq!(
            std::fs::read(root.join("nested/Báo cáo.PDF")).unwrap(),
            [1; 10]
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }
}
