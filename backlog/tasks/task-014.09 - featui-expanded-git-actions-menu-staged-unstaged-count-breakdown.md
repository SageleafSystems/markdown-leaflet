---
id: TASK-014.09
title: 'feat(ui): expanded git actions menu + staged/unstaged count breakdown'
status: To Do
assignee: []
created_date: '2026-12-05T23:51:31Z'
updated_date: '2026-12-05T23:57:08Z'
labels: []
dependencies:
  - TASK-014.06
  - TASK-014.07
  - TASK-014.08
parent_task_id: TASK-014
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Replaces/extends TASK-014.03's read-only chevron menu with the sectioned menu from the user's reference mock: Fetch / Pull (rebase) / Push, then Stage All / Unstage All / Commit..., then View Status / Open in Git Client... (with a divider between each group). The footer row's existing combined changed-file count is supplemented with the mock's separate 'N staged' / 'N unstaged' breakdown. Wires the domain write operations (TASK-014.06), the commit dialog (TASK-014.07), and the external-git-client opener (TASK-014.08) into the menu; branch switching stays out of scope for V2 as it was for V1.

ASCII prototype (footer row, V2). Thin vertical rules divide branch / ahead-behind / changed-counts segments, same as V1; the trailing [...] ellipsis button is the single menu trigger (not a chevron on the branch name):

  +--------------------------------------------------+
  |  (git) main v  |  ^2 v1  |  *3  +2        [...]   |
  +--------------------------------------------------+
  |  3 changed   1 staged   2 unstaged                |
  +--------------------------------------------------+
                                                 ^
                                      ellipsis button opens menu

Expanded actions menu (V2, replaces V1's flat list), opened from [...]:

  +-----------------------------+
  | Refresh Status               |
  | Copy Branch Name             |
  |-------------------------------|
  | Fetch                         |
  | Pull (rebase)                 |
  | Push                          |
  |-------------------------------|
  | Stage All                     |
  | Unstage All                   |
  | Commit...                     |
  |-------------------------------|
  | View Changed Files            |
  | Open in Terminal               |
  | Open in Git Client...          |
  +-----------------------------+

Disabled example (no upstream configured):

  | Fetch                  (dim) |
  | Pull (rebase)           (dim) |
  | Push                    (dim) |
  | -> no upstream configured     |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Chevron menu shows three groups in this order: Fetch/Pull (rebase)/Push; Stage All/Unstage All/Commit...; View Status/Open in Git Client..., with Refresh Status and Copy Branch Name retained from V1
- [ ] #2 Footer shows separate staged and unstaged counts alongside the existing combined changed-file dot, matching the mock's '1 staged' / '2 unstaged' pills
- [ ] #3 Each write action (fetch/pull/push/stage all/unstage all) shows in-flight state (e.g. spinner/disabled) and refreshes the footer's counts and ahead/behind arrows on completion
- [ ] #4 A failed write action surfaces its domain-layer error (TASK-014.06) through the app's existing error/toast path without corrupting the displayed status
- [ ] #5 Outside a Git repository, or with no upstream configured, Fetch/Pull/Push are disabled with a clear reason rather than erroring when clicked
<!-- AC:END -->
