# Requirements: dirstat

**Defined:** 2026-03-16
**Core Value:** Fast, parallel filesystem scanning with an intuitive treemap visualization that helps users quickly find and reclaim disk space.

## v1 Requirements

Requirements for initial release. Each maps to roadmap phases.

### Scanning

- [x] **SCAN-01**: User can scan any directory path via CLI argument (default: /)
- [x] **SCAN-02**: Scanning uses lock-free parallel traversal via crossbeam + ignore
- [x] **SCAN-03**: User can toggle between apparent size and disk usage (allocated blocks)
- [x] **SCAN-04**: Scanner handles permission-denied errors gracefully and continues
- [x] **SCAN-05**: Scanner shows progress during scan (items scanned, current path, elapsed time)

### Tree View

- [x] **TREE-01**: User can browse a directory tree sorted by size descending
- [x] **TREE-02**: Each directory shows cumulative size, file count, and percentage of parent
- [x] **TREE-03**: Sizes displayed in human-readable format (KiB/MiB/GiB)
- [x] **TREE-04**: User can navigate into/out of directories with keyboard (enter/backspace)
- [x] **TREE-05**: User can navigate up/down with arrow keys and vim keys (j/k)

### Treemap

- [x] **TMAP-01**: Squarified treemap renders colored blocks in terminal cells, sized proportionally
- [x] **TMAP-02**: Treemap blocks are color-coded by file extension
- [x] **TMAP-03**: Dual-pane layout shows directory tree and treemap side by side

### Extension Statistics

- [x] **EXTS-01**: Extension statistics panel shows top file types by total size
- [x] **EXTS-02**: Extension colors match treemap block colors

### Operations

- [ ] **OPS-01**: User can delete files/directories with a confirmation prompt
- [ ] **OPS-02**: After deletion, affected subtree is rescanned and display updated

## v2 Requirements

Deferred to future release. Tracked but not in current roadmap.

### Scanning

- **SCAN-06**: Cross-filesystem boundary control (-x flag to stay on same device)
- **SCAN-07**: Live tree building during scan (real-time updates vs scan-then-display)

### Treemap

- **TMAP-04**: Treemap drill-down (navigate into dir, treemap re-renders for subtree)

### Navigation

- **NAV-01**: Mouse support for clicking treemap blocks and tree items

## Out of Scope

Explicitly excluded. Documented to prevent scope creep.

| Feature | Reason |
|---------|--------|
| GUI (GTK/Qt/egui) | TUI-only tool by design |
| Network/remote filesystem support | Adds massive complexity; run dirstat on remote machine directly |
| Windows/macOS support | Linux-focused for maximum scan performance |
| Sunburst/pie chart visualization | Squarified treemap is the standard; over-engineering |
| File content preview | Not a file manager |
| Archive browsing (.zip/.tar as dirs) | File manager scope; show as regular files |
| Undo delete | Would need trash system; confirmation prompt is sufficient |
| Plugin/extension system | Single focused binary |
| Export/save scan results | Nice-to-have, not core value |
| Config file | Tool should work with zero config |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| SCAN-01 | Phase 1 | Complete |
| SCAN-02 | Phase 1 | Complete |
| SCAN-03 | Phase 1 | Complete |
| SCAN-04 | Phase 1 | Complete |
| SCAN-05 | Phase 1 | Complete |
| TREE-01 | Phase 2 | Complete |
| TREE-02 | Phase 2 | Complete |
| TREE-03 | Phase 2 | Complete |
| TREE-04 | Phase 2 | Complete |
| TREE-05 | Phase 2 | Complete |
| TMAP-01 | Phase 3 | Complete |
| TMAP-02 | Phase 3 | Complete |
| TMAP-03 | Phase 2 | Complete |
| EXTS-01 | Phase 3 | Complete |
| EXTS-02 | Phase 3 | Complete |
| OPS-01 | Phase 4 | Pending |
| OPS-02 | Phase 4 | Pending |

**Coverage:**
- v1 requirements: 17 total
- Mapped to phases: 17
- Unmapped: 0

---
*Requirements defined: 2026-03-16*
*Last updated: 2026-03-16 after roadmap creation*
