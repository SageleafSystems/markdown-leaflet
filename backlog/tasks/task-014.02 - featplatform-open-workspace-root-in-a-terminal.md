---
id: TASK-014.02
title: 'feat(platform): open workspace root in a terminal'
status: To Do
assignee: []
created_date: '2026-12-05T10:29:29Z'
updated_date: '2026-12-05T23:58:29Z'
labels: []
dependencies: []
parent_task_id: TASK-014
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The footer menu's 'Open in Terminal' action needs a cross-platform way to launch a terminal at the workspace root. platform/opener.rs already has this per-OS cfg shape for reveal() (Finder/Explorer/file manager); this adds the terminal equivalent to the same Opener trait so update/git.rs (TASK-037) can call it without OS-specific code of its own.

Resolution flow:

  open_in_terminal(workspace_root)
    |
    +-- macOS   -> Terminal.app
    +-- Windows -> cmd.exe
    +-- Linux   -> try fallback list in order:
                     x-terminal-emulator, gnome-terminal, konsole, xterm, ...
                   -> first one found on PATH wins
                   -> none found -> Err(surfaced via toast), never panics
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Opener gains open_in_terminal(&self, dir: &Path) -> std::io::Result<()>, implemented for macOS (Terminal.app), Windows (cmd.exe), and Linux (a short fallback list of common terminal emulators, erroring only if none are found)
- [ ] #2 The working directory passed to the terminal is the Git workspace root, never shell-interpolated (no command injection via an unusual path)
- [ ] #3 A failure (no terminal found, spawn error) surfaces through the app's existing error/toast path instead of panicking or being silently swallowed
<!-- AC:END -->
