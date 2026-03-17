use std::collections::HashMap;

use ratatui::style::Color;

/// 16 distinct terminal colors for extension mapping.
pub const PALETTE: &[Color] = &[
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Magenta,
    Color::Cyan,
    Color::LightRed,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightBlue,
    Color::LightMagenta,
    Color::LightCyan,
    Color::Rgb(255, 165, 0),   // orange
    Color::Rgb(128, 0, 128),   // purple
    Color::Rgb(0, 128, 128),   // teal
    Color::Rgb(255, 105, 180), // pink
];

/// Maps file extensions to deterministic colors from PALETTE.
pub struct ExtensionColorMap {
    map: HashMap<String, Color>,
    next_index: usize,
}

impl ExtensionColorMap {
    /// Create an empty color map.
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
            next_index: 0,
        }
    }

    /// Return the color for `ext`, assigning the next palette color if unseen.
    pub fn get_or_assign(&mut self, ext: &str) -> Color {
        if let Some(&color) = self.map.get(ext) {
            return color;
        }
        let color = PALETTE[self.next_index % PALETTE.len()];
        self.map.insert(ext.to_string(), color);
        self.next_index += 1;
        color
    }

    /// Immutable lookup: return the color for `ext` if previously assigned.
    pub fn get(&self, ext: &str) -> Option<Color> {
        self.map.get(ext).copied()
    }

    /// Return all assigned (extension, color) pairs.
    pub fn entries(&self) -> Vec<(&str, Color)> {
        self.map.iter().map(|(k, &v)| (k.as_str(), v)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_creates_empty_map() {
        let cm = ExtensionColorMap::new();
        assert!(cm.entries().is_empty());
    }

    #[test]
    fn same_extension_returns_same_color() {
        let mut cm = ExtensionColorMap::new();
        let c1 = cm.get_or_assign("rs");
        let c2 = cm.get_or_assign("rs");
        assert_eq!(c1, c2);
    }

    #[test]
    fn different_extensions_get_different_colors() {
        let mut cm = ExtensionColorMap::new();
        let c1 = cm.get_or_assign("rs");
        let c2 = cm.get_or_assign("toml");
        assert_ne!(c1, c2);
    }

    #[test]
    fn colors_cycle_after_palette_exhaustion() {
        let mut cm = ExtensionColorMap::new();
        // Assign all 16 palette colors
        for i in 0..PALETTE.len() {
            cm.get_or_assign(&format!("ext{}", i));
        }
        // The 17th extension should cycle back to PALETTE[0]
        let cycled = cm.get_or_assign("extra");
        assert_eq!(cycled, PALETTE[0]);
    }

    #[test]
    fn entries_returns_all_assigned_pairs() {
        let mut cm = ExtensionColorMap::new();
        cm.get_or_assign("rs");
        cm.get_or_assign("toml");
        let entries = cm.entries();
        assert_eq!(entries.len(), 2);
        let exts: Vec<&str> = entries.iter().map(|(e, _)| *e).collect();
        assert!(exts.contains(&"rs"));
        assert!(exts.contains(&"toml"));
    }
}
