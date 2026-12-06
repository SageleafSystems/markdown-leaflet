---
id: TASK-014.04
title: 'feat(ui): View Changed Files dialog'
status: Done
assignee:
  - '@sean@gravener.net'
created_date: '2026-12-05T10:29:47Z'
updated_date: '2026-12-05T23:53:26Z'
labels: []
dependencies:
  - TASK-014.01
parent_task_id: TASK-014
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The footer row only shows aggregate counts; the menu's 'View Changed Files' action needs somewhere to show the actual list of changed paths with their status, using TASK-014.01's per-file data. A small, Close-only, read-only list dialog, matching the chrome other simple dialogs in the app already use (see Dialog::ExcludePatterns/ExternalLink for the pattern).

ASCII prototype:

  +-------------------------------------------+
  |  Changed Files                        [x]  |
  +-------------------------------------------+
  |  M  README.md                              |
  |  M  architecture.md                        |
  |  A  roadmap.md                             |
  |                                             |
  +-------------------------------------------+
  |                                   [Close]  |
  +-------------------------------------------+
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Picking 'View Changed Files' from the footer's menu opens a dialog listing every changed file's path and its status (staged/unstaged/untracked/conflicted)
- [x] #2 The dialog is read-only: it only closes, it does not stage, unstage, or modify anything
- [x] #3 The dialog reflects TASK-014.01's current GitWorkspaceStatus; it does not re-run git itself
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Already built as part of TASK-014.03 (the dialog needed to exist for that subtask's 'View Changed Files' menu item to work): Dialog::GitChangedFiles, rendered by the existing generic Close-only dialog chrome in view/dialog.rs, reading self.git.changed_files live. This pass only: reword the per-file status marker from terse single-letter codes to plain-language labels (Staged/Unstaged/Untracked/Conflicted) for AC1's readability, and add a unit test for that labeling.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Changed the changed-files dialog's per-file marker from git status --short-style single letters (M/m/?/U) to spelled-out labels (Staged/Unstaged/Untracked/Conflicted), since this dialog is read by anyone, not just people fluent in git's porcelain codes. Added a unit test for the label mapping. The dialog itself (Dialog::GitChangedFiles, its ShowGitChangedFiles wiring, and its live self.git-only rendering with no re-run of git) was built in TASK-014.03 because the footer's menu needed it to be a working action, not a stub. cargo fmt/clippy(-D warnings)/test clean (643 tests, +1).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The read-only Changed Files dialog lists every file from GitWorkspaceStatus.changed_files with a plain-language status label, reusing the app's existing Close-only dialog chrome; it renders directly from State::git (never a snapshot, never re-running git) and the only interactive control is Close. AC2/AC3 by construction (no write path exists, data comes straight from the live field); AC1 verified by a unit test on the label mapping plus the manual-test steps TASK-014.05 will add to docs/MANUAL_TEST.md. cargo fmt/clippy(-D warnings)/test clean (643 tests).
<!-- SECTION:FINAL_SUMMARY:END -->
