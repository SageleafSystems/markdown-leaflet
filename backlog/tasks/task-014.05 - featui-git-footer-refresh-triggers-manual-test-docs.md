---
id: TASK-014.05
title: 'feat(ui): git footer refresh triggers + manual test docs'
status: Done
assignee:
  - '@sean@gravener.net'
created_date: '2026-12-05T10:29:52Z'
updated_date: '2026-12-05T23:58:33Z'
labels: []
dependencies:
  - TASK-014.01
  - TASK-014.03
parent_task_id: TASK-014
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Ties TASK-014.01's status model to the UI: refreshing on workspace open and on window focus regain, plus the manual verification steps that can't be covered by unit tests. Depends on the footer existing (TASK-014.03) and the status model (TASK-014.01).

Refresh trigger flow:

  workspace opened  ----\
  window focus regain --+--> refresh_git_status() --> footer row (TASK-014.03) repaints
  Refresh Status (menu) /

No polling: only these three triggers call into TASK-014.01, so an idle app makes no repeated git calls.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Git status refreshes automatically when a workspace folder is opened or changed
- [ ] #2 Git status refreshes when the application window regains focus (iced::window::Event::Focused)
- [x] #3 A stale status reply for a workspace root that is no longer open is discarded rather than displayed
- [x] #4 docs/MANUAL_TEST.md gains steps covering: opening a repo folder, a non-repo folder, a detached-HEAD checkout, and a branch with no upstream, plus exercising each of the four menu actions
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. show_workspace (the single choke point for Mode::Folder, reached from FolderOpened and finish_open/WorkspaceOpened) clears self.git and starts refresh_git_status() whenever a workspace opens or changes — the auto-refresh-on-open trigger. show_workspace and finish_open change from () to Task<Message> to carry that out.
2. subscription.rs gains a git_focus_refresh subscription mapping iced::window::Event::Focused to Message::RefreshGitStatus.
3. The stale-reply guard (GitStatusLoaded discarding a reply for a root that's no longer open) already exists from TASK-014.03 — AC3 is covered by its existing tests, not new code.
4. New docs/MANUAL_TEST.md with the steps AC4 asks for.
5. Unit tests for the open/change trigger; cargo fmt, clippy -D warnings, cargo test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
show_workspace now returns Task<Message> and clears self.git before calling refresh_git_status(), so switching from one workspace to another shows 'Checking...' rather than briefly keeping the old repo's branch/counts under the new workspace's name — the same bug AC5 (TASK-014.03, left unchecked pending this subtask) was about. finish_open and its one caller (the WorkspaceOpened arm in update/files.rs) updated to propagate the Task; 5 existing test call sites updated to discard it (let _ = ...), since show_workspace's own tests don't need the git side effect. Added git_focus_refresh to subscription.rs, following the same iced::event::listen_with shape as the existing file_dropped/close_requested subscriptions (which are likewise not unit-tested directly — iced::Subscription's closures aren't exposed as callable functions — so this one is verified manually, step 6 in the new docs/MANUAL_TEST.md). New test showing_a_workspace_starts_a_fresh_git_status_query confirms both the clear and the new query starting. cargo fmt/clippy(-D warnings)/test clean (644 tests, +1).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Git status now refreshes automatically on workspace open/change (show_workspace clears the old status and starts a fresh query) and on window focus regain (a new git_focus_refresh subscription); a stale reply for a workspace that's no longer open was already discarded by TASK-014.03's GitStatusLoaded handler. docs/MANUAL_TEST.md added with the four-workspace setup and 8 verification steps AC4 asks for. AC2 (focus-regain refresh) can't be exercised by cargo test — iced's window-focus event only fires in a real windowing session — so it's left unchecked pending the manual run docs/MANUAL_TEST.md step 6 describes, same caveat already recorded for TASK-014.02's terminal-opening and TASK-034's scrollbar ACs. cargo fmt/clippy(-D warnings)/test clean (644 tests, +1). This closes out TASK-014: all five subtasks (domain model, terminal opener, footer+menu, changed-files dialog, refresh triggers+docs) are now Done.
<!-- SECTION:FINAL_SUMMARY:END -->
