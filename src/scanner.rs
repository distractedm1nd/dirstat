use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crossbeam_channel as channel;
use ignore::WalkBuilder;

use crate::tree::{build_tree, FileTree};

/// A single entry collected during a filesystem scan.
pub struct ScanEntry {
    pub path: PathBuf,
    pub size: u64,
    pub disk_size: u64,
    pub is_dir: bool,
}

/// Scan a directory tree in parallel and return all entries.
///
/// Uses `ignore::WalkParallel` for multi-threaded directory traversal and
/// a crossbeam channel to collect results. Permission-denied errors are
/// silently skipped (the scan continues).
///
/// `counter` is incremented for each entry found (for progress reporting).
/// `current_path` is updated with the path currently being visited.
pub fn scan(
    root: &Path,
    counter: &Arc<AtomicU64>,
    current_path: &Arc<Mutex<PathBuf>>,
) -> Vec<ScanEntry> {
    let (tx, rx) = channel::unbounded::<ScanEntry>();

    let counter_clone = counter.clone();
    let current_path_clone = current_path.clone();

    let walker = WalkBuilder::new(root)
        .hidden(false) // disk analyzer must see hidden files
        .git_ignore(false) // CRITICAL: disable gitignore filtering
        .git_global(false) // disable global gitignore
        .git_exclude(false) // disable .git/info/exclude
        .parents(false) // don't read parent ignore files
        .follow_links(false) // don't follow symlinks (prevents double-counting)
        .build_parallel();

    walker.run(|| {
        let tx = tx.clone();
        let counter = counter_clone.clone();
        let current_path = current_path_clone.clone();

        Box::new(move |entry| {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => return ignore::WalkState::Continue, // SCAN-04: skip errors
            };

            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => return ignore::WalkState::Continue,
            };

            #[cfg(unix)]
            let disk_size = {
                use std::os::unix::fs::MetadataExt;
                meta.blocks() * 512
            };

            #[cfg(not(unix))]
            let disk_size = meta.len();

            let scan_entry = ScanEntry {
                path: entry.into_path(),
                size: meta.len(),
                disk_size,
                is_dir: meta.is_dir(),
            };

            counter.fetch_add(1, Ordering::Relaxed);

            // Update current path tracker (brief lock, minimal contention).
            if let Ok(mut path) = current_path.lock() {
                *path = scan_entry.path.clone();
            }

            let _ = tx.send(scan_entry);
            ignore::WalkState::Continue
        })
    });

    // Drop the sender so the channel closes and the receiver can drain.
    drop(tx);

    rx.iter().collect()
}

/// Convenience: scan a directory and build a FileTree in one call.
pub fn scan_and_build(
    root: &Path,
    counter: &Arc<AtomicU64>,
    current_path: &Arc<Mutex<PathBuf>>,
) -> FileTree {
    let entries = scan(root, counter, current_path);
    build_tree(root, entries)
}
