use std::io;
use std::path::Path;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::style::Color;
use ratatui::DefaultTerminal;

use crate::color_map::ExtensionColorMap;
use crate::ext_stats::{self, ExtStat};
use crate::size::SizeMode;
use crate::tree::FileTree;
use crate::tui_tree::TreeViewState;
use crate::ui;

/// Application state for the TUI.
pub struct App {
    pub tree: FileTree,
    pub size_mode: SizeMode,
    pub tree_state: TreeViewState,
    pub should_quit: bool,
    pub color_map: ExtensionColorMap,
    pub ext_stats: Vec<ExtStat>,
}

impl App {
    /// Create a new App from a scanned FileTree and size mode.
    pub fn new(tree: FileTree, size_mode: SizeMode) -> Self {
        let tree_state = TreeViewState::new(&tree);
        let ext_stats = ext_stats::aggregate_extensions(&tree);
        App {
            tree,
            size_mode,
            tree_state,
            should_quit: false,
            color_map: ExtensionColorMap::new(),
            ext_stats,
        }
    }

    /// Build treemap items from the root's direct children.
    ///
    /// Returns (name, size, color) tuples for each child node.
    pub fn treemap_items(&mut self) -> Vec<(String, u64, Color)> {
        let children = self.tree.nodes[self.tree.root].children.clone();
        let mut items = Vec::new();

        for &child_id in &children {
            let child = &self.tree.nodes[child_id];
            let name = child.name.to_string_lossy().into_owned();
            let size = self.size_mode.select(child.size, child.disk_size);

            let ext = if child.is_dir {
                "(dir)".to_string()
            } else {
                Path::new(&child.name)
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_else(|| "(no ext)".to_string())
            };

            let color = self.color_map.get_or_assign(&ext);
            items.push((name, size, color));
        }

        items
    }

    /// Handle a single key press.
    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Up | KeyCode::Char('k') => self.tree_state.select_previous(),
            KeyCode::Down | KeyCode::Char('j') => self.tree_state.select_next(),
            KeyCode::Enter => self.tree_state.toggle_expand(&self.tree),
            KeyCode::Backspace => self.tree_state.collapse_or_parent(&self.tree),
            _ => {}
        }
    }

    /// Run the main event loop: draw, poll events, handle keys.
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            terminal.draw(|frame| ui::draw(frame, self))?;

            if event::poll(Duration::from_millis(100))? {
                if let Event::Key(key_event) = event::read()? {
                    if key_event.kind == KeyEventKind::Press {
                        self.handle_key(key_event.code);
                    }
                }
            }

            if self.should_quit {
                break;
            }
        }
        Ok(())
    }
}
