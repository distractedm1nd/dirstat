# Roadmap: dirstat

## Overview

dirstat goes from empty Cargo project to a fully functional WinDirStat-like TUI disk analyzer in four phases. Phase 1 builds the parallel scanner and arena-based tree data model -- the foundation everything depends on. Phase 2 adds the ratatui-based TUI with a navigable directory tree, producing a usable ncdu-equivalent that validates the entire scanner-to-UI pipeline. Phase 3 implements the squarified treemap visualization and extension statistics -- the core differentiator. Phase 4 adds file/directory deletion with confirmation and rescan, completing the interactive disk cleanup workflow.

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [x] **Phase 1: Parallel Scanner** - Arena-based tree, lock-free parallel directory traversal, CLI interface (completed 2026-03-16)
- [x] **Phase 2: Tree View TUI** - Navigable directory tree in a ratatui dual-pane layout with scan progress (completed 2026-03-17)
- [ ] **Phase 3: Treemap and Extensions** - Squarified treemap visualization with extension-based coloring and statistics
- [ ] **Phase 4: File Operations** - Delete files/directories with confirmation and automatic rescan

## Phase Details

### Phase 1: Parallel Scanner
**Goal**: User can scan any directory and get a complete, accurate size-sorted tree in memory
**Depends on**: Nothing (first phase)
**Requirements**: SCAN-01, SCAN-02, SCAN-03, SCAN-04, SCAN-05
**Success Criteria** (what must be TRUE):
  1. User can run `dirstat /some/path` and the scan completes without crashing
  2. User can run `dirstat` with no arguments and it scans the root filesystem
  3. Scan progress is visible during scanning (items scanned, current path, elapsed time)
  4. Permission-denied directories are skipped gracefully with scanning continuing
  5. Scan uses multiple CPU cores (observable via system monitor during large scans)
**Plans**: 2 plans

Plans:
- [x] 01-01-PLAN.md — Arena tree data model, size utilities, and parallel scanner engine
- [x] 01-02-PLAN.md — CLI interface with clap, progress reporting with indicatif, scan orchestration

### Phase 2: Tree View TUI
**Goal**: User can browse a size-sorted directory tree in a terminal interface and understand disk usage at a glance
**Depends on**: Phase 1
**Requirements**: TREE-01, TREE-02, TREE-03, TREE-04, TREE-05, TMAP-03
**Success Criteria** (what must be TRUE):
  1. User sees a directory tree sorted by size descending with human-readable sizes (KiB/MiB/GiB)
  2. Each directory entry shows cumulative size, file count, and percentage of parent
  3. User can navigate up/down with arrow keys and j/k, enter directories with Enter, go back with Backspace
  4. Terminal window is split into two panes (tree left, treemap placeholder right) establishing the dual-pane layout
**Plans**: 2 plans

Plans:
- [x] 02-01-PLAN.md — Tree view state machine, flattening logic, navigation, and unit tests
- [x] 02-02-PLAN.md — App struct, event loop, dual-pane UI rendering, and main.rs TUI integration

### Phase 3: Treemap and Extensions
**Goal**: User can visually identify large files and file-type distribution through a colored treemap and extension statistics panel
**Depends on**: Phase 2
**Requirements**: TMAP-01, TMAP-02, EXTS-01, EXTS-02
**Success Criteria** (what must be TRUE):
  1. Right pane renders a squarified treemap with colored blocks sized proportionally to file/directory sizes
  2. Treemap blocks are color-coded by file extension, and the same colors appear in the extension statistics panel
  3. Extension statistics panel shows top file types ranked by total size consumed
**Plans**: 2 plans

Plans:
- [ ] 03-01-PLAN.md — Color map, extension stats aggregation, and treemap widget with unit tests
- [ ] 03-02-PLAN.md — Wire treemap and extension stats into App and UI, visual verification

### Phase 4: File Operations
**Goal**: User can delete space-hogging files and directories directly from the TUI and see the results immediately
**Depends on**: Phase 3
**Requirements**: OPS-01, OPS-02
**Success Criteria** (what must be TRUE):
  1. User can press a key on a selected file/directory and receive a confirmation prompt before deletion
  2. After confirming deletion, the file/directory is removed from disk and the tree and treemap update to reflect the freed space
**Plans**: TBD

Plans:
- [ ] 04-01: TBD

## Progress

**Execution Order:**
Phases execute in numeric order: 1 -> 2 -> 3 -> 4

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Parallel Scanner | 2/2 | Complete   | 2026-03-16 |
| 2. Tree View TUI | 2/2 | Complete   | 2026-03-17 |
| 3. Treemap and Extensions | 0/2 | Not started | - |
| 4. File Operations | 0/? | Not started | - |
