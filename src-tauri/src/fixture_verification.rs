//! Windows-only tests. All moved or read files belong to exclusive fixtures.
use crate::{duplicate_bytes, scan_windows, transaction};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    mem::{offset_of, size_of},
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use windows::Win32::{
    Foundation::HANDLE,
    Storage::FileSystem::{
        DELETE, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
        FILE_READ_DATA, FILE_RENAME_INFO, FILE_SHARE_READ, FILE_SHARE_WRITE, FileRenameInfo,
        SetFileInformationByHandle,
    },
};

pub struct Fixture {
    root: PathBuf,
    root_id: scan_windows::Identity,
    entries: RefCell<Vec<PathBuf>>,
    groups: RefCell<Vec<(PathBuf, scan_windows::Identity)>>,
}

impl Fixture {
    pub fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "milan-fixture-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).expect("allocate exclusive fixture directory");
        Self {
            root_id: scan_windows::pin(&root).unwrap().identity,
            root,
            entries: RefCell::new(Vec::new()),
            groups: RefCell::new(Vec::new()),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn group(&self, name: &str) -> PathBuf {
        assert!(!name.is_empty() && name.bytes().all(|ch| ch.is_ascii_lowercase()));
        let path = self.root.join(name);
        fs::create_dir(&path).unwrap();
        self.groups
            .borrow_mut()
            .push((path.clone(), identity(&path)));
        path
    }

    pub(crate) fn slot(&self, name: &str) -> PathBuf {
        self.slot_under(&self.root, name)
    }

    fn slot_under(&self, parent: &Path, name: &str) -> PathBuf {
        assert!(
            parent == self.root
                || self
                    .groups
                    .borrow()
                    .iter()
                    .any(|(group, _)| group == parent)
        );
        assert!(
            !name.is_empty()
                && name.len() < 128
                && !name.ends_with('.')
                && name
                    .bytes()
                    .all(|ch| ch.is_ascii_alphanumeric() || b"-_.".contains(&ch))
        );
        assert_ne!(name, ".");
        assert_ne!(name, "..");
        let path = parent.join(name);
        self.entries.borrow_mut().push(path.clone());
        path
    }

    pub fn file(&self, name: &str, contents: &[u8]) -> PathBuf {
        let path = self.slot(name);
        let mut handle = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .unwrap();
        handle.write_all(contents).unwrap();
        path
    }

    fn owns(&self, path: &Path) -> bool {
        self.entries.borrow().iter().any(|entry| entry == path)
    }

    fn rename_checked(
        &self,
        source: &Path,
        destination: &Path,
        expected: scan_windows::Identity,
    ) -> Result<(), &'static str> {
        self.begin_rename(source, destination, expected)?.rename()
    }

    fn begin_rename<'a>(
        &self,
        source: &Path,
        destination: &'a Path,
        expected: scan_windows::Identity,
    ) -> Result<RenameSource<'a>, &'static str> {
        if source == destination || !self.owns(source) || !self.owns(destination) {
            return Err("outside_fixture");
        }
        let ancestors = scan_windows::pin(self.root.parent().ok_or("scope_changed")?)
            .map_err(|_| "scope_changed")?;
        let path = ancestors
            .path
            .join(self.root.file_name().ok_or("scope_changed")?);
        let directory = OpenOptions::new()
            .access_mode((FILE_READ_ATTRIBUTES | FILE_READ_DATA).0)
            .share_mode((FILE_SHARE_READ | FILE_SHARE_WRITE).0)
            .custom_flags((FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS).0)
            .open(&path)
            .map_err(|_| "scope_changed")?;
        scan_windows::check_attributes(&directory).map_err(|_| "scope_changed")?;
        if scan_windows::identity(&directory).ok() != Some(self.root_id)
            || self.root_id.0 != expected.0
        {
            return Err("scope_changed");
        }
        let open_parent = |entry: &Path| -> Result<(PathBuf, File), &'static str> {
            let parent = entry.parent().ok_or("outside_fixture")?;
            let (full_path, expected) = if parent == self.root {
                (path.clone(), self.root_id)
            } else {
                let name = parent.file_name().ok_or("outside_fixture")?;
                let groups = self.groups.borrow();
                let (_, id) = groups
                    .iter()
                    .find(|(group, _)| group == parent)
                    .ok_or("outside_fixture")?;
                (path.join(name), *id)
            };
            let pin = OpenOptions::new()
                .access_mode((FILE_READ_ATTRIBUTES | FILE_READ_DATA).0)
                .share_mode((FILE_SHARE_READ | FILE_SHARE_WRITE).0)
                .custom_flags((FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS).0)
                .open(&full_path)
                .map_err(|_| "scope_changed")?;
            scan_windows::check_attributes(&pin).map_err(|_| "scope_changed")?;
            if !pin.metadata().map_err(|_| "scope_changed")?.is_dir()
                || scan_windows::identity(&pin).ok() != Some(expected)
                || expected.0 != self.root_id.0
            {
                return Err("scope_changed");
            }
            Ok((full_path, pin))
        };
        let (source_path, source_parent) = open_parent(source)?;
        let (destination_directory, destination_parent) = open_parent(destination)?;
        let handle = OpenOptions::new()
            .access_mode((DELETE | FILE_READ_ATTRIBUTES | FILE_READ_DATA).0)
            .share_mode(FILE_SHARE_READ.0)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
            .open(source_path.join(source.file_name().ok_or("outside_fixture")?))
            .map_err(|_| "target_unavailable")?;
        scan_windows::check_attributes(&handle).map_err(|_| "unsafe_source")?;
        if !scan_windows::single_link(&handle).unwrap_or(false) {
            return Err("unsafe_source");
        }
        if scan_windows::identity(&handle).ok() != Some(expected) {
            return Err("changed_target");
        }
        Ok(RenameSource {
            _ancestors: ancestors,
            directory,
            source_parent,
            destination_parent,
            destination_directory,
            handle,
            destination,
        })
    }
}

struct RenameSource<'a> {
    _ancestors: scan_windows::PinnedPath,
    directory: File,
    source_parent: File,
    destination_parent: File,
    destination_directory: PathBuf,
    handle: File,
    destination: &'a Path,
}

#[repr(C)]
struct RenameInfo {
    flags: u32,
    root: HANDLE,
    name_length: u32,
    name: [u16; 512],
}

const _: () = assert!(offset_of!(RenameInfo, name) == offset_of!(FILE_RENAME_INFO, FileName));

impl RenameSource<'_> {
    fn rename(self) -> Result<(), &'static str> {
        scan_windows::check_attributes(&self.directory).map_err(|_| "scope_changed")?;
        scan_windows::check_attributes(&self.source_parent).map_err(|_| "scope_changed")?;
        scan_windows::check_attributes(&self.destination_parent).map_err(|_| "scope_changed")?;
        scan_windows::check_attributes(&self.handle).map_err(|_| "unsafe_source")?;
        if !scan_windows::single_link(&self.handle).unwrap_or(false) {
            return Err("unsafe_source");
        }
        let mut info = RenameInfo {
            flags: 0, // ReplaceIfExists is false.
            root: HANDLE::default(),
            name_length: 0,
            name: [0; 512],
        };
        let name: Vec<u16> = self
            .destination_directory
            .join(self.destination.file_name().ok_or("outside_fixture")?)
            .as_os_str()
            .encode_wide()
            .collect();
        if name.len() >= info.name.len() {
            return Err("outside_fixture");
        }
        info.name[..name.len()].copy_from_slice(&name);
        info.name_length = (name.len() * size_of::<u16>()) as u32;
        // SAFETY: the source HANDLE with DELETE access and all destination
        // ancestors stay pinned. The C buffer contains the scoped UTF-16 path.
        unsafe {
            SetFileInformationByHandle(
                HANDLE(self.handle.as_raw_handle()),
                FileRenameInfo,
                (&raw const info).cast(),
                size_of::<RenameInfo>() as u32,
            )
        }
        .map_err(|error| {
            eprintln!(
                "fixture SetFileInformationByHandle rejected: {}",
                error.code()
            );
            "move_rejected"
        })
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for path in self.entries.get_mut() {
            let _ = fs::remove_file(path);
        }
        for (group, _) in self.groups.get_mut() {
            let _ = fs::remove_dir(group);
        }
        let _ = fs::remove_dir(&self.root);
    }
}

fn identity(path: &Path) -> scan_windows::Identity {
    scan_windows::identity(&scan_windows::open_metadata(path).unwrap()).unwrap()
}

#[test]
fn scoped_search_organizes_selected_fixture_files_and_reads_them_back() {
    use crate::{
        domain::{ScanRequest, ScanStatus},
        storage,
    };
    use std::{
        thread,
        time::{Duration, Instant},
    };

    let started = Instant::now();
    let fixture = Fixture::new();
    let document = fixture.file("case-brief.txt", b"Approved synthetic meeting notes.");
    let archive = fixture.file("case-bundle.zip", b"Synthetic archive metadata fixture.");
    let small = fixture.file("case-tiny.txt", b"x");
    let unrelated = fixture.file(
        "unrelated.txt",
        b"Synthetic file outside the request filter.",
    );
    let independent_scope = Fixture::new();
    let outside =
        independent_scope.file("case-mirror.txt", b"Same name filter in a different scope.");
    let doc_group = fixture.group("documents");
    let archive_group = fixture.group("archives");
    let scan = storage::SCAN_FIXTURE_LOCK.lock().unwrap();
    let scope = storage::register_selected_windows_scope(fixture.root()).unwrap();
    let run = storage::start_scan(
        ScanRequest {
            scope_id: scope.scope_id,
            top_n: 1,
            search: Some(
                serde_json::from_str(
                    r#"{"nameContains":"case-","minBytes":10,"maxBytes":128,"sort":"name"}"#,
                )
                .unwrap(),
            ),
        },
        None,
    )
    .unwrap();
    let report = loop {
        let status = storage::get_job(&run.job_id, None).unwrap();
        match status.status {
            ScanStatus::Completed => break status.result.unwrap().search.unwrap(),
            ScanStatus::Pending | ScanStatus::Running => (),
            _ => panic!("Fixture search failed: {:?}", status.error),
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "fixture search timed out"
        );
        thread::sleep(Duration::from_millis(10));
    };
    drop(scan);
    assert_eq!(report.matched, 2);
    assert_eq!(report.unknown_metadata, 0);
    // Freeze exact paths and file identities before making any change.
    let plan = report
        .entries
        .iter()
        .map(|entry| {
            let source = fixture.root().join(&entry.relative_path);
            let folder = match entry.category.as_deref() {
                Some("documents") => &doc_group,
                Some("archives") => &archive_group,
                category => panic!("Unexpected search category {category:?}"),
            };
            assert!(source == document || source == archive);
            let destination = fixture.slot_under(folder, &entry.relative_path);
            assert!(!destination.exists());
            (
                identity(&source),
                fs::read(&source).unwrap(),
                source,
                destination,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(plan.len(), 2);
    assert!(document.exists() && archive.exists());
    let blocked = fixture.slot_under(&doc_group, "case-mirror.txt");
    assert_eq!(
        fixture.rename_checked(&outside, &blocked, identity(&outside)),
        Err("outside_fixture")
    );

    for (id, bytes, source, destination) in &plan {
        fixture.rename_checked(source, destination, *id).unwrap();
        assert!(!source.exists());
        assert_eq!(identity(destination), *id);
        assert_eq!(fs::read(destination).unwrap(), *bytes);
    }
    assert_eq!(fs::read(&small).unwrap(), b"x");
    assert_eq!(
        fs::read(&unrelated).unwrap(),
        b"Synthetic file outside the request filter."
    );
    assert_eq!(
        fs::read(&outside).unwrap(),
        b"Same name filter in a different scope."
    );
    for (id, bytes, source, destination) in &plan {
        fixture.rename_checked(destination, source, *id).unwrap();
        assert!(!destination.exists());
        assert_eq!(identity(source), *id);
        assert_eq!(fs::read(source).unwrap(), *bytes);
    }
    let original_name = fixture.root().join("old-documents");
    fs::rename(&doc_group, &original_name).unwrap();
    fs::create_dir(&doc_group).unwrap();
    let changed = fixture.slot_under(&doc_group, "case-brief.txt");
    assert_eq!(
        fixture.rename_checked(&document, &changed, identity(&document)),
        Err("scope_changed"),
    );
    assert!(document.is_file() && !changed.exists());
    fs::remove_dir(&doc_group).unwrap();
    fs::rename(original_name, &doc_group).unwrap();
    println!(
        "File organization fixture matched=2 moved=2 readBack=2 restored=2 unchanged=3 elapsed_ms={}",
        started.elapsed().as_millis()
    );
}

#[test]
fn quarantine_and_restore_move_only_the_fixture_and_never_overwrite() {
    let fixture = Fixture::new();
    let original = fixture.file("source.bin", b"owned cache bytes");
    let quarantine = fixture.slot("quarantine.bin");
    let target = identity(&original);
    let journal = fixture.file("journal.txt", b"prepared\n");
    let mut log = OpenOptions::new().append(true).open(journal).unwrap();
    log.sync_all().unwrap();
    assert!(transaction::transition(
        transaction::TransactionState::Approved,
        transaction::TransactionState::Executing
    ));
    fixture
        .rename_checked(&original, &quarantine, target)
        .unwrap();
    log.write_all(b"quarantined\n").unwrap();
    log.sync_all().unwrap();
    assert!(!original.exists());
    assert_eq!(identity(&quarantine), target);
    assert_eq!(fs::read(&quarantine).unwrap(), b"owned cache bytes");

    let replacement = fixture.file("source.bin", b"keep this collision");
    assert_eq!(
        fixture.rename_checked(&quarantine, &replacement, target),
        Err("move_rejected")
    );
    assert_eq!(fs::read(&replacement).unwrap(), b"keep this collision");
    assert_eq!(identity(&quarantine), target);
    assert_eq!(
        fixture.rename_checked(&replacement, &fixture.slot("unapproved.bin"), target),
        Err("changed_target")
    );

    let preserved = fixture.slot("collision-preserved.bin");
    fixture
        .rename_checked(&replacement, &preserved, identity(&replacement))
        .unwrap();
    assert!(transaction::transition(
        transaction::TransactionState::Restorable,
        transaction::TransactionState::Recovering
    ));
    fixture
        .rename_checked(&quarantine, &original, target)
        .unwrap();
    log.write_all(b"restored\n").unwrap();
    log.sync_all().unwrap();
    assert_eq!(identity(&original), target);
    assert_eq!(fs::read(&original).unwrap(), b"owned cache bytes");
    assert_eq!(fs::read(&preserved).unwrap(), b"keep this collision");
    assert!(!quarantine.exists());
}

#[test]
fn rename_pins_source_and_scope_and_rejects_a_late_destination() {
    let fixture = Fixture::new();
    let original = fixture.file("source.bin", b"owned bytes");
    let destination = fixture.slot("quarantine.bin");
    let other = Fixture::new();
    let foreign = other.slot("foreign.bin");
    let original_id = identity(&original);
    assert_eq!(
        fixture.rename_checked(&original, &foreign, original_id),
        Err("outside_fixture")
    );

    let source = fixture
        .begin_rename(&original, &destination, original_id)
        .unwrap();
    let rival = fixture.slot("rival.bin");
    assert!(fs::rename(&original, &rival).is_err());
    assert!(fs::rename(fixture.root(), other.root().join("unapproved-root")).is_err());
    assert!(
        fixture
            .begin_rename(&original, &rival, original_id)
            .is_err()
    );
    fixture.file("quarantine.bin", b"late entry");
    assert_eq!(source.rename(), Err("move_rejected"));
    assert_eq!(identity(&original), original_id);
    assert_eq!(fs::read(&destination).unwrap(), b"late entry");
    assert!(!rival.exists());

    fs::hard_link(&original, &rival).unwrap();
    assert_eq!(
        fixture.rename_checked(&original, &destination, original_id),
        Err("unsafe_source")
    );
    assert_eq!(identity(&rival), original_id);
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PreparedMove {
    scope: (u32, u64),
    source: (u32, u64),
}

fn prepare_move(
    fixture: &Fixture,
    source: &Path,
    journal: &mut File,
) -> io::Result<scan_windows::Identity> {
    let scope = fixture.root_id;
    let id = identity(source);
    serde_json::to_writer(
        &mut *journal,
        &PreparedMove {
            scope: (scope.0, scope.1),
            source: (id.0, id.1),
        },
    )?;
    journal.sync_all()?;
    Ok(id)
}

#[test]
fn journal_write_failure_prevents_the_move() {
    let fixture = Fixture::new();
    let source = fixture.file("source.bin", b"owned bytes");
    let destination = fixture.slot("quarantine.bin");
    let journal = fixture.file("prepared.json", b"");
    let outcome = prepare_move(&fixture, &source, &mut File::open(journal).unwrap())
        .map(|id| fixture.rename_checked(&source, &destination, id));
    assert!(outcome.is_err());
    assert_eq!(fs::read(source).unwrap(), b"owned bytes");
    assert!(!destination.exists());
}

#[test]
fn rename_rejects_reparse_sources_without_following_the_link() {
    let fixture = Fixture::new();
    let other = Fixture::new();
    let unrelated = other.file("outside-source.bin", b"outside selected scope");
    let link = fixture.slot("link.bin");
    let quarantine = fixture.slot("quarantine.bin");
    std::os::windows::fs::symlink_file(&unrelated, &link)
        .expect("use existing symlink privilege for the fixture");
    assert!(
        fixture
            .rename_checked(&link, &quarantine, identity(&unrelated))
            .is_err()
    );
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(!quarantine.exists());
    assert_eq!(fs::read(unrelated).unwrap(), b"outside selected scope");
}

#[test]
#[ignore = "spawned in isolation by recovery_after_child_interruption"]
fn crash_fixture_child() {
    assert_eq!(
        std::env::var("MILAN_FIXTURE_CRASH_CHILD").as_deref(),
        Ok("v6")
    );
    let fixture = Fixture::new();
    let source = fixture.file("source.bin", b"owned recovery bytes");
    let destination = fixture.slot("quarantine.bin");
    let prepared = fixture.slot("prepared.json");
    let mut journal = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(prepared)
        .unwrap();
    let id = prepare_move(&fixture, &source, &mut journal).unwrap();
    drop(journal);
    fixture.rename_checked(&source, &destination, id).unwrap();
    // Model a process exit after rename and before recording that it succeeded.
    // No Drop runs, so a fresh process can reconcile the on-disk state.
    println!(
        "fixture-root={}",
        fixture.root().file_name().unwrap().to_str().unwrap()
    );
    io::stdout().flush().unwrap();
    std::process::exit(79);
}

fn reconcile_move(
    fixture: &Fixture,
    expected: scan_windows::Identity,
) -> Result<bool, &'static str> {
    let scope = scan_windows::pin(fixture.root()).map_err(|_| "scope_changed")?;
    if scope.identity != fixture.root_id || scope.identity.0 != expected.0 {
        return Err("scope_changed");
    }
    let read_slot = |name| {
        let path = scope.path.join(name);
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err("target_unavailable"),
            Ok(_) => scan_windows::open_metadata(&path)
                .and_then(|handle| scan_windows::identity(&handle))
                .map(Some)
                .map_err(|_| "target_unavailable"),
        }
    };
    match (read_slot("source.bin")?, read_slot("quarantine.bin")?) {
        (Some(id), None) if id == expected => Ok(false),
        (None, Some(id)) if id == expected => Ok(true),
        _ => Err("recovery_required"),
    }
}

#[test]
fn recovery_classifies_a_prepared_but_unexecuted_move_without_retrying() {
    let fixture = Fixture::new();
    let source = fixture.file("source.bin", b"original");
    let quarantine = fixture.slot("quarantine.bin");
    let journal = fixture.file("prepared.json", b"");
    let mut record = OpenOptions::new().write(true).open(journal).unwrap();
    let id = prepare_move(&fixture, &source, &mut record).unwrap();
    assert_eq!(reconcile_move(&fixture, id), Ok(false));
    assert!(source.exists());
    assert!(!quarantine.exists());

    fs::rename(&source, fixture.slot("elsewhere.bin")).unwrap();
    assert_eq!(reconcile_move(&fixture, id), Err("recovery_required"));
    assert!(!quarantine.exists());
}

#[test]
fn recovery_after_child_interruption_is_idempotent_and_rechecks_identity() {
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "fixture_verification::crash_fixture_child",
            "--ignored",
            "--nocapture",
        ])
        .env("MILAN_FIXTURE_CRASH_CHILD", "v6")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id();
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(79),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let response = String::from_utf8(output.stdout).unwrap();
    let name = response
        .lines()
        .find_map(|line| line.strip_prefix("fixture-root="))
        .unwrap();
    let suffix = name.strip_prefix(&format!("milan-fixture-{pid}-")).unwrap();
    assert!(
        suffix.split('-').count() == 2
            && suffix
                .split('-')
                .all(|part| { !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()) })
    );
    let root = std::env::temp_dir().join(name);
    let pin = scan_windows::pin(&root).unwrap();
    let journal = scan_windows::open_metadata(&pin.path.join("prepared.json")).unwrap();
    let prepared: PreparedMove = serde_json::from_reader(journal.take(256)).unwrap();
    let scope = scan_windows::Identity(prepared.scope.0, prepared.scope.1);
    assert_eq!(pin.identity, scope);
    drop(pin);
    let fixture = Fixture {
        root,
        root_id: scope,
        entries: RefCell::new(Vec::new()),
        groups: RefCell::new(Vec::new()),
    };
    fixture.slot("prepared.json");
    let source = fixture.slot("source.bin");
    let quarantine = fixture.slot("quarantine.bin");
    let expected = scan_windows::Identity(prepared.source.0, prepared.source.1);
    assert_eq!(reconcile_move(&fixture, expected), Ok(true));
    assert_eq!(reconcile_move(&fixture, expected), Ok(true));
    assert_eq!(
        fixture.rename_checked(&source, &quarantine, expected),
        Err("target_unavailable")
    );
    fixture.file("source.bin", b"conflict");
    assert_eq!(reconcile_move(&fixture, expected), Err("recovery_required"));
    assert_eq!(fs::read(&quarantine).unwrap(), b"owned recovery bytes");
}

const MAX_CONTENT_BYTES: u64 = 2 * 1024 * 1024;
use duplicate_bytes::CHUNK;

#[derive(Debug, PartialEq, Eq)]
enum Comparison {
    Identical,
    Different,
    SameIdentity,
    BudgetExceeded,
    Cancelled,
    RequiresContentConsent,
    Changed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileVersion {
    id: scan_windows::Identity,
    bytes: u64,
    written: u64,
}

fn scoped_version(fixture: &Fixture, path: &Path) -> io::Result<FileVersion> {
    if !fixture.owns(path) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let file = scan_windows::open_metadata(path).map_err(io::Error::other)?;
    FileVersion::from_handle(&file)
}

impl FileVersion {
    fn from_handle(file: &File) -> io::Result<Self> {
        let metadata = file.metadata()?;
        Ok(Self {
            id: scan_windows::identity(file).map_err(io::Error::other)?,
            bytes: metadata.len(),
            written: metadata.last_write_time(),
        })
    }
}

struct DuplicatePlan<'a> {
    fixture: &'a Fixture,
    left: &'a Path,
    right: &'a Path,
    left_version: FileVersion,
    right_version: FileVersion,
}

impl<'a> DuplicatePlan<'a> {
    fn metadata(fixture: &'a Fixture, left: &'a Path, right: &'a Path) -> io::Result<Self> {
        if !fixture.owns(left) || !fixture.owns(right) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let scope = scan_windows::pin(fixture.root()).map_err(io::Error::other)?;
        if scope.identity != fixture.root_id {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(Self {
            fixture,
            left,
            right,
            left_version: scoped_version(fixture, left)?,
            right_version: scoped_version(fixture, right)?,
        })
    }

    fn verify(
        self,
        content_allowed: bool,
        budget: u64,
        cancelled: impl Fn() -> bool,
        mut progress: impl FnMut(u64),
    ) -> io::Result<Comparison> {
        if self.left_version.id == self.right_version.id {
            return Ok(Comparison::SameIdentity);
        }
        let size = self.left_version.bytes;
        if size != self.right_version.bytes {
            return Ok(Comparison::Different);
        }
        if !content_allowed {
            return Ok(Comparison::RequiresContentConsent);
        }
        // Reserve for optional sample hashing, two full hashes and the
        // exact comparison, even if a stage exits early.
        let sample = if size > CHUNK as u64 { CHUNK as u64 } else { 0 };
        if size > MAX_CONTENT_BYTES || size.saturating_mul(4).saturating_add(2 * sample) > budget {
            return Ok(Comparison::BudgetExceeded);
        }
        if cancelled() {
            return Ok(Comparison::Cancelled);
        }
        let scope = scan_windows::pin(self.fixture.root()).map_err(io::Error::other)?;
        if scope.identity != self.fixture.root_id {
            return Ok(Comparison::Changed);
        }
        let mut left = scan_windows::open_metadata(self.left).map_err(io::Error::other)?;
        let mut right = scan_windows::open_metadata(self.right).map_err(io::Error::other)?;
        if FileVersion::from_handle(&left)? != self.left_version
            || FileVersion::from_handle(&right)? != self.right_version
        {
            return Ok(Comparison::Changed);
        }
        let mut bytes_read = 0;
        let mut read = |file: &mut File, buffer: &mut [u8]| -> io::Result<()> {
            if cancelled() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            // Charge the full requested block even if the OS returns an I/O
            // error after only part of it was read.
            bytes_read += buffer.len() as u64;
            let result = file.read_exact(buffer);
            progress(bytes_read);
            result
        };
        match duplicate_bytes::equal(
            &mut left,
            &mut right,
            size as usize,
            sample as usize,
            &mut read,
        ) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(Comparison::Cancelled),
            result => result.map(|equal| {
                if equal {
                    Comparison::Identical
                } else {
                    Comparison::Different
                }
            }),
        }
    }
}

fn compare_fixture(
    fixture: &Fixture,
    left: &Path,
    right: &Path,
    cancelled: impl Fn() -> bool,
) -> io::Result<Comparison> {
    DuplicatePlan::metadata(fixture, left, right)?.verify(
        true,
        4 * MAX_CONTENT_BYTES + 2 * CHUNK as u64,
        cancelled,
        |_| {},
    )
}

#[derive(Debug, PartialEq, Eq, Default)]
struct VerifiedGroups<'a> {
    groups: Vec<Vec<&'a Path>>,
    aliases: usize,
    skipped: usize,
    cancelled: bool,
    bytes_read: u64,
}

fn verify_groups<'a>(
    fixture: &Fixture,
    paths: &[&'a Path],
    content_allowed: bool,
    budget: u64,
    cancelled: impl Fn() -> bool,
    mut progress: impl FnMut(u64),
) -> io::Result<VerifiedGroups<'a>> {
    const MAX_FILES: usize = 32;
    let mut report = VerifiedGroups {
        skipped: paths.len().saturating_sub(MAX_FILES),
        ..Default::default()
    };
    let scope = scan_windows::pin(fixture.root()).map_err(io::Error::other)?;
    if scope.identity != fixture.root_id || !content_allowed {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let mut sizes = BTreeMap::<_, Vec<(&Path, FileVersion)>>::new();
    for path in paths.iter().take(MAX_FILES) {
        if cancelled() {
            report.cancelled = true;
            return Ok(report);
        }
        let Ok(version) = scoped_version(fixture, path) else {
            report.skipped += 1;
            continue;
        };
        let entries = sizes.entry(version.bytes).or_default();
        if entries.iter().any(|(_, known)| version.id == known.id) {
            report.aliases += 1;
        } else {
            entries.push((path, version));
        }
    }
    // Each group is keyed by a representative of byte-equal files with
    // distinct identities. Size and hash remain filters only.
    for bucket in sizes.into_values().filter(|bucket| bucket.len() >= 2) {
        let mut classes: Vec<(FileVersion, Vec<&Path>)> = Vec::new();
        'candidates: for (candidate, version) in bucket {
            for (reference, group) in &mut classes {
                let plan = DuplicatePlan {
                    fixture,
                    left: group[0],
                    right: candidate,
                    left_version: *reference,
                    right_version: version,
                };
                let before = report.bytes_read;
                match plan.verify(true, budget - before, &cancelled, |read| {
                    report.bytes_read = before + read;
                    progress(report.bytes_read);
                }) {
                    Ok(Comparison::Identical) => {
                        group.push(candidate);
                        continue 'candidates;
                    }
                    Ok(Comparison::Different) => {}
                    Ok(Comparison::Cancelled) => {
                        report.cancelled = true;
                        break 'candidates;
                    }
                    _ => {
                        report.skipped += 1;
                        continue 'candidates;
                    }
                }
            }
            classes.push((version, vec![candidate]));
        }
        report.groups.extend(
            classes
                .into_iter()
                .filter_map(|(_, files)| (files.len() > 1).then_some(files)),
        );
        if report.cancelled {
            break;
        }
    }
    Ok(report)
}

#[test]
fn duplicate_groups_keep_verified_files_when_the_total_budget_is_exhausted() {
    let fixture = Fixture::new();
    let first = fixture.file("first", b"same");
    let second = fixture.file("second", b"same");
    let third = fixture.file("third", b"diff");
    let alias = fixture.slot("alias");
    fs::hard_link(&first, &alias).unwrap();
    let scope = [
        first.as_path(),
        second.as_path(),
        alias.as_path(),
        third.as_path(),
    ];
    assert_eq!(
        verify_groups(&fixture, &scope, false, 16, || false, |_| {})
            .unwrap_err()
            .kind(),
        io::ErrorKind::PermissionDenied
    );
    let report = verify_groups(&fixture, &scope, true, 16, || false, |_| {}).unwrap();
    assert_eq!(report.groups, [vec![first.as_path(), second.as_path()]]);
    assert_eq!(report.aliases, 1);
    assert_eq!(report.skipped, 1);
    assert_eq!(report.bytes_read, 16);
}

#[test]
fn duplicate_consent_progress_and_changed_identity_are_checked_before_read() {
    let fixture = Fixture::new();
    let left = fixture.file("left.bin", b"same");
    let right = fixture.file("right.bin", b"same");
    let report = || DuplicatePlan::metadata(&fixture, &left, &right).unwrap();
    assert_eq!(
        report()
            .verify(false, 16, || false, |_| panic!("permission missing"))
            .unwrap(),
        Comparison::RequiresContentConsent
    );
    assert_eq!(
        report()
            .verify(true, 15, || false, |_| panic!("budget missing"))
            .unwrap(),
        Comparison::BudgetExceeded
    );
    let mut progress = Vec::new();
    assert_eq!(
        report()
            .verify(true, 16, || false, |done| progress.push(done))
            .unwrap(),
        Comparison::Identical
    );
    assert_eq!(progress, [4, 8, 12, 16]);
    let pending = report();
    fixture
        .rename_checked(&right, &fixture.slot("old.bin"), identity(&right))
        .unwrap();
    fixture.file("right.bin", b"same");
    assert_eq!(
        pending
            .verify(true, 16, || false, |_| panic!("identity changed"))
            .unwrap(),
        Comparison::Changed
    );
}

#[test]
fn content_checks_distinguish_equal_sizes_hard_links_and_cancelled_reads() {
    let fixture = Fixture::new();
    let a = fixture.file("a.bin", b"aaaa");
    let b = fixture.file("b.bin", b"bbbb");
    let same = fixture.file("same.bin", b"aaaa");
    let alias = fixture.slot("hardlink.bin");
    fs::hard_link(&a, &alias).unwrap();
    assert_eq!(
        compare_fixture(&fixture, &a, &b, || false).unwrap(),
        Comparison::Different
    );
    assert_eq!(
        compare_fixture(&fixture, &a, &same, || false).unwrap(),
        Comparison::Identical
    );
    assert_eq!(
        compare_fixture(&fixture, &a, &alias, || false).unwrap(),
        Comparison::SameIdentity
    );
    assert_eq!(
        compare_fixture(&fixture, &a, &same, || true).unwrap(),
        Comparison::Cancelled
    );
    let big_a = fixture.file("big-a.bin", b"");
    let big_b = fixture.file("big-b.bin", b"");
    for path in [&big_a, &big_b] {
        OpenOptions::new()
            .write(true)
            .open(path)
            .unwrap()
            .set_len(MAX_CONTENT_BYTES + 1)
            .unwrap();
    }
    assert_eq!(
        compare_fixture(&fixture, &big_a, &big_b, || false).unwrap(),
        Comparison::BudgetExceeded
    );
}
