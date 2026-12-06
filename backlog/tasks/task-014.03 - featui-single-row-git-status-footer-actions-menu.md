---
id: TASK-014.03
title: 'feat(ui): single-row git status footer + actions menu'
status: Done
assignee:
  - '@sean@gravener.net'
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
- [x] #2 The row shows: git-branch icon, branch name (or a clear detached/unborn label), ahead/behind arrow counts (hidden when zero or no upstream), a combined changed-files indicator, and a green +N untracked count (hidden at zero)
- [x] #3 State is communicated with text/icons together, never color alone
- [x] #4 The chevron opens a menu with Refresh Status, Copy Branch Name, View Changed Files, and Open in Terminal, reusing the app's shared ContextMenu/dropdown plumbing
- [ ] #5 Outside a Git repository the row is replaced by a neutral placeholder (or omitted), never showing stale status from a previously open workspace
- [x] #6 Refresh Status re-queries TASK-014.01's status() off the UI thread and never blocks Markdown rendering while it runs
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. State gains git: Option<GitWorkspaceStatus> and git_loading: bool.
2. Message gains OpenGitMenu/RefreshGitStatus/GitStatusLoaded/CopyGitBranchName/OpenGitTerminal/ShowGitChangedFiles; new src/app/update/git.rs handles all but OpenGitMenu (routed through the existing update_context_menu, alongside every other dropdown) and the new Dialog::GitChangedFiles (routed through view/dialog.rs's existing generic Close-only chrome).
3. New src/app/view/git_footer.rs: the single compact row (branch icon/name, ahead/behind arrows, a combined changed-files dot, a green +N untracked count, a chevron), wrapped in AnchorArea opening the shared ContextMenu dropdown. New icons::GIT_BRANCH/ARROW_UP/ARROW_DOWN.
4. Wire git_footer() into folder_panes.rs::folder_sidebars, only for LeftTab::Files.
5. Unit + menu-label tests; cargo fmt, clippy -D warnings, cargo test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented State::git/git_loading, the 6 new Message variants, update/git.rs (refresh/copy-branch/open-terminal/show-changed-files, with a stale-reply guard keyed on the workspace root), the OpenGitMenu dropdown reusing update_context_menu's shared dropdown()/ContextMenu plumbing (so Escape-to-dismiss and the upward-flip-near-the-bottom-edge come for free), and the single-row footer view wired into the Files tab only. Message::GitStatusLoaded's payload is boxed (clippy large_enum_variant: GitWorkspaceStatus made ContextEntry::Item, which embeds Option<Message>, too large otherwise). 12 new tests: menu contents/ordering, the chevron opening it, a status reply applied vs. discarded when stale, an error reply setting the retryable error banner, refresh behavior with/without an open workspace, copy-branch-name not panicking without a status, open-in-terminal using repo_root (not workspace_path) via RecordingOpener, its failure path, its no-status no-op, and the changed-files dialog opening. cargo fmt/clippy(-D warnings)/test clean (642 tests, +12).

Scope note on AC1 and AC5: this subtask makes the row capable of appearing/disappearing correctly, but nothing yet calls RefreshGitStatus automatically — that auto-trigger (on workspace open/change, and on window focus) is TASK-014.05's job by design (it's what keeps 'never stale' true across a folder switch, not just within one). Until .05 lands, the row only updates via the manual Refresh Status menu action, so AC1 ('appears whenever...') and AC5 ('never stale after switching workspaces') are left unchecked here rather than claimed early. Manual visual check of the actual row layout/spacing is still needed on a real desktop (headless sandbox, no GPU display).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added the single-row git status footer (icon, branch, ahead/behind arrows, a combined changed-files dot, a green +N untracked count) under the Files tab's file list, and its chevron's actions menu (Refresh Status, Copy Branch Name, View Changed Files, Open in Terminal), reusing the app's existing dropdown/ContextMenu infrastructure. Refresh is wired and testable manually today (the menu action); automatic refresh on workspace open/change and window focus is TASK-014.05's job, so AC1 and AC5 ('appears whenever...'/'never stale after switching') are intentionally left unchecked until .05 lands — this subtask delivers everything else they depend on. cargo fmt/clippy(-D warnings)/test clean (642 tests, 12 new). Visual layout not confirmed on a real display (headless sandbox).
<!-- SECTION:FINAL_SUMMARY:END -->
