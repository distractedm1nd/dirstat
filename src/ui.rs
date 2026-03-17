use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState};
use ratatui::Frame;

use crate::app::App;
use crate::size::format_size;
use crate::treemap_widget::{compute_treemap_blocks, TreemapWidget};
use crate::tui_tree::format_row;

/// Draw the full application UI: tree pane (left) and treemap + stats (right).
pub fn draw(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Percentage(50),
    ])
    .split(frame.area());

    render_tree(frame, app, chunks[0]);
    render_right_pane(frame, app, chunks[1]);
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

/// Render the right pane: treemap (top 70%) and extension stats (bottom 30%).
fn render_right_pane(frame: &mut Frame, app: &mut App, area: Rect) {
    let chunks = Layout::vertical([
        Constraint::Percentage(70),
        Constraint::Percentage(30),
    ])
    .split(area);

    render_treemap(frame, app, chunks[0]);
    render_ext_stats(frame, app, chunks[1]);
}

/// Render treemap blocks in the given area.
fn render_treemap(frame: &mut Frame, app: &mut App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Treemap ");

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let items = app.treemap_items();
    let blocks = compute_treemap_blocks(&items, inner);
    frame.render_widget(TreemapWidget::new(&blocks), inner);
}

/// Render extension statistics list in the given area.
fn render_ext_stats(frame: &mut Frame, app: &App, area: Rect) {
    let top_n = app.ext_stats.iter().take(10);

    let items: Vec<ListItem> = top_n
        .map(|stat| {
            let color = app
                .color_map
                .get(&stat.extension)
                .unwrap_or(Color::DarkGray);

            let line = Line::from(vec![
                Span::styled("## ", Style::default().fg(color)),
                Span::raw(format!(".{:<8}", stat.extension)),
                Span::raw(format!("{:>10}", format_size(stat.total_size))),
                Span::raw(format!("  ({} files)", stat.file_count)),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" Extensions "));

    frame.render_widget(list, area);
}
