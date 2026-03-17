use std::io;
use std::path::Path;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, MouseButton, MouseEventKind};
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::DefaultTerminal;

use crate::color_map::ExtensionColorMap;
use crate::size::SizeMode;
use crate::tree::{FileTree, NodeId};
use crate::treemap_widget::{compute_treemap_blocks, TreemapBlock};
use crate::tui_tree::TreeViewState;
use crate::ui;

/// A single treemap entry with metadata for hover/click interactions.
#[derive(Clone)]
pub struct TreemapEntry {
    pub name: String,
    pub color: Color,
    /// The node_id in the FileTree for this entry.
    pub node_id: NodeId,
    /// Index of the top-level parent group (direct child of the context node).
    pub top_group: usize,
}

/// Application state for the TUI.
pub struct App {
    pub tree: FileTree,
    pub size_mode: SizeMode,
    pub tree_state: TreeViewState,
    pub should_quit: bool,
    pub color_map: ExtensionColorMap,
    /// How many levels deep to expand directories in the treemap.
    pub treemap_depth: u32,
    /// Current mouse position (column, row).
    pub mouse_pos: (u16, u16),
    /// Computed treemap blocks from the last render, for hit-testing.
    pub last_blocks: Vec<TreemapBlock>,
    /// Treemap entries matching last_blocks by index.
    pub last_entries: Vec<TreemapEntry>,
    /// The treemap inner area from last render.
    pub last_treemap_area: Rect,
}

impl App {
    pub fn new(tree: FileTree, size_mode: SizeMode) -> Self {
        let tree_state = TreeViewState::new(&tree);
        App {
            tree,
            size_mode,
            tree_state,
            should_quit: false,
            color_map: ExtensionColorMap::new(),
            treemap_depth: 1,
            mouse_pos: (0, 0),
            last_blocks: Vec::new(),
            last_entries: Vec::new(),
            last_treemap_area: Rect::default(),
        }
    }

    /// Return the context node for the treemap.
    fn treemap_context_node(&self) -> NodeId {
        let node_id = self
            .tree_state
            .selected_node_id()
            .unwrap_or(self.tree.root);
        if self.tree.nodes[node_id].is_dir {
            node_id
        } else {
            self.tree.nodes[node_id].parent.unwrap_or(self.tree.root)
        }
    }

    /// Compute hierarchical treemap layout. Each expanded directory subdivides
    /// only the rectangle it was allocated, preserving proportional sizes.
    pub fn compute_hierarchical_treemap(
        &mut self,
        area: Rect,
    ) -> (Vec<TreemapBlock>, Vec<TreemapEntry>) {
        let context = self.treemap_context_node();
        let mut blocks = Vec::new();
        let mut entries = Vec::new();
        self.layout_children(context, area, self.treemap_depth, None, &mut blocks, &mut entries);
        (blocks, entries)
    }

    /// Lay out children of `parent_id` within `area`. If `remaining > 1`,
    /// directories are recursively subdivided within their allocated rectangle.
    fn layout_children(
        &mut self,
        parent_id: NodeId,
        area: Rect,
        remaining: u32,
        top_group_override: Option<usize>,
        blocks: &mut Vec<TreemapBlock>,
        entries: &mut Vec<TreemapEntry>,
    ) {
        let children = self.tree.nodes[parent_id].children.clone();
        if children.is_empty() || area.width == 0 || area.height == 0 {
            return;
        }

        // Build items for treemap layout (all direct children, including dirs
        // that will be expanded — they need their space allocated first).
        let items: Vec<(String, u64, Color)> = children
            .iter()
            .map(|&child_id| {
                let child = &self.tree.nodes[child_id];
                let name = child.name.to_string_lossy().into_owned();
                let size = self.size_mode.select(child.size, child.disk_size);
                let color_key = if child.is_dir {
                    format!("dir:{}", name)
                } else {
                    Path::new(&child.name)
                        .extension()
                        .map(|e| e.to_string_lossy().to_lowercase())
                        .unwrap_or_else(|| "(no ext)".to_string())
                };
                let color = self.color_map.get_or_assign(&color_key);
                (name, size, color)
            })
            .collect();

        let child_blocks = compute_treemap_blocks(&items, area);

        for (i, tb) in child_blocks.iter().enumerate() {
            let child_id = children[i];
            let child = &self.tree.nodes[child_id];
            let group = top_group_override.unwrap_or(i);

            if child.is_dir && remaining > 1 && !child.children.is_empty() {
                // Recursively subdivide this directory's rectangle.
                self.layout_children(
                    child_id,
                    tb.rect,
                    remaining - 1,
                    Some(group),
                    blocks,
                    entries,
                );
            } else {
                blocks.push(tb.clone());
                entries.push(TreemapEntry {
                    name: tb.label.clone(),
                    color: tb.color,
                    node_id: child_id,
                    top_group: group,
                });
            }
        }
    }

    /// Find the block index under the mouse cursor, if any.
    pub fn hovered_block_index(&self) -> Option<usize> {
        let (mx, my) = self.mouse_pos;
        self.last_blocks.iter().position(|b| {
            mx >= b.rect.x
                && mx < b.rect.x + b.rect.width
                && my >= b.rect.y
                && my < b.rect.y + b.rect.height
        })
    }

    /// Build the full path from root to a node.
    pub fn node_path(&self, node_id: NodeId) -> String {
        let mut parts = Vec::new();
        let mut current = node_id;
        loop {
            parts.push(self.tree.nodes[current].name.to_string_lossy().into_owned());
            match self.tree.nodes[current].parent {
                Some(p) => current = p,
                None => break,
            }
        }
        parts.reverse();
        if parts.len() == 1 {
            parts[0].clone()
        } else {
            let root = &parts[0];
            let rest = &parts[1..];
            if root.ends_with('/') {
                format!("{}{}", root, rest.join("/"))
            } else {
                format!("{}/{}", root, rest.join("/"))
            }
        }
    }

    /// Navigate the tree view to a given node's containing directory.
    pub fn navigate_to_node(&mut self, node_id: NodeId) {
        let target_dir = if self.tree.nodes[node_id].is_dir {
            node_id
        } else {
            self.tree.nodes[node_id].parent.unwrap_or(self.tree.root)
        };

        // Expand all ancestors from root down to target_dir
        let mut ancestors = Vec::new();
        let mut current = target_dir;
        loop {
            ancestors.push(current);
            match self.tree.nodes[current].parent {
                Some(p) => current = p,
                None => break,
            }
        }
        for &anc in ancestors.iter().rev() {
            if self.tree.nodes[anc].is_dir {
                self.tree_state.expanded.insert(anc);
            }
        }
        self.tree_state.rebuild_visible(&self.tree);

        if let Some(pos) = self
            .tree_state
            .visible_rows
            .iter()
            .position(|r| r.node_id == target_dir)
        {
            self.tree_state.selected = pos;
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Up | KeyCode::Char('k') => self.tree_state.select_previous(),
            KeyCode::Down | KeyCode::Char('j') => self.tree_state.select_next(),
            KeyCode::Enter => self.tree_state.toggle_expand(&self.tree),
            KeyCode::Backspace => self.tree_state.collapse_or_parent(&self.tree),
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.treemap_depth = self.treemap_depth.saturating_add(1).min(10);
            }
            KeyCode::Char('-') => {
                self.treemap_depth = self.treemap_depth.saturating_sub(1).max(1);
            }
            _ => {}
        }
    }

    pub fn handle_mouse(&mut self, kind: MouseEventKind, col: u16, row: u16) {
        match kind {
            MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                self.mouse_pos = (col, row);
            }
            MouseEventKind::Down(MouseButton::Left) => {
                self.mouse_pos = (col, row);
                if let Some(idx) = self.hovered_block_index() {
                    if let Some(entry) = self.last_entries.get(idx) {
                        let node_id = entry.node_id;
                        self.navigate_to_node(node_id);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            terminal.draw(|frame| ui::draw(frame, self))?;

            // Wait for at least one event.
            if event::poll(Duration::from_millis(100))? {
                self.process_event(event::read()?);

                // Drain all remaining queued events before re-rendering.
                // This prevents mouse move events from piling up and causing lag.
                while event::poll(Duration::ZERO)? {
                    self.process_event(event::read()?);
                }
            }

            if self.should_quit {
                break;
            }
        }
        Ok(())
    }

    fn process_event(&mut self, ev: Event) {
        match ev {
            Event::Key(key_event) => {
                if key_event.kind == KeyEventKind::Press {
                    self.handle_key(key_event.code);
                }
            }
            Event::Mouse(mouse_event) => {
                self.handle_mouse(mouse_event.kind, mouse_event.column, mouse_event.row);
            }
            _ => {}
        }
    }
}
