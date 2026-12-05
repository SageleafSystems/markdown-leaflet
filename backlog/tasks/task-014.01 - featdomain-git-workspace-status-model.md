---
id: TASK-014.01
title: 'feat(domain): git workspace status model'
status: To Do
assignee: []
created_date: '2026-12-05T10:29:26Z'
labels: []
dependencies: []
parent_task_id: TASK-014
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The footer and its menu need branch/upstream/ahead-behind/change counts for the open workspace, computed without any UI dependency so it can be unit tested against real throwaway repos. The project has no git2 dependency and favors shelling out to OS tools (platform/opener.rs, process/launcher.rs), so this shells out to the git binary (git rev-parse --show-toplevel, symbolic-ref/rev-parse HEAD, rev-list --left-right --count, status --porcelain=v1) rather than adding a new crate. Needed by TASK-037 (footer UI) and TASK-038 (changed-files dialog).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new src/domain/git.rs exposes a status(workspace_root) -> Result<Option<GitWorkspaceStatus>, GitError> with no iced dependency
- [ ] #2 status() returns Ok(None) for a folder outside any Git repository
- [ ] #3 Branch name, detached HEAD (short SHA), and unborn branch are each represented and distinguished
- [ ] #4 Upstream name and ahead/behind counts are reported when an upstream exists, and absent (not an error) when it does not
- [ ] #5 Staged, unstaged, untracked, and conflicted are file counts (a file with both staged and unstaged changes counts in both), parsed from git status --porcelain=v1
- [ ] #6 The result also carries each changed file's path and category, for the changed-files dialog
- [ ] #7 Works when workspace_root is a Git worktree, not only a primary checkout
- [ ] #8 Unit tests cover: no repo, a fresh git init (unborn branch), a committed branch with and without upstream, ahead/behind in both directions, and each porcelain status category, using real repos created with git init in a tempdir
<!-- AC:END -->
