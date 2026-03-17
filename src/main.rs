mod app;
mod color_map;
mod ext_stats;
mod progress;
mod scanner;
mod size;
mod tree;
mod treemap_widget;
mod tui_tree;
mod ui;

use std::io::stdout;
use std::path::PathBuf;
use std::process;

use clap::Parser;
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::execute;

use app::App;
use progress::{setup_progress, spawn_updater};
use scanner::scan_and_build_with_skip;
use size::SizeMode;

#[derive(Parser)]
#[command(name = "dirstat", about = "Disk usage analyzer with treemap visualization")]
struct Cli {
    /// Directory to scan (default: /)
    #[arg(default_value = "/")]
    path: PathBuf,

    /// Show disk usage (allocated blocks) instead of apparent size
    #[arg(short = 'd', long = "disk-usage")]
    disk_usage: bool,
}

/// Pseudo-filesystem paths to skip when scanning from /.
const PSEUDO_FS: &[&str] = &["/proc", "/sys", "/dev", "/run"];

fn main() {
    let cli = Cli::parse();

    // Validate path.
    if !cli.path.exists() {
        eprintln!("error: path '{}' does not exist", cli.path.display());
        process::exit(1);
    }
    if !cli.path.is_dir() {
        eprintln!("error: '{}' is not a directory", cli.path.display());
        process::exit(1);
    }

    // Build skip list for pseudo-filesystems when scanning /.
    let root = cli.path.canonicalize().unwrap_or_else(|_| cli.path.clone());
    let skip_prefixes: Vec<PathBuf> = if root == PathBuf::from("/") {
        eprintln!(
            "Note: scanning / -- skipping pseudo-filesystems ({})",
            PSEUDO_FS.join(", ")
        );
        PSEUDO_FS.iter().map(PathBuf::from).collect()
    } else {
        Vec::new()
    };

    // Set up progress.
    let (counter, current_path, pb) = setup_progress();
    let (done_flag, updater_handle) = spawn_updater(
        pb.clone(),
        counter.clone(),
        current_path.clone(),
    );

    // Scan.
    let tree = scan_and_build_with_skip(&root, &counter, &current_path, &skip_prefixes);

    // Stop updater thread.
    done_flag.store(true, std::sync::atomic::Ordering::Relaxed);
    let _ = updater_handle.join();

    // Select size mode.
    let mode = if cli.disk_usage {
        SizeMode::DiskUsage
    } else {
        SizeMode::Apparent
    };

    // Launch TUI.
    let mut app = App::new(tree, mode);
    let mut terminal = ratatui::init();
    let _ = execute!(stdout(), EnableMouseCapture);
    let result = app.run(&mut terminal);
    let _ = execute!(stdout(), DisableMouseCapture);
    ratatui::restore();
    if let Err(e) = result {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}
