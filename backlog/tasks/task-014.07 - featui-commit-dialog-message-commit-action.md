---
id: TASK-014.07
title: 'feat(ui): commit dialog (message + commit action)'
status: To Do
assignee: []
created_date: '2026-12-05T23:51:30Z'
updated_date: '2026-12-05T23:53:30Z'
labels: []
dependencies:
  - TASK-014.06
parent_task_id: TASK-014
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The expanded actions menu's 'Commit...' entry needs a small modal to collect a commit message and trigger the commit, matching the existing simple-dialog chrome (see Dialog::ExcludePatterns/ExternalLink pattern already used in TASK-014.04). Depends on the domain commit operation this task adds alongside stage/unstage (see TASK-014.06).

ASCII prototype:

  +-------------------------------------------+
  |  Commit                                [x] |
  +-------------------------------------------+
  |  1 file staged                             |
  |                                             |
  |  +---------------------------------------+ |
  |  | Commit message...                     | |
  |  |                                        | |
  |  +---------------------------------------+ |
  |                                             |
  +-------------------------------------------+
  |                        [Cancel] [Commit]   |
  +-------------------------------------------+

Disabled state (empty message or nothing staged):

  |                        [Cancel] [Commit*]  |
  |  * nothing staged / message required       |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Commit... opens a modal with a message textarea, a visible count of staged files being committed, and Commit/Cancel actions
- [ ] #2 Commit is disabled when the message is empty or nothing is staged, with a clear reason shown
- [ ] #3 A successful commit closes the dialog and refreshes the footer's ahead/behind and changed-file counts
- [ ] #4 A failed commit (e.g. nothing staged, hook rejection) keeps the dialog open and shows the error inline
<!-- AC:END -->
