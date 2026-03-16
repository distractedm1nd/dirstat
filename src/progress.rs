use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use indicatif::{ProgressBar, ProgressStyle};

/// Set up the progress spinner and shared counters.
///
/// Returns:
/// - `counter`: AtomicU64 incremented by scanner threads for each entry found
/// - `current_path`: Mutex<PathBuf> updated by scanner threads with the path being visited
/// - `pb`: the indicatif ProgressBar spinner
pub fn setup_progress() -> (Arc<AtomicU64>, Arc<Mutex<PathBuf>>, ProgressBar) {
    let counter = Arc::new(AtomicU64::new(0));
    let current_path = Arc::new(Mutex::new(PathBuf::new()));

    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.green} [{elapsed_precise}] {msg}")
            .unwrap(),
    );
    pb.enable_steady_tick(Duration::from_millis(100));

    (counter, current_path, pb)
}

/// Update the progress bar message with the current item count and path.
pub fn update_progress(pb: &ProgressBar, counter: &AtomicU64, current_path: &Mutex<PathBuf>) {
    let count = counter.load(Ordering::Relaxed);
    let path_display = match current_path.lock() {
        Ok(path) => {
            let s = path.display().to_string();
            if s.len() > 60 {
                format!("...{}", &s[s.len() - 60..])
            } else {
                s
            }
        }
        Err(_) => String::from("???"),
    };
    pb.set_message(format!("{} items scanned - {}", count, path_display));
}

/// Finish the progress bar with a final count message.
pub fn finish_progress(pb: &ProgressBar, counter: &AtomicU64) {
    let count = counter.load(Ordering::Relaxed);
    pb.finish_with_message(format!("{} items scanned", count));
}

/// Spawn a background thread that updates the progress bar every 100ms.
///
/// Returns the done flag and the join handle. Set the done flag to `true`
/// after the scan completes, then join the handle to clean up.
pub fn spawn_updater(
    pb: ProgressBar,
    counter: Arc<AtomicU64>,
    current_path: Arc<Mutex<PathBuf>>,
) -> (Arc<AtomicBool>, JoinHandle<()>) {
    let done = Arc::new(AtomicBool::new(false));
    let done_clone = done.clone();

    let handle = thread::spawn(move || {
        while !done_clone.load(Ordering::Relaxed) {
            update_progress(&pb, &counter, &current_path);
            thread::sleep(Duration::from_millis(100));
        }
        // Final update before exiting.
        finish_progress(&pb, &counter);
    });

    (done, handle)
}
