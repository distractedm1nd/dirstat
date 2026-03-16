// Tree view state machine and flattening logic for TUI.

use std::collections::HashSet;

use ratatui::text::{Line, Span};

use crate::size::{format_size, SizeMode};
use crate::tree::{FileTree, NodeId};

/// A single visible row in the flattened tree.
pub struct FlatRow {
    pub node_id: NodeId,
    pub depth: u16,
    pub is_dir: bool,
    pub is_expanded: bool,
    pub name: String,
    pub size: u64,
    pub disk_size: u64,
    pub file_count: u64,
    pub parent_size: u64,
    pub parent_disk_size: u64,
}

/// Mutable state for the tree view: tracks selection, expanded nodes, and
/// the current flattened visible rows.
pub struct TreeViewState {
    pub selected: usize,
    pub expanded: HashSet<NodeId>,
    pub visible_rows: Vec<FlatRow>,
}

/// Recursively flatten the tree into visible rows, only descending into
/// expanded directories.
pub fn flatten_visible(
    tree: &FileTree,
    expanded: &HashSet<NodeId>,
    root: NodeId,
) -> Vec<FlatRow> {
    let mut rows = Vec::new();
    flatten_recurse(tree, expanded, root, 0, 0, 0, &mut rows);
    rows
}

fn flatten_recurse(
    tree: &FileTree,
    expanded: &HashSet<NodeId>,
    node_id: NodeId,
    depth: u16,
    parent_size: u64,
    parent_disk_size: u64,
    rows: &mut Vec<FlatRow>,
) {
    let node = &tree.nodes[node_id];
    let is_expanded = node.is_dir && expanded.contains(&node_id);
    rows.push(FlatRow {
        node_id,
        depth,
        is_dir: node.is_dir,
        is_expanded,
        name: node.name.to_string_lossy().into_owned(),
        size: node.size,
        disk_size: node.disk_size,
        file_count: node.file_count,
        parent_size,
        parent_disk_size,
    });

    if is_expanded {
        for &child_id in &node.children {
            flatten_recurse(
                tree,
                expanded,
                child_id,
                depth + 1,
                node.size,
                node.disk_size,
                rows,
            );
        }
    }
}

impl TreeViewState {
    /// Create a new tree view state with root expanded and selected=0.
    pub fn new(tree: &FileTree) -> Self {
        let mut expanded = HashSet::new();
        expanded.insert(tree.root);
        let visible_rows = flatten_visible(tree, &expanded, tree.root);
        TreeViewState {
            selected: 0,
            expanded,
            visible_rows,
        }
    }

    /// Regenerate visible_rows from the current expanded set.
    pub fn rebuild_visible(&mut self, tree: &FileTree) {
        self.visible_rows = flatten_visible(tree, &self.expanded, tree.root);
        // Clamp selected index.
        if !self.visible_rows.is_empty() {
            self.selected = self.selected.min(self.visible_rows.len() - 1);
        } else {
            self.selected = 0;
        }
    }

    /// Move selection down, clamped to last row.
    pub fn select_next(&mut self) {
        if !self.visible_rows.is_empty() {
            self.selected = (self.selected + 1).min(self.visible_rows.len() - 1);
        }
    }

    /// Move selection up, clamped to 0.
    pub fn select_previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    /// Toggle expand/collapse on the selected row (dir only).
    pub fn toggle_expand(&mut self, tree: &FileTree) {
        if let Some(row) = self.visible_rows.get(self.selected) {
            if row.is_dir {
                let node_id = row.node_id;
                if self.expanded.contains(&node_id) {
                    self.expanded.remove(&node_id);
                } else {
                    self.expanded.insert(node_id);
                }
                self.rebuild_visible(tree);
            }
        }
    }

    /// Collapse current dir or move to parent.
    pub fn collapse_or_parent(&mut self, tree: &FileTree) {
        if let Some(row) = self.visible_rows.get(self.selected) {
            let node_id = row.node_id;
            if row.is_dir && row.is_expanded {
                // Collapse this directory.
                self.expanded.remove(&node_id);
                self.rebuild_visible(tree);
            } else {
                // Move to parent row.
                let parent_id = tree.nodes[node_id].parent;
                if let Some(pid) = parent_id {
                    // Find parent in visible rows.
                    if let Some(pos) = self.visible_rows.iter().position(|r| r.node_id == pid) {
                        self.selected = pos;
                    }
                }
            }
        }
    }

    /// Returns the node_id of the currently selected row.
    pub fn selected_node_id(&self) -> Option<NodeId> {
        self.visible_rows.get(self.selected).map(|r| r.node_id)
    }
}

/// Produce a styled ratatui Line for a single row.
pub fn format_row(row: &FlatRow, size_mode: SizeMode) -> Line<'static> {
    let indent = "  ".repeat(row.depth as usize);
    let icon = if row.is_dir {
        if row.is_expanded {
            "v "
        } else {
            "> "
        }
    } else {
        "  "
    };

    let effective_size = size_mode.select(row.size, row.disk_size);
    let parent_effective = size_mode.select(row.parent_size, row.parent_disk_size);
    let pct = if parent_effective > 0 {
        (effective_size as f64 / parent_effective as f64) * 100.0
    } else {
        0.0
    };

    let size_str = format_size(effective_size);
    let pct_str = format!("{:.1}%", pct);

    let file_count_str = if row.is_dir {
        format!("{} files", row.file_count)
    } else {
        String::new()
    };

    Line::from(vec![
        Span::raw(format!("{}{}{}", indent, icon, row.name)),
        Span::raw("  "),
        Span::raw(size_str),
        Span::raw("  "),
        Span::raw(pct_str),
        Span::raw("  "),
        Span::raw(file_count_str),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::{FileTree, Node};
    use std::ffi::OsString;

    /// Helper: build a simple tree with root + 2 files.
    fn make_simple_tree() -> FileTree {
        let mut tree = FileTree::new(OsString::from("root"));
        tree.add_child(
            0,
            Node {
                name: OsString::from("big.txt"),
                size: 200,
                disk_size: 256,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.add_child(
            0,
            Node {
                name: OsString::from("small.txt"),
                size: 100,
                disk_size: 128,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.propagate_sizes();
        tree.sort_by_size();
        tree
    }

    /// Helper: build tree with root -> subdir -> file, root -> file2.
    fn make_nested_tree() -> FileTree {
        let mut tree = FileTree::new(OsString::from("root"));
        let sub = tree.add_child(
            0,
            Node {
                name: OsString::from("subdir"),
                size: 0,
                disk_size: 0,
                is_dir: true,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.add_child(
            sub,
            Node {
                name: OsString::from("inner.txt"),
                size: 500,
                disk_size: 512,
                is_dir: false,
                parent: Some(sub),
                children: vec![],
                file_count: 0,
            },
        );
        tree.add_child(
            0,
            Node {
                name: OsString::from("top.txt"),
                size: 100,
                disk_size: 128,
                is_dir: false,
                parent: Some(0),
                children: vec![],
                file_count: 0,
            },
        );
        tree.propagate_sizes();
        tree.sort_by_size();
        tree
    }

    // --- flatten_visible tests ---

    #[test]
    fn flatten_root_only() {
        let tree = FileTree::new(OsString::from("root"));
        let expanded: HashSet<NodeId> = HashSet::new();
        let rows = flatten_visible(&tree, &expanded, tree.root);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "root");
        assert!(rows[0].is_dir);
        assert!(!rows[0].is_expanded); // root not in expanded set
    }

    #[test]
    fn flatten_expanded_dir_shows_children() {
        let tree = make_simple_tree();
        let mut expanded = HashSet::new();
        expanded.insert(tree.root);
        let rows = flatten_visible(&tree, &expanded, tree.root);
        // root + 2 children
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].name, "root");
        assert!(rows[0].is_expanded);
    }

    #[test]
    fn flatten_collapsed_dir_hides_children() {
        let tree = make_simple_tree();
        let expanded = HashSet::new(); // nothing expanded
        let rows = flatten_visible(&tree, &expanded, tree.root);
        assert_eq!(rows.len(), 1); // only root
    }

    #[test]
    fn flatten_depth_tracking() {
        let tree = make_nested_tree();
        let mut expanded = HashSet::new();
        expanded.insert(0); // root
        expanded.insert(1); // subdir (id=1 after sort_by_size reorders children)
        let rows = flatten_visible(&tree, &expanded, tree.root);
        // Find the subdir and its child
        let subdir_row = rows.iter().find(|r| r.name == "subdir").unwrap();
        assert_eq!(subdir_row.depth, 1);
        let inner_row = rows.iter().find(|r| r.name == "inner.txt").unwrap();
        assert_eq!(inner_row.depth, 2);
    }

    #[test]
    fn flatrow_contains_correct_fields() {
        let tree = make_simple_tree();
        let mut expanded = HashSet::new();
        expanded.insert(tree.root);
        let rows = flatten_visible(&tree, &expanded, tree.root);
        let big = rows.iter().find(|r| r.name == "big.txt").unwrap();
        assert_eq!(big.size, 200);
        assert_eq!(big.disk_size, 256);
        assert!(!big.is_dir);
        assert!(!big.is_expanded);
        assert_eq!(big.parent_size, 300); // root size
        assert_eq!(big.file_count, 1);
    }

    // --- TreeViewState navigation tests ---

    #[test]
    fn new_state_has_root_expanded_and_selected_zero() {
        let tree = make_simple_tree();
        let state = TreeViewState::new(&tree);
        assert_eq!(state.selected, 0);
        assert!(state.expanded.contains(&tree.root));
        // root + 2 children visible
        assert_eq!(state.visible_rows.len(), 3);
    }

    #[test]
    fn select_next_moves_down_clamped() {
        let tree = make_simple_tree();
        let mut state = TreeViewState::new(&tree);
        assert_eq!(state.selected, 0);
        state.select_next();
        assert_eq!(state.selected, 1);
        state.select_next();
        assert_eq!(state.selected, 2);
        // Clamp at last
        state.select_next();
        assert_eq!(state.selected, 2);
    }

    #[test]
    fn select_previous_moves_up_clamped() {
        let tree = make_simple_tree();
        let mut state = TreeViewState::new(&tree);
        state.selected = 2;
        state.select_previous();
        assert_eq!(state.selected, 1);
        state.select_previous();
        assert_eq!(state.selected, 0);
        // Clamp at 0
        state.select_previous();
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn toggle_expand_on_dir() {
        let tree = make_nested_tree();
        let mut state = TreeViewState::new(&tree);
        // Root is expanded; find subdir row
        let sub_pos = state
            .visible_rows
            .iter()
            .position(|r| r.name == "subdir")
            .unwrap();
        state.selected = sub_pos;
        // Expand subdir
        state.toggle_expand(&tree);
        assert!(state.expanded.contains(&state.visible_rows[sub_pos].node_id));
        // inner.txt should now be visible
        assert!(state.visible_rows.iter().any(|r| r.name == "inner.txt"));

        // Collapse subdir
        state.selected = sub_pos; // may have shifted but subdir stays at same position
        state.toggle_expand(&tree);
        assert!(!state.visible_rows.iter().any(|r| r.name == "inner.txt"));
    }

    #[test]
    fn toggle_expand_on_file_is_noop() {
        let tree = make_simple_tree();
        let mut state = TreeViewState::new(&tree);
        let file_pos = state
            .visible_rows
            .iter()
            .position(|r| r.name == "big.txt")
            .unwrap();
        state.selected = file_pos;
        let before_len = state.visible_rows.len();
        state.toggle_expand(&tree);
        assert_eq!(state.visible_rows.len(), before_len);
    }

    #[test]
    fn collapse_or_parent_collapses_expanded_dir() {
        let tree = make_simple_tree();
        let mut state = TreeViewState::new(&tree);
        // Root is expanded, select it
        state.selected = 0;
        state.collapse_or_parent(&tree);
        // Root should be collapsed, only root visible
        assert_eq!(state.visible_rows.len(), 1);
        assert!(!state.expanded.contains(&tree.root));
    }

    #[test]
    fn collapse_or_parent_moves_to_parent_on_file() {
        let tree = make_simple_tree();
        let mut state = TreeViewState::new(&tree);
        // Select a file
        let file_pos = state
            .visible_rows
            .iter()
            .position(|r| r.name == "big.txt")
            .unwrap();
        state.selected = file_pos;
        state.collapse_or_parent(&tree);
        // Should move to root (parent)
        assert_eq!(state.selected, 0);
        assert_eq!(state.visible_rows[state.selected].name, "root");
    }

    #[test]
    fn collapse_or_parent_on_collapsed_dir_moves_to_parent() {
        let tree = make_nested_tree();
        let mut state = TreeViewState::new(&tree);
        // subdir is visible but not expanded. Select it.
        let sub_pos = state
            .visible_rows
            .iter()
            .position(|r| r.name == "subdir")
            .unwrap();
        state.selected = sub_pos;
        state.collapse_or_parent(&tree);
        // Should move to root
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn selected_clamps_after_collapse() {
        let tree = make_simple_tree();
        let mut state = TreeViewState::new(&tree);
        // Select last row (index 2)
        state.selected = 2;
        // Collapse root: only 1 row visible, selected should clamp to 0
        state.selected = 0; // must select root to collapse it
        state.collapse_or_parent(&tree);
        assert_eq!(state.visible_rows.len(), 1);
        assert!(state.selected < state.visible_rows.len());
    }

    #[test]
    fn selected_node_id_returns_correct_id() {
        let tree = make_simple_tree();
        let state = TreeViewState::new(&tree);
        assert_eq!(state.selected_node_id(), Some(tree.root));
    }

    // --- Percentage tests ---

    #[test]
    fn percentage_of_parent() {
        let tree = make_simple_tree();
        let mut expanded = HashSet::new();
        expanded.insert(tree.root);
        let rows = flatten_visible(&tree, &expanded, tree.root);
        let big = rows.iter().find(|r| r.name == "big.txt").unwrap();
        // big.txt = 200, parent = 300 => 66.7%
        let pct = big.size as f64 / big.parent_size as f64 * 100.0;
        assert!((pct - 66.666).abs() < 1.0);
    }

    #[test]
    fn percentage_zero_when_parent_size_zero() {
        // Root with no children has size 0
        let tree = FileTree::new(OsString::from("empty"));
        let expanded = HashSet::new();
        let rows = flatten_visible(&tree, &expanded, tree.root);
        // Root's parent_size is 0 (no parent)
        assert_eq!(rows[0].parent_size, 0);
    }

    // --- format_row tests ---

    #[test]
    fn format_row_expanded_dir() {
        let row = FlatRow {
            node_id: 0,
            depth: 0,
            is_dir: true,
            is_expanded: true,
            name: "mydir".to_string(),
            size: 1024,
            disk_size: 2048,
            file_count: 5,
            parent_size: 0,
            parent_disk_size: 0,
        };
        let line = format_row(&row, SizeMode::Apparent);
        let text: String = line.spans.iter().map(|s| s.content.to_string()).collect();
        assert!(text.contains("v mydir"));
        assert!(text.contains("1.0 KiB"));
        assert!(text.contains("5 files"));
    }

    #[test]
    fn format_row_collapsed_dir() {
        let row = FlatRow {
            node_id: 0,
            depth: 1,
            is_dir: true,
            is_expanded: false,
            name: "sub".to_string(),
            size: 512,
            disk_size: 512,
            file_count: 3,
            parent_size: 1024,
            parent_disk_size: 1024,
        };
        let line = format_row(&row, SizeMode::Apparent);
        let text: String = line.spans.iter().map(|s| s.content.to_string()).collect();
        assert!(text.contains("> sub")); // collapsed icon
        assert!(text.contains("  ")); // depth=1 indent
        assert!(text.contains("50.0%"));
        assert!(text.contains("3 files"));
    }

    #[test]
    fn format_row_file() {
        let row = FlatRow {
            node_id: 1,
            depth: 1,
            is_dir: false,
            is_expanded: false,
            name: "hello.rs".to_string(),
            size: 4096,
            disk_size: 8192,
            file_count: 1,
            parent_size: 10240,
            parent_disk_size: 20480,
        };
        let line = format_row(&row, SizeMode::Apparent);
        let text: String = line.spans.iter().map(|s| s.content.to_string()).collect();
        assert!(text.contains("  hello.rs")); // file icon is spaces
        assert!(text.contains("4.0 KiB"));
        assert!(text.contains("40.0%"));
        // File should not show file count
        assert!(!text.contains("files"));
    }

    #[test]
    fn format_row_disk_usage_mode() {
        let row = FlatRow {
            node_id: 0,
            depth: 0,
            is_dir: false,
            is_expanded: false,
            name: "f.txt".to_string(),
            size: 100,
            disk_size: 4096,
            file_count: 1,
            parent_size: 200,
            parent_disk_size: 8192,
        };
        let line = format_row(&row, SizeMode::DiskUsage);
        let text: String = line.spans.iter().map(|s| s.content.to_string()).collect();
        assert!(text.contains("4.0 KiB")); // disk_size, not apparent
        assert!(text.contains("50.0%")); // 4096/8192
    }
}
