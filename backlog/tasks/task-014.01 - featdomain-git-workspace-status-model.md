---
id: TASK-014.01
title: 'feat(domain): git workspace status model'
status: Done
assignee:
  - '@sean@gravener.net'
created_date: '2026-12-05T10:29:26Z'
updated_date: '2026-12-05T23:58:25Z'
labels: []
dependencies: []
parent_task_id: TASK-014
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The footer and its menu need branch/upstream/ahead-behind/change counts for the open workspace, computed without any UI dependency so it can be unit tested against real throwaway repos. The project has no git2 dependency and favors shelling out to OS tools (platform/opener.rs, process/launcher.rs), so this shells out to the git binary (git rev-parse --show-toplevel, symbolic-ref/rev-parse HEAD, rev-list --left-right --count, status --porcelain=v1) rather than adding a new crate. Needed by TASK-037 (footer UI) and TASK-038 (changed-files dialog).

Data shape (not literal Rust, just the fields the UI needs):

  GitWorkspaceStatus {
    root: PathBuf,
    branch: Branch::Named("main") | Detached(sha) | Unborn,
    upstream: Some { ahead: 2, behind: 1 } | None,
    changed: 3,       // combined, V1 footer dot
    staged: 1,        // V2 breakdown (TASK-014.09)
    unstaged: 2,      // V2 breakdown (TASK-014.09)
    untracked: 2,     // green +N
  }
  | on git error -> GitWorkspaceStatus::Unavailable(reason)

This one struct (or its error variant) is what TASK-014.03/.04/.09 all render from; nothing downstream re-parses git output.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A new src/domain/git.rs exposes a status(workspace_root) -> Result<Option<GitWorkspaceStatus>, GitError> with no iced dependency
- [x] #2 status() returns Ok(None) for a folder outside any Git repository
- [x] #3 Branch name, detached HEAD (short SHA), and unborn branch are each represented and distinguished
- [x] #4 Upstream name and ahead/behind counts are reported when an upstream exists, and absent (not an error) when it does not
- [x] #5 Staged, unstaged, untracked, and conflicted are file counts (a file with both staged and unstaged changes counts in both), parsed from git status --porcelain=v1
- [x] #6 The result also carries each changed file's path and category, for the changed-files dialog
- [x] #7 Works when workspace_root is a Git worktree, not only a primary checkout
- [x] #8 Unit tests cover: no repo, a fresh git init (unborn branch), a committed branch with and without upstream, ahead/behind in both directions, and each porcelain status category, using real repos created with git init in a tempdir
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. New src/domain/git.rs: GitHead/ChangeState/ChangedFile/GitWorkspaceStatus types plus status(workspace_root), shelling to the git binary (rev-parse --show-toplevel, symbolic-ref/rev-parse HEAD, rev-parse --abbrev-ref @{u}, rev-list --left-right --count, status --porcelain=v1 -z --untracked-files=all).
2. Register the module in src/domain/mod.rs.
3. Unit tests against real git init tempdirs (no repo, unborn, no-upstream, ahead/behind, each porcelain category, merge conflict), with a tiny in-file TempDir helper (no new tempfile/tempdir dependency).
4. cargo fmt, clippy -D warnings, cargo test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
src/domain/git.rs added (and registered in domain/mod.rs): GitHead (Branch/Detached/Unborn), ChangeState, ChangedFile, GitWorkspaceStatus, and status() built from 5 git subprocess calls (toplevel, symbolic-ref+rev-parse for HEAD kind, upstream name, rev-list ahead/behind, porcelain -z status parse). Porcelain parsing uses -z (NUL-separated, unquoted paths) rather than the human-readable form, and skips the extra orig-path field git emits for renames/copies. 7 unit tests against real git init repos in a hand-rolled TempDir (no new dev-dependency), covering: no repo, unborn branch, branch with no upstream, ahead/behind divergence, partially-staged-and-unstaged file counted in both categories, untracked, and a real merge conflict. One early test failure: git now refuses a fast-forward-only merge of diverged branches without --no-ff; fixed the test, not the production code. cargo fmt/clippy(-D warnings)/test all clean (628 tests, 7 new).

AC7 (worktree) added its own test (a_worktree_resolves_its_own_toplevel_not_the_main_checkouts) rather than relying on rev-parse's documented behavior alone — confirms repo_root/branch/untracked all resolve against the worktree, not the main checkout. 629 tests total (8 in domain::git), cargo fmt/clippy(-D warnings) clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added src/domain/git.rs: a pure (no-iced) status(workspace_root) that shells out to git for branch/upstream/ahead-behind and a full porcelain-status parse (file counts per category, plus each changed file's path+state for the later changed-files dialog). Covers no-repo, unborn branch, detached HEAD, with/without upstream, ahead+behind divergence, partially staged+unstaged files, untracked, merge conflicts, and worktrees — 8 new unit tests against real throwaway git repos, no new dependency (hand-rolled TempDir). cargo fmt/clippy(-D warnings)/test all clean (629 tests). Not yet wired into any UI (module carries #![allow(dead_code)] until TASK-014.03 consumes it).
<!-- SECTION:FINAL_SUMMARY:END -->
