//! Windows tests for V5. Paths come only from fixtures this module creates.
//! A shared host can still change files in the gap between handle check and
//! path-based rename. The test cannot authorize a production adapter.
use crate::{scan_windows, transaction};
use std::{
    cell::RefCell,
    collections::hash_map::DefaultHasher,
    fs::{self, File, OpenOptions},
    hash::Hasher,
    io::{self, Read, Seek, SeekFrom, Write},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use windows::{
    Win32::Storage::FileSystem::{MOVE_FILE_FLAGS, MoveFileExW},
    core::PCWSTR,
};

pub struct Fixture {
    root: PathBuf,
    entries: RefCell<Vec<PathBuf>>,
}

impl Fixture {
    pub fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "milan-v5-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).expect("allocate exclusive fixture directory");
        Self {
            root,
            entries: RefCell::new(Vec::new()),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn slot(&self, name: &str) -> PathBuf {
        assert!(
            !name.is_empty()
                && name
                    .bytes()
                    .all(|ch| ch.is_ascii_alphanumeric() || b"-_.".contains(&ch))
        );
        assert_ne!(name, ".");
        assert_ne!(name, "..");
        let path = self.root.join(name);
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
        path.parent() == Some(&self.root) && self.entries.borrow().iter().any(|entry| entry == path)
    }

    fn rename_checked(
        &self,
        source: &Path,
        destination: &Path,
        expected: scan_windows::Identity,
    ) -> Result<(), &'static str> {
        if !self.owns(source) || !self.owns(destination) {
            return Err("outside_fixture");
        }
        let root = scan_windows::pin(&self.root).map_err(|_| "scope_changed")?;
        let handle = scan_windows::open_metadata(source).map_err(|_| "target_unavailable")?;
        if scan_windows::identity(&handle).ok() != Some(expected) {
            return Err("changed_target");
        }
        // Opening with the metadata adapter denied DELETE sharing. Release it
        // only in this isolated test adapter before the Win32 move.
        drop(handle);
        drop(root);
        let from: Vec<u16> = source.as_os_str().encode_wide().chain([0]).collect();
        let to: Vec<u16> = destination.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: both inputs are live NUL-terminated UTF-16 fixture paths.
        // Flags are zero, so Windows rejects overwrite and cross-volume copying.
        unsafe {
            MoveFileExW(
                PCWSTR(from.as_ptr()),
                PCWSTR(to.as_ptr()),
                MOVE_FILE_FLAGS(0),
            )
        }
        .map_err(|_| "move_rejected")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for path in self.entries.get_mut() {
            let _ = fs::remove_file(path);
        }
        let _ = fs::remove_dir(&self.root);
    }
}

fn identity(path: &Path) -> scan_windows::Identity {
    scan_windows::identity(&scan_windows::open_metadata(path).unwrap()).unwrap()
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

const MAX_CONTENT_BYTES: u64 = 2 * 1024 * 1024;
const CHUNK: usize = 8192;

#[derive(Debug, PartialEq, Eq)]
enum Comparison {
    Identical,
    Different,
    SameIdentity,
    BudgetExceeded,
    Cancelled,
}

fn interrupted() -> io::Error {
    io::Error::from(io::ErrorKind::Interrupted)
}

// The hash is a fast rejection filter. Exact comparison is required on a match.
fn fingerprint(file: &mut File, size: u64, cancelled: &impl Fn() -> bool) -> io::Result<u64> {
    let mut hasher = DefaultHasher::new();
    let mut remaining = size as usize;
    let mut buffer = [0u8; CHUNK];
    while remaining != 0 {
        if cancelled() {
            return Err(interrupted());
        }
        let count = remaining.min(CHUNK);
        file.read_exact(&mut buffer[..count])?;
        hasher.write(&buffer[..count]);
        remaining -= count;
    }
    file.seek(SeekFrom::Start(0))?;
    Ok(hasher.finish())
}

fn compare_fixture(
    fixture: &Fixture,
    left: &Path,
    right: &Path,
    cancelled: impl Fn() -> bool,
) -> io::Result<Comparison> {
    if !fixture.owns(left) || !fixture.owns(right) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let _root = scan_windows::pin(fixture.root()).map_err(io::Error::other)?;
    let mut left = scan_windows::open_metadata(left).map_err(io::Error::other)?;
    let mut right = scan_windows::open_metadata(right).map_err(io::Error::other)?;
    if scan_windows::identity(&left).map_err(io::Error::other)?
        == scan_windows::identity(&right).map_err(io::Error::other)?
    {
        return Ok(Comparison::SameIdentity);
    }
    let size = left.metadata()?.len();
    if size != right.metadata()?.len() {
        return Ok(Comparison::Different);
    }
    if size > MAX_CONTENT_BYTES {
        return Ok(Comparison::BudgetExceeded);
    }
    let mut compare = || -> io::Result<Comparison> {
        if fingerprint(&mut left, size, &cancelled)? != fingerprint(&mut right, size, &cancelled)? {
            return Ok(Comparison::Different);
        }
        let mut a = [0u8; CHUNK];
        let mut b = [0u8; CHUNK];
        let mut remaining = size as usize;
        while remaining > 0 {
            if cancelled() {
                return Err(interrupted());
            }
            let count = remaining.min(CHUNK);
            left.read_exact(&mut a[..count])?;
            right.read_exact(&mut b[..count])?;
            if a[..count] != b[..count] {
                return Ok(Comparison::Different);
            }
            remaining -= count;
        }
        Ok(Comparison::Identical)
    };
    match compare() {
        Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(Comparison::Cancelled),
        result => result,
    }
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
