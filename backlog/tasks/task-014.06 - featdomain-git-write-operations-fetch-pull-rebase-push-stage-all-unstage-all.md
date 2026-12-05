---
id: TASK-014.06
title: >-
  feat(domain): git write operations (fetch, pull --rebase, push, stage all,
  unstage all)
status: To Do
assignee: []
created_date: '2026-12-05T23:51:29Z'
updated_date: '2026-12-05T23:58:38Z'
labels: []
dependencies: []
parent_task_id: TASK-014
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
V2 scope: the user's expanded mock for the git footer menu (sections: Fetch/Pull(rebase)/Push, then Stage All/Unstage All/Commit..., then View Status/Open in Git Client...) adds real write/network operations beyond V1's read-only menu (TASK-014.01-.05), which explicitly deferred these. This task is the domain layer those menu actions call into: it does not touch the menu UI itself (TASK-014.09) or the commit message dialog (TASK-014.07).

Operation state shape, shared by fetch/pull/push (stage_all/unstage_all are synchronous, no in-flight state needed):

  Idle --(menu action)--> InFlight --(ok)--> Idle (status refreshed)
                              |
                              +--(err: auth | conflict | rejected | network)--> Idle (error surfaced via toast)

TASK-014.09 renders InFlight as a disabled/spinner state on the menu item that triggered it; no new global 'busy' flag for the whole footer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A GitWorkspace (or equivalent) trait/module exposes fetch(), pull_rebase(), push(), stage_all(), and unstage_all() operations distinct from the read-only status model in TASK-014.01
- [ ] #2 fetch/pull/push run asynchronously and do not block the UI thread; callers can observe in-flight vs. completed state
- [ ] #3 Each operation surfaces success/failure (auth failure, merge conflict on pull, rejected push, network error) as a typed result, not a panic or swallowed error
- [ ] #4 stage_all/unstage_all operate on the full working tree and report the resulting changed/staged/unstaged counts
- [ ] #5 Unit tests cover success and at least one failure path per operation against a throwaway git fixture repo
<!-- AC:END -->
