# dirstat

## What This Is

A WinDirStat-inspired disk usage analyzer for Linux, built as a terminal UI application in Rust. It scans filesystems using lock-free parallel directory traversal (crossbeam + ignore), displays a dual-pane interface with a directory tree and squarified treemap visualization, and lets users identify and delete large files/directories interactively.

## Core Value

Fast, parallel filesystem scanning with an intuitive treemap visualization that helps users quickly find and reclaim disk space.

## Requirements

### Validated

(None yet — ship to validate)

### Active

- [ ] Lock-free parallel recursive directory scanning using crossbeam and ignore
- [ ] Dual-pane TUI layout: directory tree (top/left) + squarified treemap (bottom/right)
- [ ] Squarified treemap visualization with colored blocks sized by file/directory size
- [ ] File extension statistics with color-coded extension breakdown panel
- [ ] Live real-time scan progress showing tree building as it happens
- [ ] Keyboard navigation to browse directories and drill into treemap
- [ ] Delete files/directories from within the TUI with confirmation prompt
- [ ] Default scan target is root filesystem (/), accepts path as CLI argument
- [ ] ratatui-based terminal UI

### Out of Scope

- GUI (GTK, Qt, etc.) — this is a TUI-only tool
- Network filesystem analysis — local filesystems only for v1
- Cross-platform (Windows/macOS) — Linux-focused

## Context

- Starting from a freshly generated `cargo new --bin` project
- Rust ecosystem: ratatui for TUI, crossbeam for lock-free concurrency, ignore for fast parallel directory walking
- WinDirStat is the reference UX: scan → tree + treemap + extension list, click to navigate, delete to clean up
- The squarified treemap algorithm produces near-square rectangles that are easier to visually compare than sliced treemaps

## Constraints

- **Language**: Rust — non-negotiable, the whole point is a fast native tool
- **Concurrency**: Must use crossbeam + ignore for lock-free parallel traversal — no single-threaded walking
- **UI**: ratatui — no GUI frameworks
- **Platform**: Linux primary target

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| ratatui over cursive | Most popular Rust TUI framework, flexible widget system, active community | — Pending |
| crossbeam + ignore for scanning | Lock-free parallelism, ignore already handles .gitignore-style filtering and parallel walking | — Pending |
| Squarified treemap algorithm | Better aspect ratios than slice-and-dice, standard for disk visualizers | — Pending |
| Dual-pane layout | Matches WinDirStat UX users expect | — Pending |

---
*Last updated: 2026-03-16 after initialization*
