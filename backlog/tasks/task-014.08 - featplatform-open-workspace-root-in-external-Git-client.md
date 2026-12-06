---
id: TASK-014.08
title: 'feat(platform): open workspace root in external Git client'
status: Done
assignee:
  - '@sean@gravener.net'
created_date: '2026-12-05T23:51:30Z'
updated_date: '2026-12-06T00:13:37Z'
labels: []
dependencies: []
parent_task_id: TASK-014
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The expanded menu's 'Open in Git Client...' entry needs a cross-platform way to hand the workspace root to the user's Git GUI, parallel to TASK-014.02's open_in_terminal on the same Opener trait. Unlike the terminal case, there is no safe way to resolve an arbitrary config-file command/path (src/domain/editors.rs's EDITORS list is deliberately fixed and never config-driven, 'so a Markdown file or config.toml cannot make the app run an arbitrary program' — a free-text git-client command would reopen exactly that hole). This follows the same fixed-list convention as EDITORS: a small hardcoded list of common Git GUI clients the user picks from in settings, never a free-form path.

Resolution flow:

  open_in_git_client(workspace_root)
    |
    +-- config.git.client names a GIT_CLIENTS entry? --yes--> spawn its fixed command with workspace_root
    |                                                |
    |                                               no / unset / unrecognized
    |                                                v
    +-- Err("no Git client configured") -> surfaced via toast, never a silent no-op, never a guess
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A small fixed list of common Git GUI clients (name + launch command), e.g. GIT_CLIENTS in src/domain/git_clients.rs, mirrors src/domain/editors.rs's EDITORS: never read as an arbitrary command from config, only ever one of these fixed entries
- [x] #2 Opener gains open_in_git_client(&self, dir: &Path, command: &str) -> std::io::Result<()>, spawning command with dir as its working directory/argument
- [x] #3 Config gains a [git] client setting naming one of GIT_CLIENTS' command strings; unset or unrecognized means 'no client configured', same not-fail-the-whole-file fallback as default_editor
- [x] #4 The directory passed to the client is the Git workspace root, never shell-interpolated
- [x] #5 A failure (no client configured, spawn error) surfaces through the app's existing error/toast path instead of panicking
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Design change made during planning (flagged to and confirmed by the user): the originally specced free-text configured command/path was dropped in favor of a fixed list (src/domain/git_clients.rs::GIT_CLIENTS: GitHub Desktop/GitKraken/Sourcetree/Fork/Sublime Merge/gitg), matching domain::editors::EDITORS' established convention that config.toml can never name an arbitrary program to execute. Config gains [git].client: Option<String> (mirrors [editing].default_editor) plus Config::git_client_choice() resolving it against GIT_CLIENTS, falling back to None for unset/unrecognized rather than failing the whole config file. Opener::open_in_git_client(dir, command) spawns the given fixed command with dir as its sole argv entry (no OS cfg-gating needed, unlike open_in_terminal, since GUI clients are launched the same way cross-platform). Everything is #[allow(dead_code)] until TASK-014.09 wires the menu action. 4 new unit tests (658 total): GIT_CLIENTS name/command uniqueness, git_client_choice resolving a known command/unset/unrecognized; RecordingOpener (testutil.rs) extended with a GitClient call variant for future UI tests. cargo fmt/clippy(-D warnings)/test all clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added 'Open in Git Client...' at the platform/domain layer: a fixed GIT_CLIENTS list (src/domain/git_clients.rs, same security convention as EDITORS — never a config-driven arbitrary command), a [git].client config setting resolved via Config::git_client_choice(), and Opener::open_in_git_client(dir, command) which spawns the chosen client with the workspace root as its only argument (no shell interpolation). Scope changed from the original free-text-command spec to this fixed-list approach after flagging the conflict with editors.rs's no-arbitrary-exec convention; confirmed with the user before implementing. 4 new unit tests (658 total), cargo fmt/clippy(-D warnings)/test all clean. Not yet wired into any UI (TASK-014.09).
<!-- SECTION:FINAL_SUMMARY:END -->
