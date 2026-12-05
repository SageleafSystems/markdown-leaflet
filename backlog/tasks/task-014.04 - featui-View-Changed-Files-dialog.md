---
id: TASK-014.04
title: 'feat(ui): View Changed Files dialog'
status: To Do
assignee: []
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
- [ ] #1 Picking 'View Changed Files' from the footer's menu opens a dialog listing every changed file's path and its status (staged/unstaged/untracked/conflicted)
- [ ] #2 The dialog is read-only: it only closes, it does not stage, unstage, or modify anything
- [ ] #3 The dialog reflects TASK-014.01's current GitWorkspaceStatus; it does not re-run git itself
<!-- AC:END -->
