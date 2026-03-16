mod progress;
mod scanner;
mod size;
mod tree;

use std::path::PathBuf;
use std::process;
use std::time::Instant;

use clap::Parser;

use progress::{setup_progress, spawn_updater};
use scanner::scan_and_build_with_skip;
use size::{format_size, SizeMode};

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

    let start = Instant::now();

    // Scan.
    let tree = scan_and_build_with_skip(&root, &counter, &current_path, &skip_prefixes);

    // Stop updater thread.
    done_flag.store(true, std::sync::atomic::Ordering::Relaxed);
    let _ = updater_handle.join();

    let duration = start.elapsed();

    // Select size mode.
    let mode = if cli.disk_usage {
        SizeMode::DiskUsage
    } else {
        SizeMode::Apparent
    };

    // Print summary.
    let root_node = &tree.nodes[tree.root];
    let total = mode.select(root_node.size, root_node.disk_size);
    let label = match mode {
        SizeMode::Apparent => "apparent size",
        SizeMode::DiskUsage => "disk usage",
    };
    println!();
    println!(
        "Scanned {} in {:.2}s",
        root.display(),
        duration.as_secs_f64()
    );
    println!(
        "Total {}: {}  ({} items)",
        label,
        format_size(total),
        root_node.file_count
    );
    println!();

    // Print top-level children as a simple table.
    if root_node.children.is_empty() {
        println!("  (empty directory)");
    } else {
        println!("{:<50} {:>10} {:>7} {:>10}", "Name", "Size", "%", "Items");
        println!("{}", "-".repeat(80));

        for &child_id in &root_node.children {
            let child = &tree.nodes[child_id];
            let child_size = mode.select(child.size, child.disk_size);
            let pct = if total > 0 {
                (child_size as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            let name = child.name.to_string_lossy();
            let dir_marker = if child.is_dir { "/" } else { "" };
            println!(
                "{:<50} {:>10} {:>6.1}% {:>10}",
                format!("{}{}", name, dir_marker),
                format_size(child_size),
                pct,
                child.file_count
            );
        }
    }
}
