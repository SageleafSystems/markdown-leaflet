---
id: TASK-014.05
title: 'feat(ui): git footer refresh triggers + manual test docs'
status: To Do
assignee: []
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
- [ ] #1 Git status refreshes automatically when a workspace folder is opened or changed
- [ ] #2 Git status refreshes when the application window regains focus (iced::window::Event::Focused)
- [ ] #3 A stale status reply for a workspace root that is no longer open is discarded rather than displayed
- [ ] #4 docs/MANUAL_TEST.md gains steps covering: opening a repo folder, a non-repo folder, a detached-HEAD checkout, and a branch with no upstream, plus exercising each of the four menu actions
<!-- AC:END -->
