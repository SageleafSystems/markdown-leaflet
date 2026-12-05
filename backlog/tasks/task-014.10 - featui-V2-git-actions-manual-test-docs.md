---
id: TASK-014.10
title: 'feat(ui): V2 git actions manual test docs'
status: To Do
assignee: []
created_date: '2026-12-05T23:51:32Z'
labels: []
dependencies:
  - TASK-014.09
parent_task_id: TASK-014
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Parallel to TASK-014.05's V1 manual-test coverage, the V2 write operations (fetch/pull/push/stage/unstage/commit/open-in-client) need their own manual verification steps, since network and external-process behavior can't be fully covered by unit tests.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Manual test doc covers: fetch with/without upstream changes, pull with a clean fast-forward, pull with a conflict, push success, push rejected (non-fast-forward), stage all, unstage all, commit with/without a message, and open-in-git-client with/without a client configured
- [ ] #2 Doc lives alongside TASK-014.05's V1 manual test docs (same location/format)
<!-- AC:END -->
