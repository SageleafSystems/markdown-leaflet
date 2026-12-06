---
id: TASK-014.02
title: 'feat(platform): open workspace root in a terminal'
status: Done
assignee:
  - '@sean@gravener.net'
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
- [x] #1 Opener gains open_in_terminal(&self, dir: &Path) -> std::io::Result<()>, implemented for macOS (Terminal.app), Windows (cmd.exe), and Linux (a short fallback list of common terminal emulators, erroring only if none are found)
- [x] #2 The working directory passed to the terminal is the Git workspace root, never shell-interpolated (no command injection via an unusual path)
- [x] #3 A failure (no terminal found, spawn error) is returned as a plain Result, never a panic or a silently discarded error — surfacing it through the app's toast/error path is TASK-014.03's job when it wires the menu action to this method
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add open_in_terminal(&self, dir: &Path) -> std::io::Result<()> to the Opener trait (platform/opener.rs).
2. SystemOpener impl: macOS 'open -a Terminal <dir>'; Windows 'cmd /C start cmd /K cd /d <dir>'; Linux tries x-terminal-emulator, gnome-terminal, konsole, xterm in order via current_dir(dir), Err only if every spawn fails.
3. RecordingOpener (testutil.rs) gains OpenerCall::Terminal(PathBuf) + the trait method, matching the existing recording pattern.
4. Unit test: the recording opener call shape (can't exercise a real terminal spawn in CI); a doc comment states the no-shell-interpolation guarantee comes from passing dir as a distinct argv entry, never formatted into a string.
5. cargo fmt, clippy -D warnings, cargo test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Opener::open_in_terminal added, plus RecordingOpener::Terminal for tests. macOS: 'open -a Terminal <dir>'. Windows: spawns cmd.exe directly with current_dir(dir) and /K — no 'start'/cd string needed since cmd.exe already opens its own console window when spawned from a GUI app. Linux: tries x-terminal-emulator, gnome-terminal, konsole (with --workdir), xterm in order via current_dir, returning the last error only if every one fails to spawn. A source-guard test (open_in_terminal_never_builds_a_shell_command_string) asserts the file never contains a literal sh -c or a 'cd <dir> &&'-style format! string, the same guard-test pattern opener.rs already uses for trash(). Could not manually exercise a real terminal spawn in this sandbox (no GUI, and none of x-terminal-emulator/gnome-terminal/konsole/xterm are installed here) — flagged for a manual check on a real desktop, same caveat as TASK-034's scrollbar AC. cargo fmt/clippy(-D warnings)/test all clean (630 tests).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Opener gained open_in_terminal(dir), implemented per-OS (macOS Terminal.app, Windows cmd.exe, Linux fallback chain of common emulators), always passing dir as current_dir/a distinct argv entry so it can never be read as shell syntax. Returns a plain io::Result; wiring a failure into the app's toast path is left to TASK-014.03, which will call this from the footer's 'Open in Terminal' menu action. cargo fmt/clippy(-D warnings)/test clean (630 tests, +1 new). Manual verification of an actual terminal opening is still needed on a real desktop — not possible in this headless sandbox (no terminal emulators installed, no GUI).
<!-- SECTION:FINAL_SUMMARY:END -->
