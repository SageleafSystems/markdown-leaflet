---
id: TASK-014.08
title: 'feat(platform): open workspace root in external Git client'
status: To Do
assignee: []
created_date: '2026-12-05T23:51:30Z'
updated_date: '2026-12-05T23:58:43Z'
labels: []
dependencies: []
parent_task_id: TASK-014
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The expanded menu's 'Open in Git Client...' entry needs a cross-platform way to hand the workspace root to the user's Git GUI, parallel to TASK-014.02's open_in_terminal on the same Opener trait. Unlike the terminal case there is no single standard app per OS, so this should prefer a user-configured client path/command and fall back to a reasonable per-OS default (or a clear 'no client configured' state) rather than guessing.

Resolution flow:

  open_in_git_client(workspace_root)
    |
    +-- settings.git_client_command set? --yes--> spawn configured command with workspace_root
    |                                   |
    |                                  no
    |                                   v
    +-- per-OS default client installed? --yes--> spawn it
    |                                    |
    |                                   no
    |                                    v
    +-- Err("no Git client configured") -> surfaced via toast, never a silent no-op
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Opener gains an open_in_git_client(&self, dir: &Path) equivalent, implemented behind the same per-OS cfg shape as open_in_terminal
- [ ] #2 A user-configurable Git client command/path exists in settings; when unset, the action surfaces a clear message instead of silently failing or guessing a client
- [ ] #3 The directory passed to the client is the Git workspace root, never shell-interpolated
- [ ] #4 A failure (no client configured, spawn error) surfaces through the app's existing error/toast path instead of panicking
<!-- AC:END -->
