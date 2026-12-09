use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    thread,
};

use serde::Deserialize;

use crate::domain::{
    ScanEntry, ScanJob, ScanProgress, ScanRequest, ScanResult, ScanScope, ScanStatus,
};
use crate::platform;

const MAX_TOP_N: usize = 100;
const MAX_ERRORS: usize = 200;

#[derive(Clone)]
struct JobControl {
    cancel: Arc<std::sync::atomic::AtomicBool>,
    state: Arc<Mutex<ScanJob>>,
}

#[derive(Clone)]
enum ScopeTarget {
    Windows(PathBuf),
    #[allow(dead_code)]
    AndroidUri(String),
}

struct StorageState {
    scopes: HashMap<String, (ScanScope, ScopeTarget)>,
    jobs: HashMap<String, JobControl>,
    next_id: u64,
}

fn state() -> &'static Mutex<StorageState> {
    static STATE: OnceLock<Mutex<StorageState>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(StorageState {
            scopes: HashMap::new(),
            jobs: HashMap::new(),
            next_id: 1,
        })
    })
}

pub fn capabilities() -> Vec<String> {
    vec![
        "register_scope".to_string(),
        "read_only_scan".to_string(),
        "progress_query".to_string(),
        "cancellation".to_string(),
        if cfg!(target_os = "android") {
            "android_saf_pending_runtime_validation"
        } else {
            "windows_filesystem"
        }
        .to_string(),
    ]
}

pub fn register_scope(path: String) -> Result<ScanScope, String> {
    if cfg!(target_os = "android") {
        return Err("Android scope selection requires the Storage Access Framework picker; filesystem paths are not accepted".to_string());
    }
    let root = PathBuf::from(path);
    if !root.is_absolute() || !root.is_dir() {
        return Err("scan scope must be an existing absolute directory".to_string());
    }
    let canonical = root
        .canonicalize()
        .map_err(|_| "scan scope cannot be resolved".to_string())?;
    let mut guard = state().lock().map_err(|_| "storage state is unavailable")?;
    let id = format!("scope-{}", guard.next_id);
    guard.next_id += 1;
    let scope = ScanScope {
        scope_id: id.clone(),
        display_name: canonical.display().to_string(),
        platform: std::env::consts::OS.to_string(),
    };
    guard
        .scopes
        .insert(id, (scope.clone(), ScopeTarget::Windows(canonical)));
    Ok(scope)
}

#[cfg(target_os = "android")]
pub fn register_android_scope(uri: String) -> Result<ScanScope, String> {
    if uri.trim().is_empty() || !uri.starts_with("content://") {
        return Err("Android returned an invalid document scope".to_string());
    }
    let mut guard = state().lock().map_err(|_| "storage state is unavailable")?;
    let id = format!("scope-{}", guard.next_id);
    guard.next_id += 1;
    let scope = ScanScope {
        scope_id: id.clone(),
        display_name: "Android selected folder".to_string(),
        platform: "android".to_string(),
    };
    guard
        .scopes
        .insert(id, (scope.clone(), ScopeTarget::AndroidUri(uri)));
    Ok(scope)
}

#[cfg(not(target_os = "android"))]
pub fn register_android_scope(_uri: String) -> Result<ScanScope, String> {
    Err("Android Storage Access Framework is unsupported on this platform".to_string())
}

pub fn start_scan(request: ScanRequest, app: Option<tauri::AppHandle>) -> Result<ScanJob, String> {
    let (scope, target) = {
        let guard = state().lock().map_err(|_| "storage state is unavailable")?;
        guard
            .scopes
            .get(&request.scope_id)
            .cloned()
            .ok_or_else(|| "invalid or stale scan scope".to_string())?
    };
    let top_n = request.top_n.clamp(1, MAX_TOP_N);
    let job_id = {
        let mut guard = state().lock().map_err(|_| "storage state is unavailable")?;
        let id = format!("scan-{}", guard.next_id);
        guard.next_id += 1;
        id
    };
    let progress = ScanProgress {
        files_processed: 0,
        directories_processed: 0,
        bytes_known: 0,
        inaccessible_entries: 0,
        unknown_size_entries: 0,
        is_indeterminate: true,
    };
    let job = ScanJob {
        job_id: job_id.clone(),
        status: ScanStatus::Pending,
        progress,
        result: None,
        error: None,
    };
    let state_ref = Arc::new(Mutex::new(job.clone()));
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let control = JobControl {
        cancel: cancel.clone(),
        state: state_ref.clone(),
    };
    state()
        .lock()
        .map_err(|_| "storage state is unavailable")?
        .jobs
        .insert(job_id.clone(), control);
    thread::spawn(move || run_scan(job_id, scope, target, top_n, cancel, state_ref, app));
    Ok(job)
}

pub fn get_job(job_id: &str) -> Result<ScanJob, String> {
    let guard = state().lock().map_err(|_| "storage state is unavailable")?;
    let control = guard
        .jobs
        .get(job_id)
        .ok_or_else(|| "invalid job id".to_string())?;
    control
        .state
        .lock()
        .map(|job| job.clone())
        .map_err(|_| "job state is unavailable".to_string())
}

pub fn cancel_job(job_id: &str, app: Option<&tauri::AppHandle>) -> Result<ScanJob, String> {
    let guard = state().lock().map_err(|_| "storage state is unavailable")?;
    let control = guard
        .jobs
        .get(job_id)
        .ok_or_else(|| "invalid job id".to_string())?;
    control
        .cancel
        .store(true, std::sync::atomic::Ordering::Release);
    let _ = app.map(platform::cancel_android_storage_scan);
    let mut job = control
        .state
        .lock()
        .map_err(|_| "job state is unavailable")?;
    if matches!(job.status, ScanStatus::Pending | ScanStatus::Running) {
        job.status = ScanStatus::Cancelling;
    }
    Ok(job.clone())
}

fn run_scan(
    job_id: String,
    scope: ScanScope,
    target: ScopeTarget,
    top_n: usize,
    cancel: Arc<std::sync::atomic::AtomicBool>,
    state_ref: Arc<Mutex<ScanJob>>,
    app: Option<tauri::AppHandle>,
) {
    if let Ok(mut job) = state_ref.lock() {
        job.status = ScanStatus::Running;
    }
    let mut progress = ScanProgress {
        files_processed: 0,
        directories_processed: 0,
        bytes_known: 0,
        inaccessible_entries: 0,
        unknown_size_entries: 0,
        is_indeterminate: true,
    };
    let mut errors = Vec::new();
    let mut largest_files = Vec::new();
    let mut largest_directories = Vec::new();
    let mut stack = match &target {
        ScopeTarget::Windows(root) => vec![root.clone()],
        ScopeTarget::AndroidUri(uri) => {
            let payload = app
                .as_ref()
                .ok_or_else(|| "Android app context is unavailable".to_string())
                .and_then(|app| platform::scan_android_storage(app, uri, top_n));
            finish_android_scan(scope, payload, state_ref);
            return;
        }
    };
    let root = match &target {
        ScopeTarget::Windows(root) => root.clone(),
        ScopeTarget::AndroidUri(_) => unreachable!(),
    };
    let mut cancelled = false;
    while let Some(directory) = stack.pop() {
        if cancel.load(std::sync::atomic::Ordering::Acquire) {
            cancelled = true;
            break;
        }
        progress.directories_processed = progress.directories_processed.saturating_add(1);
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) => {
                record_error(
                    &mut errors,
                    format!("{}: {error}", relative_display(&root, &directory)),
                );
                progress.inaccessible_entries = progress.inaccessible_entries.saturating_add(1);
                continue;
            }
        };
        for item in entries {
            if cancel.load(std::sync::atomic::Ordering::Acquire) {
                cancelled = true;
                break;
            }
            let entry = match item {
                Ok(entry) => entry,
                Err(error) => {
                    record_error(&mut errors, error.to_string());
                    progress.inaccessible_entries = progress.inaccessible_entries.saturating_add(1);
                    continue;
                }
            };
            let file_type = match entry.file_type() {
                Ok(value) => value,
                Err(error) => {
                    record_error(&mut errors, error.to_string());
                    progress.inaccessible_entries = progress.inaccessible_entries.saturating_add(1);
                    continue;
                }
            };
            if file_type.is_symlink() {
                record_error(
                    &mut errors,
                    format!("skipped link: {}", relative_display(&root, &entry.path())),
                );
                continue;
            }
            let relative = relative_display(&root, &entry.path());
            if file_type.is_dir() {
                largest_directories.push(ScanEntry {
                    relative_path: relative,
                    is_directory: true,
                    size_bytes: None,
                });
                stack.push(entry.path());
                continue;
            }
            if !file_type.is_file() {
                continue;
            }
            progress.files_processed = progress.files_processed.saturating_add(1);
            let size = match entry.metadata() {
                Ok(metadata) => Some(metadata.len()),
                Err(error) => {
                    record_error(&mut errors, format!("{relative}: {error}"));
                    progress.unknown_size_entries = progress.unknown_size_entries.saturating_add(1);
                    None
                }
            };
            if let Some(bytes) = size {
                progress.bytes_known = progress.bytes_known.saturating_add(bytes);
                largest_files.push(ScanEntry {
                    relative_path: relative,
                    is_directory: false,
                    size_bytes: Some(bytes),
                });
            } else {
                largest_files.push(ScanEntry {
                    relative_path: relative,
                    is_directory: false,
                    size_bytes: None,
                });
            }
        }
    }
    largest_files.sort_by_key(|entry| std::cmp::Reverse(entry.size_bytes.unwrap_or(0)));
    largest_directories.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    largest_files.truncate(top_n);
    largest_directories.truncate(top_n);
    let result = ScanResult {
        scope,
        progress: progress.clone(),
        largest_files,
        largest_directories,
        errors,
        partial: cancelled
            || progress.inaccessible_entries > 0
            || progress.unknown_size_entries > 0,
    };
    if let Ok(mut job) = state_ref.lock() {
        job.progress = progress;
        job.result = Some(result);
        job.status = if cancelled {
            ScanStatus::Cancelled
        } else {
            ScanStatus::Completed
        };
    }
    let _ = job_id;
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AndroidScanPayload {
    progress: ScanProgress,
    largest_files: Vec<ScanEntry>,
    largest_directories: Vec<ScanEntry>,
    errors: Vec<String>,
    partial: bool,
    cancelled: bool,
}

fn finish_android_scan(
    scope: ScanScope,
    payload: Result<String, String>,
    state_ref: Arc<Mutex<ScanJob>>,
) {
    match payload.and_then(|json| {
        serde_json::from_str::<AndroidScanPayload>(&json).map_err(|error| error.to_string())
    }) {
        Ok(payload) => {
            let result = ScanResult {
                scope,
                progress: payload.progress.clone(),
                largest_files: payload.largest_files,
                largest_directories: payload.largest_directories,
                errors: payload.errors,
                partial: payload.partial,
            };
            if let Ok(mut job) = state_ref.lock() {
                job.progress = payload.progress;
                job.result = Some(result);
                job.status = if payload.cancelled {
                    ScanStatus::Cancelled
                } else {
                    ScanStatus::Completed
                };
            }
        }
        Err(error) => {
            if let Ok(mut job) = state_ref.lock() {
                job.status = ScanStatus::Failed;
                job.error = Some(error);
            }
        }
    }
}

fn record_error(errors: &mut Vec<String>, error: String) {
    if errors.len() < MAX_ERRORS {
        errors.push(error);
    }
}
fn relative_display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_relative_scope() {
        assert!(register_scope("relative".to_string()).is_err());
    }
    #[test]
    fn scans_fixture_without_mutation() {
        let root = std::env::temp_dir().join(format!("milan-storage-{}", std::process::id()));
        fs::create_dir_all(root.join("nested")).unwrap();
        fs::write(root.join("nested/file.txt"), b"milan").unwrap();
        let scope = register_scope(root.display().to_string()).unwrap();
        let job = start_scan(
            ScanRequest {
                scope_id: scope.scope_id,
                top_n: 10,
            },
            None,
        )
        .unwrap();
        for _ in 0..100 {
            let current = get_job(&job.job_id).unwrap();
            if matches!(
                current.status,
                ScanStatus::Completed | ScanStatus::Cancelled | ScanStatus::Failed
            ) {
                assert_eq!(current.result.unwrap().progress.files_processed, 1);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        fs::remove_dir_all(root).unwrap();
    }
}
