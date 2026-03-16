use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tempfile::TempDir;

use dirstat::scanner::{scan, ScanEntry};
use dirstat::tree::build_tree;

/// Create a tempdir with a known structure:
///   root/
///     sub/
///       file_a.txt  (10 bytes)
///       file_b.txt  (20 bytes)
///     file_c.txt    (30 bytes)
fn create_test_dir() -> TempDir {
    let dir = TempDir::new().expect("failed to create tempdir");
    let root = dir.path();

    fs::create_dir(root.join("sub")).unwrap();

    let mut f = fs::File::create(root.join("sub/file_a.txt")).unwrap();
    f.write_all(&[b'a'; 10]).unwrap();

    let mut f = fs::File::create(root.join("sub/file_b.txt")).unwrap();
    f.write_all(&[b'b'; 20]).unwrap();

    let mut f = fs::File::create(root.join("file_c.txt")).unwrap();
    f.write_all(&[b'c'; 30]).unwrap();

    dir
}

fn make_counter() -> Arc<AtomicU64> {
    Arc::new(AtomicU64::new(0))
}

fn make_current_path() -> Arc<Mutex<PathBuf>> {
    Arc::new(Mutex::new(PathBuf::new()))
}

#[test]
fn scan_produces_correct_entry_count() {
    let dir = create_test_dir();
    let counter = make_counter();
    let current_path = make_current_path();

    let entries = scan(dir.path(), &counter, &current_path);

    // 1 root dir + 1 subdir + 3 files = 5 entries
    // (root may or may not be included depending on walker behavior,
    //  so check at least 4 non-root entries)
    assert!(
        entries.len() >= 4,
        "expected at least 4 entries, got {}",
        entries.len()
    );
}

#[test]
fn scan_finds_all_files_with_correct_sizes() {
    let dir = create_test_dir();
    let counter = make_counter();
    let current_path = make_current_path();

    let entries = scan(dir.path(), &counter, &current_path);

    let file_entries: Vec<&ScanEntry> = entries.iter().filter(|e| !e.is_dir).collect();
    assert_eq!(file_entries.len(), 3, "expected 3 files");

    // Check that all expected files are present.
    let mut sizes: Vec<u64> = file_entries.iter().map(|e| e.size).collect();
    sizes.sort();
    assert_eq!(sizes, vec![10, 20, 30]);
}

#[test]
fn scan_handles_permission_denied() {
    let dir = create_test_dir();
    let root = dir.path();

    // Create an unreadable directory.
    let denied = root.join("denied");
    fs::create_dir(&denied).unwrap();
    let mut f = fs::File::create(denied.join("secret.txt")).unwrap();
    f.write_all(b"secret").unwrap();
    drop(f);

    // Remove read + execute permission.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&denied, fs::Permissions::from_mode(0o000)).unwrap();
    }

    let counter = make_counter();
    let current_path = make_current_path();

    // Should not panic.
    let entries = scan(root, &counter, &current_path);

    // Readable files should still be found.
    let file_entries: Vec<&ScanEntry> = entries
        .iter()
        .filter(|e| !e.is_dir && !e.path.starts_with(&denied))
        .collect();
    assert!(
        file_entries.len() >= 3,
        "expected at least 3 readable files, got {}",
        file_entries.len()
    );

    // Restore permissions so tempdir cleanup works.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&denied, fs::Permissions::from_mode(0o755));
    }
}

#[test]
fn scan_captures_disk_size() {
    let dir = create_test_dir();
    let counter = make_counter();
    let current_path = make_current_path();

    let entries = scan(dir.path(), &counter, &current_path);

    let file_entries: Vec<&ScanEntry> = entries.iter().filter(|e| !e.is_dir).collect();
    for entry in &file_entries {
        // disk_size should be non-zero (at least one block allocated).
        assert!(
            entry.disk_size > 0,
            "disk_size should be > 0 for {}",
            entry.path.display()
        );
    }
}

#[test]
fn full_pipeline_scan_to_tree() {
    let dir = create_test_dir();
    let counter = make_counter();
    let current_path = make_current_path();

    let entries = scan(dir.path(), &counter, &current_path);
    let tree = build_tree(dir.path(), entries);

    // Root size should equal sum of file sizes (10 + 20 + 30 = 60).
    assert_eq!(
        tree.nodes[tree.root].size, 60,
        "root size should be sum of all file sizes"
    );
    assert_eq!(tree.nodes[tree.root].file_count, 3);
}

#[test]
fn scan_updates_current_path_tracker() {
    let dir = create_test_dir();
    let counter = make_counter();
    let current_path = make_current_path();

    let _ = scan(dir.path(), &counter, &current_path);

    // After scan completes, current_path should contain a valid (non-empty) path.
    let path = current_path.lock().unwrap();
    assert!(
        !path.as_os_str().is_empty(),
        "current_path should be non-empty after scan"
    );
}

#[test]
fn scan_counter_increments() {
    let dir = create_test_dir();
    let counter = make_counter();
    let current_path = make_current_path();

    let _ = scan(dir.path(), &counter, &current_path);

    // Counter should have been incremented at least once per entry.
    assert!(
        counter.load(Ordering::Relaxed) >= 4,
        "counter should be >= 4, got {}",
        counter.load(Ordering::Relaxed)
    );
}
