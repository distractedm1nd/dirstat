use std::collections::HashMap;
use std::ffi::OsString;
use std::path::Path;

use crate::scanner::ScanEntry;

/// Index into the FileTree's node arena.
pub type NodeId = usize;

/// A single node in the filesystem tree.
pub struct Node {
    pub name: OsString,
    pub size: u64,
    pub disk_size: u64,
    pub is_dir: bool,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub file_count: u64,
}

/// Arena-based filesystem tree. Nodes are stored in a Vec and reference
/// each other by index (NodeId).
pub struct FileTree {
    pub nodes: Vec<Node>,
    pub root: NodeId,
}

impl FileTree {
    /// Create a new tree with a single root directory node.
    pub fn new(root_name: OsString) -> Self {
        let root = Node {
            name: root_name,
            size: 0,
            disk_size: 0,
            is_dir: true,
            parent: None,
            children: Vec::new(),
            file_count: 0,
        };
        FileTree {
            nodes: vec![root],
            root: 0,
        }
    }

    /// Add a child node under the given parent. Returns the new node's id.
    pub fn add_child(&mut self, parent: NodeId, node: Node) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(node);
        self.nodes[parent].children.push(id);
        id
    }

    /// Bottom-up pass: propagate sizes from children to parents.
    ///
    /// Each directory's size and disk_size become the sum of its children's
    /// values. file_count is the sum of children's file_count, where
    /// non-directory nodes count as 1.
    pub fn propagate_sizes(&mut self) {
        // Process in reverse index order so children are handled before parents.
        for i in (0..self.nodes.len()).rev() {
            if !self.nodes[i].is_dir {
                // Files count as 1 for file_count.
                self.nodes[i].file_count = 1;
                continue;
            }
            let children = self.nodes[i].children.clone();
            let mut size_sum = 0u64;
            let mut disk_sum = 0u64;
            let mut fc_sum = 0u64;
            for &child in &children {
                size_sum += self.nodes[child].size;
                disk_sum += self.nodes[child].disk_size;
                fc_sum += self.nodes[child].file_count;
            }
            self.nodes[i].size = size_sum;
            self.nodes[i].disk_size = disk_sum;
            self.nodes[i].file_count = fc_sum;
        }
    }

    /// Sort each node's children by size descending.
    pub fn sort_by_size(&mut self) {
        for i in 0..self.nodes.len() {
            // Collect (child_id, size) pairs to avoid borrow checker issues.
            let mut child_sizes: Vec<(NodeId, u64)> = self.nodes[i]
                .children
                .iter()
                .map(|&cid| (cid, self.nodes[cid].size))
                .collect();
            child_sizes.sort_by(|a, b| b.1.cmp(&a.1));
            self.nodes[i].children = child_sizes.into_iter().map(|(id, _)| id).collect();
        }
    }
}

/// Build a FileTree from a root path and a flat list of scan entries.
///
/// Entries are sorted by path depth (component count) to ensure parents
/// are inserted before children. Entries whose parent is not in the map
/// are skipped. After insertion, sizes are propagated bottom-up and
/// children are sorted by size descending.
pub fn build_tree(root: &Path, entries: Vec<ScanEntry>) -> FileTree {
    let mut tree = FileTree::new(root.as_os_str().to_owned());
    let mut path_map: HashMap<std::path::PathBuf, NodeId> = HashMap::new();
    path_map.insert(root.to_path_buf(), tree.root);

    // Sort entries by depth (component count) so parents come first.
    let mut entries = entries;
    entries.sort_by_key(|e| e.path.components().count());

    for entry in entries {
        if entry.path == root {
            continue;
        }

        let parent_path = match entry.path.parent() {
            Some(p) => p.to_path_buf(),
            None => continue,
        };

        let parent_id = match path_map.get(&parent_path) {
            Some(&id) => id,
            None => continue, // orphan entry, skip
        };

        let node = Node {
            name: entry
                .path
                .file_name()
                .unwrap_or_default()
                .to_owned(),
            size: entry.size,
            disk_size: entry.disk_size,
            is_dir: entry.is_dir,
            parent: Some(parent_id),
            children: Vec::new(),
            file_count: 0,
        };

        let id = tree.add_child(parent_id, node);
        if entry.is_dir {
            path_map.insert(entry.path, id);
        }
    }

    // Drop the HashMap before propagation (no longer needed).
    drop(path_map);

    tree.propagate_sizes();
    tree.sort_by_size();
    tree
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::PathBuf;

    #[test]
    fn new_creates_root_at_index_zero() {
        let tree = FileTree::new(OsString::from("root"));
        assert_eq!(tree.root, 0);
        assert_eq!(tree.nodes.len(), 1);
        assert_eq!(tree.nodes[0].name, OsString::from("root"));
        assert!(tree.nodes[0].is_dir);
    }

    #[test]
    fn add_child_returns_incrementing_ids_and_sets_parent() {
        let mut tree = FileTree::new(OsString::from("root"));
        let id1 = tree.add_child(
            0,
            Node {
                name: OsString::from("a"),
                size: 10,
                disk_size: 12,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        let id2 = tree.add_child(
            0,
            Node {
                name: OsString::from("b"),
                size: 20,
                disk_size: 24,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(tree.nodes[0].children, vec![1, 2]);
        assert_eq!(tree.nodes[1].parent, Some(0));
    }

    #[test]
    fn propagate_sizes_single_level() {
        let mut tree = FileTree::new(OsString::from("root"));
        tree.add_child(
            0,
            Node {
                name: OsString::from("a"),
                size: 100,
                disk_size: 120,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.add_child(
            0,
            Node {
                name: OsString::from("b"),
                size: 200,
                disk_size: 240,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.propagate_sizes();
        assert_eq!(tree.nodes[0].size, 300);
        assert_eq!(tree.nodes[0].disk_size, 360);
        assert_eq!(tree.nodes[0].file_count, 2);
    }

    #[test]
    fn propagate_sizes_multi_level() {
        let mut tree = FileTree::new(OsString::from("root"));
        // Add a subdirectory under root.
        let subdir = tree.add_child(
            0,
            Node {
                name: OsString::from("sub"),
                size: 0,
                disk_size: 0,
                is_dir: true,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        // Add a file under the subdirectory.
        tree.add_child(
            subdir,
            Node {
                name: OsString::from("file.txt"),
                size: 500,
                disk_size: 512,
                is_dir: false,
                parent: Some(subdir),
                children: vec![],
                file_count: 0,
            },
        );
        tree.propagate_sizes();
        // Sub-directory should have the file's size.
        assert_eq!(tree.nodes[subdir].size, 500);
        assert_eq!(tree.nodes[subdir].disk_size, 512);
        assert_eq!(tree.nodes[subdir].file_count, 1);
        // Root should also have the file's size (propagated through subdir).
        assert_eq!(tree.nodes[0].size, 500);
        assert_eq!(tree.nodes[0].disk_size, 512);
        assert_eq!(tree.nodes[0].file_count, 1);
    }

    #[test]
    fn sort_by_size_orders_children_descending() {
        let mut tree = FileTree::new(OsString::from("root"));
        tree.add_child(
            0,
            Node {
                name: OsString::from("small"),
                size: 10,
                disk_size: 10,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.add_child(
            0,
            Node {
                name: OsString::from("big"),
                size: 1000,
                disk_size: 1000,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.add_child(
            0,
            Node {
                name: OsString::from("medium"),
                size: 500,
                disk_size: 500,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.sort_by_size();
        let names: Vec<&str> = tree.nodes[0]
            .children
            .iter()
            .map(|&id| tree.nodes[id].name.to_str().unwrap())
            .collect();
        assert_eq!(names, vec!["big", "medium", "small"]);
    }

    #[test]
    fn build_tree_from_entries() {
        let root = PathBuf::from("/test");
        let entries = vec![
            ScanEntry {
                path: PathBuf::from("/test"),
                size: 0,
                disk_size: 0,
                is_dir: true,
            },
            ScanEntry {
                path: PathBuf::from("/test/sub"),
                size: 0,
                disk_size: 0,
                is_dir: true,
            },
            ScanEntry {
                path: PathBuf::from("/test/sub/file.txt"),
                size: 100,
                disk_size: 120,
                is_dir: false,
            },
            ScanEntry {
                path: PathBuf::from("/test/other.txt"),
                size: 200,
                disk_size: 240,
                is_dir: false,
            },
        ];
        let tree = build_tree(&root, entries);
        // Root should have total size = 300.
        assert_eq!(tree.nodes[tree.root].size, 300);
        assert_eq!(tree.nodes[tree.root].disk_size, 360);
        assert_eq!(tree.nodes[tree.root].file_count, 2);
        // Root's first child should be the larger one (other.txt at 200).
        let first_child = tree.nodes[tree.root].children[0];
        assert_eq!(
            tree.nodes[first_child].name,
            OsString::from("other.txt")
        );
    }
}
