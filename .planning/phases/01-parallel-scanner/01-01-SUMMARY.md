---
phase: 01-parallel-scanner
plan: 01
subsystem: scanner
tags: [rust, ignore, crossbeam, arena-tree, parallel-walk, tdd]

# Dependency graph
requires: []
provides:
  - "Arena-based FileTree with Node, NodeId, add_child, propagate_sizes, sort_by_size, build_tree"
  - "Parallel scanner using ignore::WalkParallel + crossbeam channel"
  - "ScanEntry struct for filesystem entry representation"
  - "SizeMode enum and format_size utility for human-readable sizes"
  - "scan_and_build convenience function for full pipeline"
affects: [01-02-PLAN, 02-tree-view-tui]

# Tech tracking
tech-stack:
  added: [ignore 0.4, crossbeam-channel 0.5, clap 4.6 with derive, indicatif 0.18, tempfile (dev)]
  patterns: [arena-tree, channel-based-parallel-scan, tdd-red-green]

key-files:
  created: [src/tree.rs, src/size.rs, src/scanner.rs, src/lib.rs, tests/scan_integration.rs]
  modified: [Cargo.toml, src/main.rs]

key-decisions:
  - "ScanEntry defined in scanner.rs, imported by tree.rs via crate::scanner::ScanEntry"
  - "Separate lib.rs and main.rs to enable integration test imports"
  - "sort_by_size collects (id, size) pairs to avoid borrow checker issues"

patterns-established:
  - "Arena tree: Vec<Node> with NodeId = usize indices, parent/children references"
  - "Channel scan: WalkParallel sends ScanEntry via crossbeam unbounded channel, collected after run()"
  - "build_tree: HashMap<PathBuf, NodeId> for parent lookup, sorted by depth, dropped after build"

requirements-completed: [SCAN-02, SCAN-03, SCAN-04]

# Metrics
duration: 3min
completed: 2026-03-16
---

# Phase 1 Plan 01: Arena Tree and Parallel Scanner Summary

**Arena-based FileTree with bottom-up size propagation and parallel directory scanner using ignore::WalkParallel + crossbeam channel**

## Performance

- **Duration:** 3 min
- **Started:** 2026-03-16T10:22:36Z
- **Completed:** 2026-03-16T10:25:56Z
- **Tasks:** 2
- **Files modified:** 7

## Accomplishments
- Arena-based FileTree storing filesystem hierarchy with O(1) node access by index
- Parallel directory scanner using ignore::WalkParallel with all gitignore/hidden filters disabled
- Bottom-up size propagation and descending sort for immediate size-ranked display
- 20 tests (13 unit + 7 integration) covering tree operations, size formatting, scan correctness, permission handling, and full pipeline

## Task Commits

Each task was committed atomically:

1. **Task 1: Arena tree data model and size utilities** - `b6a2a7a` (feat) + `a92e65d` (test - RED phase)
2. **Task 2: Parallel scanner with ignore + crossbeam** - `3d89be9` (feat - GREEN phase)

_TDD flow: RED (failing tests) then GREEN (implementation passing all tests)_

## Files Created/Modified
- `Cargo.toml` - Added ignore, crossbeam, crossbeam-channel, clap (derive), indicatif, tempfile (dev)
- `src/lib.rs` - Library root exporting scanner, size, tree modules
- `src/main.rs` - Binary entry point (placeholder)
- `src/tree.rs` - Arena-based FileTree: Node, NodeId, add_child, propagate_sizes, sort_by_size, build_tree
- `src/size.rs` - SizeMode enum (Apparent/DiskUsage) and format_size (B/KiB/MiB/GiB/TiB)
- `src/scanner.rs` - Parallel scan using WalkParallel + crossbeam channel, scan_and_build convenience
- `tests/scan_integration.rs` - 7 integration tests with tempdir fixtures

## Decisions Made
- ScanEntry defined in scanner.rs (consumed by tree.rs) -- avoids circular dependency, follows data flow direction
- Created separate lib.rs for module exports so integration tests can import via `use dirstat::`
- sort_by_size collects (child_id, size) pairs into a Vec to sidestep borrow checker conflict on self.nodes

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Added lib.rs for integration test access**
- **Found during:** Task 2 (writing integration tests)
- **Issue:** Integration tests cannot import from a binary crate; needed `lib.rs` to export public modules
- **Fix:** Created `src/lib.rs` with `pub mod` declarations, removed module declarations from `main.rs`
- **Files modified:** `src/lib.rs` (created), `src/main.rs` (modified)
- **Verification:** `cargo test` compiles and runs integration tests
- **Committed in:** a92e65d

**2. [Rule 3 - Blocking] Added crossbeam-channel as explicit dependency**
- **Found during:** Task 2 (implementing scanner)
- **Issue:** `crossbeam` crate does not re-export channel by default; needed `crossbeam-channel` explicitly
- **Fix:** `cargo add crossbeam-channel`
- **Files modified:** `Cargo.toml`
- **Verification:** Scanner compiles with `use crossbeam_channel`
- **Committed in:** b6a2a7a (part of Task 1 dependency setup)

---

**Total deviations:** 2 auto-fixed (2 blocking)
**Impact on plan:** Both fixes necessary for compilation. No scope creep.

## Issues Encountered
None

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- FileTree, ScanEntry, scan, scan_and_build, SizeMode, format_size all exported and tested
- Plan 01-02 can build CLI (clap), progress reporting (indicatif), and scan orchestration on top of these
- No blockers or concerns

---
*Phase: 01-parallel-scanner*
*Completed: 2026-03-16*

## Self-Check: PASSED

All 8 files verified present. All 3 task commits verified in git log.
