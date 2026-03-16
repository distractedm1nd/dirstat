use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::App;
use crate::tui_tree::format_row;

/// Draw the full application UI: tree pane (left) and treemap placeholder (right).
pub fn draw(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Percentage(50),
    ])
    .split(frame.area());

    render_tree(frame, app, chunks[0]);
    render_treemap_placeholder(frame, chunks[1]);
}

/// Render the tree view in the left pane.
fn render_tree(frame: &mut Frame, app: &mut App, area: Rect) {
    let items: Vec<ListItem> = app
        .tree_state
        .visible_rows
        .iter()
        .map(|row| ListItem::new(format_row(row, app.size_mode)))
        .collect();

    let root_name = app.tree.nodes[app.tree.root]
        .name
        .to_string_lossy()
        .into_owned();
    let title = format!(" {} ", root_name);

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(Style::default().bg(Color::DarkGray).fg(Color::White));

    let mut list_state = ListState::default();
    list_state.select(Some(app.tree_state.selected));

    frame.render_stateful_widget(list, area, &mut list_state);
}

/// Render the treemap placeholder in the right pane.
fn render_treemap_placeholder(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Treemap ");

    let paragraph = Paragraph::new("Treemap will appear here")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center)
        .block(block);

    frame.render_widget(paragraph, area);
}
