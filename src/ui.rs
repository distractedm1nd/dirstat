use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState};
use ratatui::Frame;

use crate::app::App;
use crate::treemap_widget::TreemapWidget;
use crate::tui_tree::format_row;

/// Draw the full application UI: tree pane (left) and treemap (right).
pub fn draw(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Percentage(50),
    ])
    .split(frame.area());

    render_tree(frame, app, chunks[0]);
    render_treemap(frame, app, chunks[1]);
    render_tooltip(frame, app);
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

/// Render treemap blocks in the right pane.
fn render_treemap(frame: &mut Frame, app: &mut App, area: Rect) {
    let depth_label = if app.treemap_depth > 1 {
        format!(" Treemap [depth: {}] ", app.treemap_depth)
    } else {
        " Treemap ".to_string()
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(depth_label);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Compute hierarchical treemap layout — directories subdivide their own rect.
    let (blocks, entries) = app.compute_hierarchical_treemap(inner);

    // Render the treemap blocks.
    frame.render_widget(TreemapWidget::new(&blocks), inner);

    // Determine hovered group and grayscale non-hovered blocks.
    let hovered_group = {
        let (mx, my) = app.mouse_pos;
        blocks
            .iter()
            .position(|b| {
                mx >= b.rect.x
                    && mx < b.rect.x + b.rect.width
                    && my >= b.rect.y
                    && my < b.rect.y + b.rect.height
            })
            .and_then(|idx| entries.get(idx))
            .map(|e| e.top_group)
    };

    if let Some(group) = hovered_group {
        let dim_style = Style::default().bg(Color::Rgb(60, 60, 60));
        let buf = frame.buffer_mut();

        for (i, b) in blocks.iter().enumerate() {
            if entries.get(i).map(|e| e.top_group) != Some(group) {
                // Grayscale this block
                let x1 = b.rect.x.max(inner.x);
                let y1 = b.rect.y.max(inner.y);
                let x2 = (b.rect.x + b.rect.width).min(inner.x + inner.width);
                let y2 = (b.rect.y + b.rect.height).min(inner.y + inner.height);
                for y in y1..y2 {
                    for x in x1..x2 {
                        buf[(x, y)].set_style(dim_style);
                        buf[(x, y)].set_fg(Color::Rgb(120, 120, 120));
                    }
                }
            }
        }
    }

    // Store blocks and entries for hit-testing on mouse events.
    app.last_blocks = blocks;
    app.last_entries = entries;
    app.last_treemap_area = inner;
}

/// Render a tooltip near the mouse if hovering over a treemap block.
fn render_tooltip(frame: &mut Frame, app: &App) {
    let hovered_idx = {
        let (mx, my) = app.mouse_pos;
        app.last_blocks.iter().position(|b| {
            mx >= b.rect.x
                && mx < b.rect.x + b.rect.width
                && my >= b.rect.y
                && my < b.rect.y + b.rect.height
        })
    };

    let entry = match hovered_idx.and_then(|idx| app.last_entries.get(idx)) {
        Some(e) => e,
        None => return,
    };

    let path = app.node_path(entry.node_id);
    let tooltip_text = format!(" {} ", path);
    let tooltip_width = tooltip_text.len() as u16;
    let frame_area = frame.area();

    // Position tooltip near mouse, clamped to screen.
    let (mx, my) = app.mouse_pos;
    let tx = if mx + tooltip_width + 2 < frame_area.width {
        mx + 1
    } else {
        mx.saturating_sub(tooltip_width + 1)
    };
    let ty = if my > 0 { my - 1 } else { my + 1 };

    let tooltip_area = Rect::new(
        tx.min(frame_area.width.saturating_sub(tooltip_width)),
        ty.min(frame_area.height.saturating_sub(1)),
        tooltip_width.min(frame_area.width),
        1,
    );

    let tooltip_style = Style::default().fg(Color::Black).bg(Color::White);

    // Clear background and write tooltip text.
    frame.render_widget(Clear, tooltip_area);
    let buf = frame.buffer_mut();
    buf.set_string(tooltip_area.x, tooltip_area.y, &tooltip_text, tooltip_style);
}
