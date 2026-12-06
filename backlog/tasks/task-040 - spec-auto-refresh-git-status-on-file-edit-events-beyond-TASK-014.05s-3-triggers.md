---
id: TASK-040
title: >-
  spec: auto-refresh git status on file/edit events (beyond TASK-014.05's 3
  triggers)
status: Done
assignee:
  - sean
created_date: '2026-12-06T13:44:17Z'
updated_date: '2026-12-06T14:21:17Z'
labels: []
dependencies:
  - TASK-014.05
ordinal: 49000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-014.05, which wired git status refresh to exactly three triggers (workspace
open/change, window focus regain, the menu's manual "Refresh Status") on the explicit principle
"no polling: only these three triggers call into the status model, so an idle app makes no
repeated git calls." The user now wants broader, automatic reactivity: refresh git status
whenever a file is changed or edited, or some other relevant event occurs -- without regressing
that no-polling principle (ride the app's existing change-detection, don't add a new timer).

This task is SPEC-ONLY: enumerate and confirm the trigger cases before any implementation
subtask is created or started.

## Proposed trigger cases

1. Document saved from the normal editor (`Message::DocumentSaved` success case in
   `update/tasks.rs::document_saved`) -- a save changes the working tree, so the footer's
   changed/staged/unstaged counts go stale the moment it completes.
2. Document saved from edit mode (`Message::EditSaved` success case in `update/edit.rs`) -- same
   reasoning as #1, different save path.
3. A checklist/task toggle write (`[x]`/`[ ]` in a document, or an `.xit` file) -- these already
   funnel through `Message::DocumentSaved`, so case #1 covers them; called out separately only so
   it isn't missed as "a different kind of write."
4. The open document changing on disk out from under the app, detected by the existing
   `ReloadPoll` -> `Message::DocumentReloaded` flow (e.g. the user ran `git checkout`/`git
   stash`/`git pull` in a terminal while the file was open) -- refresh on the `DocumentReloaded`
   event itself, not on every `ReloadPoll` tick, so this stays event-driven rather than adding a
   new poll.
5. The workspace's file list changing, detected by the existing `FolderPoll` ->
   `Message::FolderScanned` flow (files added/removed/modified anywhere in the open folder,
   e.g. another process committed, stashed, or switched branches) -- refresh when a scan actually
   reports a change, not on every `FolderPoll` tick, for the same reason as #4.
6. Explicit in-app git mutations -- Fetch/Pull/Push already refresh via the existing
   `RefreshGitStatus` retry message (TASK-014.06/.09); Stage All/Unstage All/Commit are
   implemented but hidden (TASK-037) -- when they're re-exposed, they must refresh on completion
   too, the same way Fetch/Pull/Push already do. No new work now; called out so it isn't dropped
   later.
7. (Kept as-is, not reopened) Workspace open/change and window-focus-regain stay exactly as
   TASK-014.05 left them -- this task only adds triggers, it doesn't touch those two.

## Open questions to settle before implementing

- Coalescing: several of these can fire in a tight burst (e.g. a bulk checklist toggle saves
  many files in quick succession, or a folder scan reports many changed files at once). The
  refresh should not queue/stack one `git status` call per event -- reuse the existing
  `git_loading`/in-flight guard (`update/git.rs`) so a burst collapses to one refresh, with at
  most one more queued for after the in-flight one completes if anything changed meanwhile.
- Scope: only refresh while `Mode::Folder` is active (an open document outside any folder, or
  the welcome screen, has no git status to refresh) -- consistent with how `refresh_git_status`
  already behaves today.
- Cost: `git status` on a very large repo is not free; firing it on every single keystroke-driven
  autosave (if the app has one) would be too chatty -- confirm there is no such high-frequency
  autosave path, or add a short debounce if there is.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every proposed trigger case (document save, edit-mode save, external reload of the open document, external folder-scan change, future stage/unstage/commit) is reviewed and either confirmed in scope or explicitly marked out of scope
- [x] #2 The coalescing approach (reusing the existing git_loading in-flight guard so a burst of events collapses to one refresh, plus at most one trailing refresh) is confirmed
- [x] #3 Confirmed no implementation happens under this task -- a separate implementation task (or subtasks) is created once the cases above are confirmed
<!-- AC:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
All six proposed cases confirmed in scope as written (document save, edit-mode save, checklist-toggle writes folded into the save case, external reload of the open document, external folder-scan changes, and flagging future stage/unstage/commit for when they're re-exposed). Coalescing approach confirmed: reuse the existing git_loading in-flight guard so a burst of events collapses to one refresh. No implementation here -- split into TASK-041 for the actual wiring.
<!-- SECTION:FINAL_SUMMARY:END -->
