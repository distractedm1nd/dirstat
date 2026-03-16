/// Controls whether to display apparent file size or actual disk usage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeMode {
    /// Use the file's content length (metadata.len()).
    Apparent,
    /// Use the allocated disk space (blocks * 512).
    DiskUsage,
}

impl SizeMode {
    /// Select the appropriate size value based on the mode.
    pub fn select(self, size: u64, disk_size: u64) -> u64 {
        match self {
            SizeMode::Apparent => size,
            SizeMode::DiskUsage => disk_size,
        }
    }
}

/// Format a byte count as a human-readable string using binary units.
///
/// Uses 1024-based thresholds: B, KiB, MiB, GiB, TiB.
/// Values >= KiB are formatted with 1 decimal place.
pub fn format_size(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    const TIB: f64 = GIB * 1024.0;

    let b = bytes as f64;

    if b >= TIB {
        format!("{:.1} TiB", b / TIB)
    } else if b >= GIB {
        format!("{:.1} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{} B", bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_size_bytes() {
        assert_eq!(format_size(512), "512 B");
    }

    #[test]
    fn format_size_kib() {
        assert_eq!(format_size(4096), "4.0 KiB");
    }

    #[test]
    fn format_size_gib() {
        assert_eq!(format_size(1_610_612_736), "1.5 GiB");
    }

    #[test]
    fn format_size_zero() {
        assert_eq!(format_size(0), "0 B");
    }

    #[test]
    fn format_size_tib() {
        assert_eq!(format_size(1_099_511_627_776), "1.0 TiB");
    }

    #[test]
    fn size_mode_apparent_selects_size() {
        assert_eq!(SizeMode::Apparent.select(100, 200), 100);
    }

    #[test]
    fn size_mode_disk_usage_selects_disk_size() {
        assert_eq!(SizeMode::DiskUsage.select(100, 200), 200);
    }
}
