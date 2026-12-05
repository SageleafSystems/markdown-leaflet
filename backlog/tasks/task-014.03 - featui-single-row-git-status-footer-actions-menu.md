---
id: TASK-014.03
title: 'feat(ui): single-row git status footer + actions menu'
status: To Do
assignee: []
created_date: '2026-12-05T10:29:46Z'
updated_date: '2026-12-05T23:57:01Z'
labels: []
dependencies:
  - TASK-014.01
parent_task_id: TASK-014
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Renders the read-only row from the reference screenshot (git icon, branch name, dropdown chevron, ahead/behind arrows, a yellow changed-files dot, a green +N untracked count) under the left sidebar's file list, and the chevron's actions menu. Depends on TASK-014.01 for the status data. Follows the app's existing dropdown pattern (AnchorArea + the shared ContextMenu/dropdown() builder in app/update/context_menu.rs) so the menu gets Escape-to-dismiss and upward-flip-when-near-the-window-edge for free, same as every other dropdown in the app.

ASCII prototype (footer row, collapsed). Thin vertical rules divide branch / ahead-behind / changed-counts segments; the trailing [...] is its own ellipsis button (the menu trigger, not a chevron on the branch name):

  +--------------------------------------------------+
  |  (git) main v  |  ^2 v1  |  *3  +2        [...]   |
  +--------------------------------------------------+
                                                 ^
                                      ellipsis button opens menu

Chevron menu (read-only, V1), opened from [...]:

  +---------------------------+
  | Refresh Status             |
  | Copy Branch Name           |
  | View Changed Files         |
  | Open in Terminal           |
  +---------------------------+
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new footer row appears under the Files tab's file list (not under the Recent tab) whenever the open workspace is inside a Git repository
- [ ] #2 The row shows: git-branch icon, branch name (or a clear detached/unborn label), ahead/behind arrow counts (hidden when zero or no upstream), a combined changed-files indicator, and a green +N untracked count (hidden at zero)
- [ ] #3 State is communicated with text/icons together, never color alone
- [ ] #4 The chevron opens a menu with Refresh Status, Copy Branch Name, View Changed Files, and Open in Terminal, reusing the app's shared ContextMenu/dropdown plumbing
- [ ] #5 Outside a Git repository the row is replaced by a neutral placeholder (or omitted), never showing stale status from a previously open workspace
- [ ] #6 Refresh Status re-queries TASK-014.01's status() off the UI thread and never blocks Markdown rendering while it runs
<!-- AC:END -->
