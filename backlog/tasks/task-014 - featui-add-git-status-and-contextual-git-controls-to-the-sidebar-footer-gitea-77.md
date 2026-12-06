---
id: TASK-014
title: >-
  feat(ui): add git status and contextual git controls to the sidebar footer
  (gitea #77)
status: Done
assignee: []
created_date: '2026-12-02T12:31:51Z'
updated_date: '2026-12-06T00:48:54Z'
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
- [x] #3 Chevron opens a menu offering Refresh Status, Copy Branch Name, View Changed Files, Open in Terminal (V1), plus Fetch/Pull (rebase)/Push, Stage All/Unstage All/Commit..., and Open in Git Client... (V2)
- [x] #4 Detached HEAD, unborn branch, missing upstream, and git errors each degrade to a clear state, never a panic or stale wrong data
- [x] #5 Status reflects the open workspace root, not whichever external/Recent document is selected
- [x] #6 Footer shows separate staged/unstaged counts alongside the combined changed-files count (V2)
- [x] #7 All ten subtasks are Done
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
V1 (domain status model .01, terminal opener .02, single-row footer + read-only menu .03, Changed Files dialog .04, refresh triggers + manual-test docs .05) plus V2 (write operations .06, commit dialog .07, external Git client opener .08, the sectioned write-actions menu + staged/unstaged counts .09, V2 manual-test docs .10) are all Done -- all ten subtasks. The chevron menu now offers Refresh Status/Copy Branch Name, Fetch/Pull (rebase)/Push, Stage All/Unstage All/Commit..., and View Changed Files/Open in Terminal/Open in Git Client..., and the footer shows staged/unstaged counts alongside the combined changed-files dot. Fetch/Pull/Push run off the UI thread one at a time with disabled-with-reason rows (no upstream, outside a repo, already running); failures surface through the existing error banner; nothing that can't be unit-tested (network/external-process/window-focus behavior) ships without a docs/MANUAL_TEST.md step describing how to verify it by hand. 677 tests, clippy -D warnings, cargo fmt all clean across every subtask's commits.
<!-- SECTION:FINAL_SUMMARY:END -->
