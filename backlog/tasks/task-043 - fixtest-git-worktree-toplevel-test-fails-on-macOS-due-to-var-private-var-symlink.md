---
id: TASK-043
title: >-
  fix(test): git worktree toplevel test fails on macOS due to /var ->
  /private/var symlink
status: In Progress
assignee:
  - '@sean'
created_date: '2026-12-08T06:13:24Z'
updated_date: '2026-12-08T06:38:42Z'
labels: []
dependencies: []
ordinal: 52000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while verifying TASK-009's PR: 'check (macos-latest)' CI fails domain::git::tests::a_worktree_resolves_its_own_toplevel_not_the_main_checkouts on real macOS. The test compares the worktree's resolved toplevel path against the raw TempDir path; on macOS, /var is a symlink to /private/var, so git (which canonicalizes) returns /private/var/folders/... while the test's expected path is the unresolved /var/folders/... they differ only by that symlink, not a real behavior bug. This isn't new to this PR; it's pre-existing and will fail on main's macos-latest CI job for any change, blocking a clean CI signal.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 domain::git::tests::a_worktree_resolves_its_own_toplevel_not_the_main_checkouts passes on macOS CI (macos-latest)
- [x] #2 The fix canonicalizes both sides of the comparison (or otherwise accounts for OS-level symlinked temp dirs) rather than hardcoding a macOS-specific path assumption
- [x] #3 The fix does not regress the test's coverage of worktree-vs-main-checkout toplevel resolution on Linux
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Canonicalize target in the test's assert_eq!(status.repo_root, target) comparison, since git rev-parse --show-toplevel (the source of repo_root) always resolves symlinks and macOS's std::env::temp_dir() sits under /var, a symlink to /private/var.
2. Confirm no other test or production code compares repo_root against a non-canonicalized path (checked: the only other repo_root callsites are self-consistent, always comparing git's own canonicalized output against itself).
3. Run cargo fmt/clippy/test locally.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Root cause: git rev-parse --show-toplevel always returns the canonicalized path, but the test's TempDir helper uses std::env::temp_dir() directly without canonicalizing, so on macOS (/var -> /private/var) the two diverge. Fixed by canonicalizing target (the test's own known-good path) at the assertion site, not changing any production code or GitWorkspaceStatus.repo_root itself — git's own canonicalization there is correct and other callers (src/app/update/git.rs) only ever compare repo_root against repo_root, so they were never affected. fmt/clippy/test (697 passed) all clean on Linux; this is exactly the code path macos-latest CI failed on, so the fix should resolve it there too.
<!-- SECTION:NOTES:END -->
