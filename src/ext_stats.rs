use std::collections::HashMap;
use std::path::Path;

use crate::tree::FileTree;

/// Aggregated statistics for a single file extension.
#[derive(Debug, Clone)]
pub struct ExtStat {
    pub extension: String,
    pub total_size: u64,
    pub file_count: u64,
}

/// Walk all nodes in `tree`, group files by lowercase extension, and return
/// a Vec of ExtStat sorted by total_size descending.
///
/// Directories are skipped. Files without an extension (including dotfiles)
/// are grouped under "(no ext)".
pub fn aggregate_extensions(tree: &FileTree) -> Vec<ExtStat> {
    let mut acc: HashMap<String, (u64, u64)> = HashMap::new();

    for node in &tree.nodes {
        if node.is_dir {
            continue;
        }
        let ext = Path::new(&node.name)
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_else(|| "(no ext)".to_string());

        let entry = acc.entry(ext).or_insert((0, 0));
        entry.0 += node.size;
        entry.1 += 1;
    }

    let mut result: Vec<ExtStat> = acc
        .into_iter()
        .map(|(extension, (total_size, file_count))| ExtStat {
            extension,
            total_size,
            file_count,
        })
        .collect();

    result.sort_by(|a, b| b.total_size.cmp(&a.total_size));
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::{FileTree, Node};
    use std::ffi::OsString;

    fn make_file(name: &str, size: u64) -> Node {
        Node {
            name: OsString::from(name),
            size,
            disk_size: size,
            is_dir: false,
            parent: Some(0),
            children: vec![],
            file_count: 1,
        }
    }

    #[test]
    fn empty_tree_returns_empty_vec() {
        let tree = FileTree::new(OsString::from("root"));
        let result = aggregate_extensions(&tree);
        assert!(result.is_empty());
    }

    #[test]
    fn groups_by_extension_and_sums_sizes() {
        let mut tree = FileTree::new(OsString::from("root"));
        tree.add_child(0, make_file("a.rs", 100));
        tree.add_child(0, make_file("b.rs", 200));
        tree.add_child(0, make_file("c.toml", 50));
        let result = aggregate_extensions(&tree);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].extension, "rs");
        assert_eq!(result[0].total_size, 300);
        assert_eq!(result[0].file_count, 2);
        assert_eq!(result[1].extension, "toml");
        assert_eq!(result[1].total_size, 50);
        assert_eq!(result[1].file_count, 1);
    }

    #[test]
    fn sorted_by_total_size_descending() {
        let mut tree = FileTree::new(OsString::from("root"));
        tree.add_child(0, make_file("small.txt", 10));
        tree.add_child(0, make_file("big.rs", 1000));
        tree.add_child(0, make_file("medium.md", 500));
        let result = aggregate_extensions(&tree);
        let sizes: Vec<u64> = result.iter().map(|e| e.total_size).collect();
        assert_eq!(sizes, vec![1000, 500, 10]);
    }

    #[test]
    fn directories_are_skipped() {
        let mut tree = FileTree::new(OsString::from("root"));
        tree.add_child(
            0,
            Node {
                name: OsString::from("subdir"),
                size: 9999,
                disk_size: 9999,
                is_dir: true,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.add_child(0, make_file("file.rs", 100));
        let result = aggregate_extensions(&tree);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].extension, "rs");
    }

    #[test]
    fn files_without_extension_map_to_no_ext() {
        let mut tree = FileTree::new(OsString::from("root"));
        tree.add_child(0, make_file("Makefile", 100));
        tree.add_child(0, make_file(".gitignore", 50));
        let result = aggregate_extensions(&tree);
        // .gitignore has extension "gitignore" via Path::extension()
        // Makefile has no extension -> "(no ext)"
        let exts: Vec<&str> = result.iter().map(|e| e.extension.as_str()).collect();
        assert!(exts.contains(&"(no ext)"));
    }

    #[test]
    fn extensions_are_lowercased() {
        let mut tree = FileTree::new(OsString::from("root"));
        tree.add_child(0, make_file("file.RS", 100));
        tree.add_child(0, make_file("other.rs", 200));
        let result = aggregate_extensions(&tree);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].extension, "rs");
        assert_eq!(result[0].total_size, 300);
    }
}
