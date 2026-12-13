//! Content verification uses a native decision on a completed metadata scan.
use crate::{
    domain::ScanScope,
    duplicate_bytes::{self, CHUNK},
    path_policy::is_safe_relative_path,
    scan_windows::{self, Identity, PinnedPath},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{File, Metadata},
    io::{self, Read},
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogResult};

const MAX_FILES: usize = 32;
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_READ_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileVersion {
    identity: Identity,
    bytes: u64,
    created: u64,
    modified: u64,
}

impl FileVersion {
    fn read(file: &File, metadata: &Metadata) -> Result<Self, String> {
        Ok(Self {
            identity: scan_windows::identity(file)?,
            bytes: metadata.len(),
            created: metadata.creation_time(),
            modified: metadata.last_write_time(),
        })
    }
}

#[derive(Clone)]
pub struct Candidate {
    relative: String,
    version: FileVersion,
}

impl Candidate {
    pub fn observe(relative: &Path, file: &File, metadata: &Metadata) -> Option<Self> {
        let relative = relative.to_str()?.to_owned();
        if !is_safe_relative_path(&relative)
            || relative
                .split(['/', '\\'])
                .any(|part| part.ends_with(['.', ' ']))
        {
            return None;
        }
        Some(Self {
            relative,
            version: FileVersion::read(file, metadata).ok()?,
        })
    }
}

#[derive(Clone)]
pub struct Plan {
    scope: ScanScope,
    root: PathBuf,
    identity: Identity,
    candidates: Vec<Vec<Candidate>>,
    planned_files: usize,
    limited: bool,
}

impl Plan {
    pub fn new(
        scope: ScanScope,
        root: PathBuf,
        identity: Identity,
        observed: Vec<Candidate>,
        mut limited: bool,
    ) -> Option<Self> {
        let mut sizes = BTreeMap::<u64, Vec<Candidate>>::new();
        for candidate in observed {
            sizes
                .entry(candidate.version.bytes)
                .or_default()
                .push(candidate);
        }
        let mut planned_files = 0;
        let mut candidates = Vec::new();
        for (bytes, mut same_size) in sizes.into_iter().filter(|(_, entries)| entries.len() > 1) {
            let remaining = MAX_FILES - planned_files;
            if bytes == 0 || bytes > MAX_FILE_BYTES || remaining < 2 {
                limited = true;
                continue;
            }
            limited |= same_size.len() > remaining;
            same_size.sort_by(|left, right| left.relative.cmp(&right.relative));
            same_size.truncate(remaining);
            planned_files += same_size.len();
            candidates.push(same_size);
        }
        (!candidates.is_empty()).then_some(Self {
            scope,
            root,
            identity,
            candidates,
            planned_files,
            limited,
        })
    }

    pub fn scope_id(&self) -> &str {
        &self.scope.scope_id
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Status {
    AwaitingConsent,
    Running,
    Declined,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct VerifiedGroup {
    size_bytes: u64,
    files: Vec<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    status: Status,
    planned_files: usize,
    checked_files: usize,
    bytes_charged: u64,
    budget_bytes: u64,
    groups: Vec<VerifiedGroup>,
    skipped: usize,
    changed: usize,
    hard_links: usize,
    limited: bool,
    error: Option<&'static str>,
}

impl Report {
    fn new(plan: &Plan) -> Self {
        Self {
            status: Status::AwaitingConsent,
            planned_files: plan.planned_files,
            checked_files: 0,
            bytes_charged: 0,
            budget_bytes: MAX_READ_BYTES,
            groups: vec![],
            skipped: 0,
            changed: 0,
            hard_links: 0,
            limited: plan.limited,
            error: None,
        }
    }
}

#[derive(Default)]
pub struct Verification {
    report: Mutex<Option<Report>>,
    cancel: AtomicBool,
}

impl Verification {
    fn publish(&self, report: &Report) -> Result<(), String> {
        *self.report.lock().map_err(|_| "verification_unavailable")? = Some(report.clone());
        Ok(())
    }
}

struct HeldFile {
    candidate: Candidate,
    file: File,
    _directory: PinnedPath,
}

enum OpenFailure {
    Inaccessible,
    Changed,
    HardLink,
}

fn open_candidate(root: &PinnedPath, candidate: Candidate) -> Result<HeldFile, OpenFailure> {
    let path = root.path.join(&candidate.relative);
    let denied = |_| OpenFailure::Inaccessible;
    let parent = path.parent().ok_or(OpenFailure::Inaccessible)?;
    let directory = scan_windows::pin(parent).map_err(denied)?;
    if !directory.path.starts_with(&root.path) || directory.identity.0 != root.identity.0 {
        return Err(OpenFailure::Inaccessible);
    }
    let name = path.file_name().ok_or(OpenFailure::Inaccessible)?;
    let file = scan_windows::open_metadata(&directory.path.join(name)).map_err(denied)?;
    let metadata = file.metadata().map_err(|_| OpenFailure::Inaccessible)?;
    let current = FileVersion::read(&file, &metadata).map_err(denied)?;
    if !metadata.is_file() || current != candidate.version || current.identity.0 != root.identity.0
    {
        return Err(OpenFailure::Changed);
    }
    if !scan_windows::single_link(&file).map_err(denied)? {
        return Err(OpenFailure::HardLink);
    }
    Ok(HeldFile {
        candidate,
        file,
        _directory: directory,
    })
}

impl HeldFile {
    fn revalidated(&self) -> bool {
        scan_windows::check_attributes(&self.file).is_ok()
            && scan_windows::single_link(&self.file).is_ok_and(|single| single)
            && self.file.metadata().is_ok_and(|metadata| {
                FileVersion::read(&self.file, &metadata)
                    .is_ok_and(|stamp| stamp == self.candidate.version)
            })
    }
}

fn verify(
    plan: Plan,
    control: &Verification,
    deadline: Instant,
    mut report: Report,
) -> Result<Report, String> {
    let root = match scan_windows::pin(&plan.root) {
        Ok(root) if root.identity == plan.identity => root,
        _ => {
            report.status = Status::Failed;
            report.error = Some("scope_changed");
            return Ok(report);
        }
    };
    let stopped = || control.cancel.load(Ordering::Acquire) || Instant::now() >= deadline;
    let mut verified = Vec::new();
    report.status = Status::Running;
    control.publish(&report)?;
    'sizes: for bucket in plan.candidates {
        let mut equivalent: Vec<Vec<HeldFile>> = Vec::new();
        for candidate in bucket {
            if stopped() {
                verified.extend(equivalent);
                break 'sizes;
            }
            let size = candidate.version.bytes;
            let sample = if size > CHUNK as u64 { CHUNK } else { 0 };
            let worst_case = size * 4 + 2 * sample as u64;
            let mut file = match open_candidate(&root, candidate) {
                Ok(file) => file,
                Err(reason) => {
                    match reason {
                        OpenFailure::Inaccessible => report.skipped += 1,
                        OpenFailure::Changed => report.changed += 1,
                        OpenFailure::HardLink => report.hard_links += 1,
                    }
                    report.checked_files += 1;
                    control.publish(&report)?;
                    continue;
                }
            };
            let mut matching = None;
            let mut skipped = false;
            for (index, group) in equivalent.iter_mut().enumerate() {
                if group[0].candidate.version.identity == file.candidate.version.identity {
                    report.hard_links += 1;
                    skipped = true;
                    break;
                }
                if report.bytes_charged + worst_case > MAX_READ_BYTES {
                    report.limited = true;
                    skipped = true;
                    break;
                }
                let mut read = |file: &mut File, buffer: &mut [u8]| -> io::Result<()> {
                    if stopped() {
                        return Err(io::ErrorKind::Interrupted.into());
                    }
                    // Charge the request even when only part of a native read succeeds.
                    report.bytes_charged += buffer.len() as u64;
                    let result = file.read_exact(buffer);
                    if let Ok(mut state) = control.report.lock()
                        && let Some(current) = &mut *state
                    {
                        current.bytes_charged = report.bytes_charged;
                    }
                    result
                };
                match duplicate_bytes::equal(
                    &mut group[0].file,
                    &mut file.file,
                    size as usize,
                    sample,
                    &mut read,
                ) {
                    Ok(true) => {
                        matching = Some(index);
                        break;
                    }
                    Ok(false) => {}
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                        verified.extend(equivalent);
                        break 'sizes;
                    }
                    Err(_) => {
                        skipped = true;
                        break;
                    }
                }
            }
            if skipped {
                report.skipped += 1;
            } else if let Some(index) = matching {
                equivalent[index].push(file);
            } else {
                equivalent.push(vec![file]);
            }
            report.checked_files += 1;
            control.publish(&report)?;
        }
        verified.extend(equivalent);
    }
    // File and ancestor handles remain open while verified groups are produced.
    for mut files in verified.into_iter().filter(|files| files.len() > 1) {
        let before = files.len();
        files.retain(HeldFile::revalidated);
        report.changed += before - files.len();
        if files.len() > 1 {
            report.groups.push(VerifiedGroup {
                size_bytes: files[0].candidate.version.bytes,
                files: files
                    .into_iter()
                    .map(|file| file.candidate.relative)
                    .collect(),
            });
        }
    }
    report.status = if stopped() {
        Status::Cancelled
    } else {
        Status::Completed
    };
    Ok(report)
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Language {
    Vi,
    En,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    job_id: String,
    language: Language,
}

fn require_main(window: &tauri::WebviewWindow) -> Result<(), String> {
    if window.label() == "main" {
        Ok(())
    } else {
        Err("verification_unavailable".into())
    }
}

#[tauri::command]
pub async fn verify_duplicate_contents(
    window: tauri::WebviewWindow,
    request: Request,
) -> Result<Report, String> {
    require_main(&window)?;
    tauri::async_runtime::spawn_blocking(move || {
        // A single modal and content worker across all retained scan jobs.
        static WORKER: Mutex<()> = Mutex::new(());
        let _worker = WORKER.try_lock().map_err(|_| "verification_busy")?;
        let (plan, control, scope_expires) = crate::storage::duplicate_input(&request.job_id)?;
        let deadline = scope_expires.min(Instant::now() + Duration::from_secs(120));
        control.cancel.store(false, Ordering::Release);
        let mut report = Report::new(&plan);
        control.publish(&report)?;
        let folder: String = plan.scope.display_name.chars().map(|ch| {
            if ch.is_control() || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                '�'
            } else { ch }
        }).collect();
        let (title, message, approve, decline) = match request.language {
            Language::Vi => ("Xác minh tệp trùng", format!(
                "Cho phép Milan đọc nội dung tối đa {} tệp đã thấy trong thư mục này để so sánh bản sao?\n\n{folder}\n\nTối đa 32 MiB đọc tại chỗ. Bạn có thể dừng bất cứ lúc nào.",
                plan.planned_files), "Cho phép đọc", "Bỏ qua"),
            Language::En => ("Verify duplicate files", format!(
                "Allow Milan to compare the contents of up to {} files observed in this folder?\n\n{folder}\n\nReads are local and limited to 32 MiB. You can stop at any time.",
                plan.planned_files), "Allow reading", "Skip"),
        };
        let decision = window.dialog().message(message).title(title).parent(&window)
            .buttons(MessageDialogButtons::OkCancelCustom(approve.into(), decline.into()))
            .blocking_show_with_result();
        if decision != MessageDialogResult::Custom(approve.into()) {
            report.status = Status::Declined;
        } else if Instant::now() >= deadline || control.cancel.load(Ordering::Acquire) {
            report.status = Status::Cancelled;
        } else if crate::storage::duplicate_input(&request.job_id).is_err() {
            report.status = Status::Failed;
            report.error = Some("scope_changed");
        } else {
            report = verify(plan, &control, deadline, report)?;
        }
        control.publish(&report)?;
        Ok(report)
    }).await.map_err(|_| "verification_unavailable".to_string())?
}

#[tauri::command]
pub fn get_duplicate_verification(
    window: tauri::WebviewWindow,
    job_id: String,
) -> Result<Option<Report>, String> {
    require_main(&window)?;
    crate::storage::duplicate_state(&job_id)?
        .report
        .lock()
        .map(|report| report.clone())
        .map_err(|_| "verification_unavailable".into())
}

#[tauri::command]
pub fn cancel_duplicate_verification(
    window: tauri::WebviewWindow,
    job_id: String,
) -> Result<(), String> {
    require_main(&window)?;
    crate::storage::duplicate_state(&job_id)?
        .cancel
        .store(true, Ordering::Release);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture_verification::Fixture;

    fn observe(fixture: &Fixture, paths: &[&Path]) -> Plan {
        let root = scan_windows::pin(fixture.root()).unwrap();
        let observed = paths
            .iter()
            .map(|path| {
                let file = scan_windows::open_metadata(path).unwrap();
                Candidate::observe(
                    path.strip_prefix(fixture.root()).unwrap(),
                    &file,
                    &file.metadata().unwrap(),
                )
                .unwrap()
            })
            .collect();
        let scope = ScanScope {
            scope_id: "fixture".into(),
            display_name: "fixture".into(),
            platform: "windows".into(),
        };
        Plan::new(scope, root.path, root.identity, observed, false).unwrap()
    }

    #[test]
    fn content_verification_detects_replacement_and_skips_shared_file_identities() {
        let fixture = Fixture::new();
        let a = fixture.file("a.bin", b"same");
        let b = fixture.file("b.bin", b"same");
        let other = fixture.file("other.bin", b"diff");
        let changed = fixture.file("changed.bin", b"same");
        let original_link = fixture.file("linked.bin", b"same");
        let alias = fixture.slot("alias.bin");
        std::fs::hard_link(&original_link, &alias).unwrap();
        let plan = observe(
            &fixture,
            &[&a, &b, &other, &changed, &original_link, &alias],
        );
        std::fs::rename(&changed, fixture.slot("previous.bin")).unwrap();
        fixture.file("changed.bin", b"same");
        let control = Verification::default();
        let report = Report::new(&plan);
        let result = verify(
            plan,
            &control,
            Instant::now() + Duration::from_secs(5),
            report,
        )
        .unwrap();
        assert!(result.status == Status::Completed);
        assert_eq!(result.changed, 1);
        assert_eq!(result.hard_links, 2);
        assert_eq!(result.groups.len(), 1);
        assert_eq!(result.groups[0].files, ["a.bin", "b.bin"]);
    }

    #[test]
    fn production_budget_preserves_verified_groups_and_expired_scope_reads_no_bytes() {
        let fixture = Fixture::new();
        let bytes = vec![7; MAX_FILE_BYTES as usize];
        let paths: Vec<_> = (0..8)
            .map(|n| fixture.file(&format!("{n}.bin"), &bytes))
            .collect();
        let refs: Vec<_> = paths.iter().map(PathBuf::as_path).collect();
        let plan = observe(&fixture, &refs);
        let control = Verification::default();
        let expired = verify(plan.clone(), &control, Instant::now(), Report::new(&plan)).unwrap();
        assert!(expired.status == Status::Cancelled);
        assert_eq!(expired.bytes_charged, 0);
        let report = verify(
            plan.clone(),
            &control,
            Instant::now() + Duration::from_secs(10),
            Report::new(&plan),
        )
        .unwrap();
        assert!(report.limited);
        assert!(report.skipped > 0);
        assert!(report.bytes_charged <= MAX_READ_BYTES);
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.groups[0].files.len(), 4);
    }

    #[test]
    fn content_ipc_rejects_client_paths_and_consent_flags() {
        for payload in [
            r#"{"jobId":"scan-1","language":"en","path":"fixture"}"#,
            r#"{"jobId":"scan-1","language":"en","accepted":true}"#,
        ] {
            assert!(serde_json::from_str::<Request>(payload).is_err());
        }
    }
}
