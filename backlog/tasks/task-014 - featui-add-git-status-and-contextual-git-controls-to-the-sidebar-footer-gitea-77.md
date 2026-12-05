---
id: TASK-014
title: >-
  feat(ui): add git status and contextual git controls to the sidebar footer
  (gitea #77)
status: Done
assignee: []
created_date: '2026-12-02T12:31:51Z'
updated_date: '2026-12-05T23:29:12Z'
labels: []
dependencies: []
type: feature
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#77. Original spec called for a two-row footer; the user has since narrowed V1 to a single compact row (see the reference screenshot attached to this task): a git icon, branch name, a dropdown chevron, ahead/behind arrow counts, a yellow dot with a combined changed-file count, and a green '+N' untracked count. No workspace-name row, no separate changes row — those are deferred. The chevron opens a small read-only actions menu (Refresh Status, Copy Branch Name, View Changed Files, Open in Terminal); branch switching and any write operations stay out of scope. Broken into subtasks by subsystem: the domain git-status model (TASK-014.01), cross-platform 'open in terminal' (TASK-014.02), the footer row UI + actions menu (TASK-014.03), the changed-files dialog (TASK-014.04), and refresh wiring + manual-test docs (TASK-014.05). This task tracks the feature as a whole; implement and finalize each subtask separately.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Footer shows one compact row: branch icon, branch name, dropdown chevron, ahead/behind arrows, a combined changed-files count (yellow dot), and an untracked count (green +N)
- [x] #2 Row appears only for a workspace inside a Git repository; nothing is shown (or a neutral placeholder) outside one
- [x] #3 Chevron opens a menu offering Refresh Status, Copy Branch Name, View Changed Files, and Open in Terminal
- [x] #4 Detached HEAD, unborn branch, missing upstream, and git errors each degrade to a clear state, never a panic or stale wrong data
- [x] #5 Status reflects the open workspace root, not whichever external/Recent document is selected
- [x] #6 All five subtasks are Done
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
All five subtasks Done: the git status domain model (.01, shells out to git, no git2 dependency), cross-platform terminal opener (.02), the single-row footer + actions menu (.03, reusing the app's existing dropdown/ContextMenu plumbing), the read-only Changed Files dialog (.04), and the three refresh triggers (open/change, manual Refresh Status, window focus regain) + docs/MANUAL_TEST.md (.05). AC2/AC5 (row appears only inside a repo, never stale after switching workspaces) hold because show_workspace clears git status and re-queries on every open/change, before any of this was wired the row would have shown the previous workspace's data — fixed as part of .05. AC2's focus-regain half and some UI layout can't be confirmed by cargo test in this headless sandbox; docs/MANUAL_TEST.md's 8 steps are the record of what still needs a manual run on a real display. 644 tests, clippy -D warnings, cargo fmt all clean across every subtask's commits.
<!-- SECTION:FINAL_SUMMARY:END -->
