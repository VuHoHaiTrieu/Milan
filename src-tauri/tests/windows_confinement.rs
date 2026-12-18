#![cfg(windows)]
#[path = "../src/scan_limits.rs"]
pub mod scan_limits;
#[path = "../src/scan_windows.rs"]
mod scan_windows;

fn fixture() -> (std::sync::MutexGuard<'static, ()>, std::path::PathBuf) {
    // Other fixture tests pin the same ancestors without write sharing.
    // Keep those handles from conflicting with this suite's rename assertions.
    static FIXTURE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let guard = FIXTURE.lock().unwrap();
    let fixture_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .join(".milan-test-temp")
        .join("confinement");
    std::fs::create_dir_all(&fixture_root).unwrap();
    let root = fixture_root.join(format!(
        "milan-confinement-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    (guard, root)
}
#[test]
fn rejects_relative_parent_and_network_namespaces() {
    for path in [
        "relative",
        "D:\\one\\..\\two",
        "\\\\server\\share",
        "\\\\.\\PhysicalDrive0",
    ] {
        assert!(scan_windows::pin(std::path::Path::new(path)).is_err());
    }
}
#[test]
fn pinned_directory_prevents_replacement_and_identity_detects_stale_scope() {
    let (_fixture, root) = fixture();
    let moved = root.with_extension("moved");
    let guard = scan_windows::pin(&root).unwrap();
    let identity = guard.identity;
    assert!(
        std::fs::rename(&root, &moved).is_err(),
        "pinned scope must not be replaceable"
    );
    let history_pin = scan_windows::pin(&root).unwrap();
    assert_eq!(history_pin.identity, identity);
    drop(guard);
    assert!(
        std::fs::rename(&root, &moved).is_err(),
        "the remaining history pin must still protect the directory"
    );
    drop(history_pin);
    std::fs::rename(&root, &moved).unwrap();
    std::fs::create_dir(&root).unwrap();
    assert_ne!(scan_windows::pin(&root).unwrap().identity, identity);
    std::fs::remove_dir(root).unwrap();
    std::fs::remove_dir(moved).unwrap();
}

#[test]
fn metadata_distinguishes_hard_link_aliases_from_separate_files() {
    let (_fixture, root) = fixture();
    let original = root.join("original.bin");
    let alias = root.join("alias.bin");
    std::fs::write(&original, b"test-owned content").unwrap();
    {
        let handle = scan_windows::open_metadata(&original).unwrap();
        assert!(scan_windows::single_link(&handle).unwrap());
    }
    std::fs::hard_link(&original, &alias).unwrap();
    {
        let original = scan_windows::open_metadata(&original).unwrap();
        let alias = scan_windows::open_metadata(&alias).unwrap();
        assert!(!scan_windows::single_link(&original).unwrap());
        assert_eq!(
            scan_windows::identity(&original),
            scan_windows::identity(&alias)
        );
    }
    std::fs::remove_file(alias).unwrap();
    std::fs::remove_file(original).unwrap();
    std::fs::remove_dir(root).unwrap();
}
#[test]
fn unicode_long_paths_and_busy_file_fail_closed() {
    use std::os::windows::fs::OpenOptionsExt;
    let (_fixture, root) = fixture();
    let mut path = root.clone();
    for _ in 0..16 {
        path.push("Unicode-越南-abcdef");
    }
    std::fs::create_dir_all(&path).unwrap();
    let guard = scan_windows::pin(&path).unwrap();
    assert!(guard.path.as_os_str().len() > 260);
    drop(guard);
    let file = root.join("busy");
    std::fs::write(&file, b"fixture").unwrap();
    let writer = std::fs::OpenOptions::new()
        .write(true)
        .share_mode(7)
        .open(&file)
        .unwrap();
    assert!(scan_windows::open_metadata(&file).is_err());
    drop(writer);
    assert_eq!(std::fs::read(&file).unwrap(), b"fixture");
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn symbolic_link_scope_is_rejected() {
    let (_fixture, root) = fixture();
    let link = root.join("link");
    let target = root.join("target");
    std::fs::create_dir(&target).unwrap();
    std::os::windows::fs::symlink_dir(&target, &link)
        .expect("symbolic-link fixture requires existing Windows privilege; do not elevate or silently skip");
    assert!(scan_windows::pin(&link).is_err());
    std::fs::remove_dir(&link).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "requires the isolated junction fixture prepared by Test-WindowsConfinement.ps1"]
fn junction_scope_and_child_are_rejected() {
    use std::os::windows::fs::MetadataExt;
    let root = std::path::PathBuf::from(
        std::env::var_os("MILAN_JUNCTION_FIXTURE").expect("fixture path required"),
    );
    let link = root.join("link");
    assert_ne!(
        std::fs::symlink_metadata(&link).unwrap().file_attributes() & 0x400,
        0,
        "must test a real reparse point"
    );
    assert!(scan_windows::pin(&link).is_err());
    assert!(scan_windows::open_metadata(&link).is_err());
    assert!(root.join("target").is_dir());
}
