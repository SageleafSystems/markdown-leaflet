---
id: TASK-041
title: >-
  feat(ui): auto-refresh git status on save, external reload and folder-scan
  changes
status: Done
assignee:
  - sean
created_date: '2026-12-06T14:21:34Z'
updated_date: '2026-12-06T14:25:22Z'
labels: []
dependencies:
  - TASK-040
ordinal: 50000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Implements the cases locked in by TASK-040: wire git status refresh to fire automatically on the
file/edit events that currently leave it stale, without adding any new polling (TASK-014.05's "no
polling: only these triggers call into the status model" principle stays intact -- this rides
events the app already produces).

Trigger wiring:

1. `Message::DocumentSaved` success arm (`update/tasks.rs::document_saved`) -- after the existing
   handling, also call `self.refresh_git_status()` when `Mode::Folder` is active.
2. `Message::EditSaved` success arm (`update/edit.rs::edit_saved`) -- same.
3. `Message::DocumentReloaded` (`update/files.rs::document_reloaded`) -- the external-change path
   already fired by `ReloadPoll` noticing the open file changed on disk; refresh here, not on
   every `ReloadPoll` tick.
4. `Message::FolderScanned` (`update/files.rs::folder_scanned`) -- only when the scan's result
   actually differs from the previous one (new/removed/modified files), not on every
   `FolderPoll` tick that comes back unchanged.
5. Leave the three existing triggers (workspace open/change, window focus, manual Refresh
   Status) untouched.

Coalescing: reuse the existing `git_loading` guard in `update/git.rs::refresh_git_status` -- if a
query is already in flight when one of the new triggers fires, do not start a second one. Decide
during implementation whether a trailing refresh is needed if the in-flight one started before
the latest change (check `refresh_git_status`'s current behavior first; TASK-014.05's stale-reply
guard already discards replies for a workspace that's no longer open, but this is a different
case -- the same workspace, a newer change arriving mid-query).

Scope: only trigger when `matches!(self.mode, Mode::Folder { .. })`; the welcome screen and a
loose, folder-less document have no git status to refresh.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Saving a document (normal editor save, and edit-mode save) while a git repo workspace is open refreshes the git status footer without a manual Refresh Status click or window-focus toggle
- [x] #2 The open document changing on disk externally (caught by the existing ReloadPoll -> DocumentReloaded path) refreshes the git status footer
- [x] #3 The workspace's file list changing externally (caught by the existing FolderPoll -> FolderScanned path reporting an actual change) refreshes the git status footer; a FolderScanned result identical to the previous scan does not trigger a refresh
- [x] #4 A burst of save/reload/scan events in quick succession coalesces into a single in-flight git status query rather than stacking one per event
- [x] #5 The three existing triggers (workspace open/change, window focus regain, manual Refresh Status) are unchanged
- [x] #6 cargo build, cargo test, cargo clippy --all-targets -- -D warnings and cargo fmt -- --check all pass
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added State::maybe_refresh_git_status (coalescing wrapper around refresh_git_status, using a new git_refresh_pending flag consumed by GitStatusLoaded to start one trailing query if something changed again mid-query) and wired it into: tasks.rs::document_saved and edit.rs::edit_saved (only on the write that actually landed, not one a dirty-toggle/dirty-edit follow-up is about to replace), files.rs::folder_scanned (only when the scan's file list differs from the previous one), and files.rs::document_reloaded (only when the reload replaced the currently-selected document). The three TASK-014.05 triggers (workspace open/change, window focus, manual Refresh Status) are untouched. 8 new unit tests cover coalescing, the trailing-refresh handoff, each new trigger firing, and each trigger's negative case (write not yet landed, scan unchanged, stale reload, outside a workspace).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Git status now refreshes automatically on document save (both the normal editor and edit-mode paths), when the open document changes on disk externally (caught by the existing reload-poll path), and when the workspace's file list changes externally (caught by the existing folder-poll path) -- without adding any new polling, per TASK-040's spec. A new git_refresh_pending flag + maybe_refresh_git_status coalesces bursts of these events into one in-flight query plus at most one trailing query. cargo build/test(692 passed, +8)/clippy(-D warnings)/fmt all clean, fixtures untouched.
<!-- SECTION:FINAL_SUMMARY:END -->
