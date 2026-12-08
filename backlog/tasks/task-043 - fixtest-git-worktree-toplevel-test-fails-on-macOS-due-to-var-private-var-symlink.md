---
id: TASK-043
title: >-
  fix(test): git worktree toplevel test fails on macOS due to /var ->
  /private/var symlink
status: To Do
assignee: []
created_date: '2026-12-08T06:13:24Z'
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
- [ ] #2 The fix canonicalizes both sides of the comparison (or otherwise accounts for OS-level symlinked temp dirs) rather than hardcoding a macOS-specific path assumption
- [ ] #3 The fix does not regress the test's coverage of worktree-vs-main-checkout toplevel resolution on Linux
<!-- AC:END -->
