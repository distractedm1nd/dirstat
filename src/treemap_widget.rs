use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Widget;
use treemap::{MapItem, Mappable, Rect as TmRect, TreemapLayout};

/// A single block in the treemap layout.
#[derive(Debug, Clone)]
pub struct TreemapBlock {
    pub rect: Rect,
    pub color: Color,
    pub label: String,
}

/// Compute treemap blocks from (label, size, color) items within `area`.
///
/// Zero-size items are filtered. The treemap crate computes squarified layout
/// coordinates as f64, which are snapped to integer terminal cells.
/// Blocks with zero width or height after snapping are filtered out.
pub fn compute_treemap_blocks(
    items: &[(String, u64, Color)],
    area: Rect,
) -> Vec<TreemapBlock> {
    // Filter zero-size items and collect with original metadata.
    let valid: Vec<&(String, u64, Color)> = items.iter().filter(|i| i.1 > 0).collect();
    if valid.is_empty() || area.width == 0 || area.height == 0 {
        return Vec::new();
    }

    let mut map_items: Vec<MapItem> = valid.iter().map(|i| MapItem::with_size(i.1 as f64)).collect();

    let bounds = TmRect::from_points(
        area.x as f64,
        area.y as f64,
        area.width as f64,
        area.height as f64,
    );

    TreemapLayout::new().layout_items(&mut map_items, bounds);

    let mut blocks = Vec::new();
    for (map_item, orig) in map_items.iter().zip(valid.iter()) {
        let b = map_item.bounds();
        // Snap f64 to u16 using round on absolute positions.
        let x1 = b.x.round() as u16;
        let y1 = b.y.round() as u16;
        let x2 = (b.x + b.w).round() as u16;
        let y2 = (b.y + b.h).round() as u16;
        let w = x2.saturating_sub(x1);
        let h = y2.saturating_sub(y1);

        if w == 0 || h == 0 {
            continue;
        }

        blocks.push(TreemapBlock {
            rect: Rect::new(x1, y1, w, h),
            color: orig.2,
            label: orig.0.clone(),
        });
    }

    blocks
}

/// A ratatui Widget that renders treemap blocks as colored rectangles with labels.
pub struct TreemapWidget<'a> {
    pub blocks: &'a [TreemapBlock],
}

impl<'a> TreemapWidget<'a> {
    pub fn new(blocks: &'a [TreemapBlock]) -> Self {
        Self { blocks }
    }
}

impl Widget for TreemapWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        for block in self.blocks {
            // Intersect block rect with the widget area.
            let x_start = block.rect.x.max(area.x);
            let y_start = block.rect.y.max(area.y);
            let x_end = (block.rect.x + block.rect.width).min(area.x + area.width);
            let y_end = (block.rect.y + block.rect.height).min(area.y + area.height);

            if x_start >= x_end || y_start >= y_end {
                continue;
            }

            let bg_style = Style::default().bg(block.color);

            // Fill background color for each cell.
            for y in y_start..y_end {
                for x in x_start..x_end {
                    buf[(x, y)].set_style(bg_style);
                }
            }

            // Render label if block is large enough.
            let bw = x_end - x_start;
            let bh = y_end - y_start;
            if bw >= 3 && bh >= 1 {
                let label_style = Style::default().fg(Color::White).bg(block.color);
                let max_len = (bw - 1) as usize; // leave 1 cell padding
                let label: String = if block.label.len() > max_len {
                    block.label.chars().take(max_len).collect()
                } else {
                    block.label.clone()
                };
                // Write label on the first row of the block.
                for (i, ch) in label.chars().enumerate() {
                    let x = x_start + i as u16;
                    if x < x_end {
                        buf[(x, y_start)].set_char(ch);
                        buf[(x, y_start)].set_style(label_style);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;
    use ratatui::style::Color;

    #[test]
    fn empty_items_returns_empty_blocks() {
        let items: Vec<(String, u64, Color)> = vec![];
        let area = Rect::new(0, 0, 20, 10);
        let blocks = compute_treemap_blocks(&items, area);
        assert!(blocks.is_empty());
    }

    #[test]
    fn single_item_fills_entire_area() {
        let items = vec![("test".to_string(), 1000, Color::Red)];
        let area = Rect::new(0, 0, 20, 10);
        let blocks = compute_treemap_blocks(&items, area);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].rect.x, 0);
        assert_eq!(blocks[0].rect.y, 0);
        assert_eq!(blocks[0].rect.width, 20);
        assert_eq!(blocks[0].rect.height, 10);
        assert_eq!(blocks[0].color, Color::Red);
    }

    #[test]
    fn multiple_items_produce_proportional_blocks() {
        let items = vec![
            ("big".to_string(), 750, Color::Red),
            ("small".to_string(), 250, Color::Blue),
        ];
        let area = Rect::new(0, 0, 20, 10);
        let blocks = compute_treemap_blocks(&items, area);
        assert_eq!(blocks.len(), 2);
        // All blocks should have positive dimensions.
        for b in &blocks {
            assert!(b.rect.width > 0);
            assert!(b.rect.height > 0);
        }
    }

    #[test]
    fn all_blocks_have_positive_dimensions() {
        let items: Vec<(String, u64, Color)> = (0..20)
            .map(|i| (format!("item{}", i), (i + 1) as u64 * 100, Color::Green))
            .collect();
        let area = Rect::new(0, 0, 40, 20);
        let blocks = compute_treemap_blocks(&items, area);
        for b in &blocks {
            assert!(b.rect.width > 0, "block {} has zero width", b.label);
            assert!(b.rect.height > 0, "block {} has zero height", b.label);
        }
    }

    #[test]
    fn zero_size_items_are_filtered() {
        let items = vec![
            ("has_size".to_string(), 100, Color::Red),
            ("no_size".to_string(), 0, Color::Blue),
        ];
        let area = Rect::new(0, 0, 20, 10);
        let blocks = compute_treemap_blocks(&items, area);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].label, "has_size");
    }

    #[test]
    fn blocks_within_area_bounds() {
        let items = vec![
            ("a".to_string(), 500, Color::Red),
            ("b".to_string(), 300, Color::Blue),
            ("c".to_string(), 200, Color::Green),
        ];
        let area = Rect::new(5, 3, 30, 15);
        let blocks = compute_treemap_blocks(&items, area);
        for b in &blocks {
            assert!(b.rect.x >= area.x, "block {} x out of bounds", b.label);
            assert!(b.rect.y >= area.y, "block {} y out of bounds", b.label);
            assert!(
                b.rect.x + b.rect.width <= area.x + area.width,
                "block {} right edge out of bounds",
                b.label
            );
            assert!(
                b.rect.y + b.rect.height <= area.y + area.height,
                "block {} bottom edge out of bounds",
                b.label
            );
        }
    }

    #[test]
    fn total_block_area_approximately_equals_input_area() {
        let items = vec![
            ("a".to_string(), 400, Color::Red),
            ("b".to_string(), 300, Color::Blue),
            ("c".to_string(), 200, Color::Green),
            ("d".to_string(), 100, Color::Yellow),
        ];
        let area = Rect::new(0, 0, 40, 20);
        let blocks = compute_treemap_blocks(&items, area);
        let total_cells: u32 = blocks
            .iter()
            .map(|b| b.rect.width as u32 * b.rect.height as u32)
            .sum();
        let expected = area.width as u32 * area.height as u32;
        // Allow up to 5% difference due to integer snapping.
        let diff = (total_cells as f64 - expected as f64).abs();
        assert!(
            diff / (expected as f64) < 0.05,
            "total block area {} differs too much from expected {}",
            total_cells,
            expected
        );
    }

    #[test]
    fn widget_renders_background_colors_into_buffer() {
        let items = vec![("test".to_string(), 100, Color::Red)];
        let area = Rect::new(0, 0, 10, 5);
        let blocks = compute_treemap_blocks(&items, area);
        let mut buf = Buffer::empty(area);
        TreemapWidget::new(&blocks).render(area, &mut buf);
        // Check that at least some cells have the red background.
        let has_red_bg = (0..10).any(|x| {
            (0..5).any(|y| buf[(x as u16, y as u16)].bg == Color::Red)
        });
        assert!(has_red_bg, "Buffer should have cells with red background");
    }

    #[test]
    fn widget_renders_labels_on_large_enough_blocks() {
        let items = vec![("hello".to_string(), 100, Color::Red)];
        let area = Rect::new(0, 0, 10, 5);
        let blocks = compute_treemap_blocks(&items, area);
        let mut buf = Buffer::empty(area);
        TreemapWidget::new(&blocks).render(area, &mut buf);
        // The label "hello" should start at (0,0).
        let rendered: String = (0..5).map(|x| buf[(x as u16, 0)].symbol().to_string()).collect::<String>();
        assert!(
            rendered.starts_with("hello"),
            "Expected label 'hello', got '{}'",
            rendered
        );
    }
}
