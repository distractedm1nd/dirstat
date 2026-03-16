use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

/// A single entry collected during a filesystem scan.
pub struct ScanEntry {
    pub path: PathBuf,
    pub size: u64,
    pub disk_size: u64,
    pub is_dir: bool,
}

/// Scan a directory tree in parallel and return all entries.
/// `counter` is incremented for each entry found (for progress reporting).
/// `current_path` is updated with the path currently being visited.
pub fn scan(
    _root: &Path,
    _counter: &Arc<AtomicU64>,
    _current_path: &Arc<Mutex<PathBuf>>,
) -> Vec<ScanEntry> {
    vec![] // Stub -- replaced in Task 2
}
