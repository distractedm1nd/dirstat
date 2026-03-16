use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;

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
}

impl App {
    /// Create a new App from a scanned FileTree and size mode.
    pub fn new(tree: FileTree, size_mode: SizeMode) -> Self {
        let tree_state = TreeViewState::new(&tree);
        App {
            tree,
            size_mode,
            tree_state,
            should_quit: false,
        }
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
