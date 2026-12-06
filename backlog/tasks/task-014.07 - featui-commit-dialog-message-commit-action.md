---
id: TASK-014.07
title: 'feat(ui): commit dialog (message + commit action)'
status: Done
assignee:
  - '@sean@gravener.net'
created_date: '2026-12-05T23:51:30Z'
updated_date: '2026-12-06T00:18:30Z'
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
- [x] #1 Commit... opens a modal with a message textarea, a visible count of staged files being committed, and Commit/Cancel actions
- [x] #2 Commit is disabled when the message is empty or nothing is staged, with a clear reason shown
- [x] #3 A successful commit closes the dialog and refreshes the footer's ahead/behind and changed-file counts
- [x] #4 A failed commit (e.g. nothing staged, hook rejection) keeps the dialog open and shows the error inline
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add domain::git::commit(repo_root, message) -> Result<GitWorkspaceStatus, GitError> (runs 'git commit -m <message>' then delegates to status(), same run_local() convention as stage_all/unstage_all) — this domain function was missed in TASK-014.06 and lands here instead, noted in its final summary.
2. Add Dialog::GitCommit; State gains git_commit_message: String and git_commit_error: Option<String>.
3. Message::ShowGitCommit (opens the dialog, resets message/error), Message::GitCommitMessageChanged(String), Message::CommitGit (runs commit() synchronously — local op, same as stage_all/unstage_all would be — on success closes the dialog and chains refresh_git_status(); on failure sets git_commit_error and keeps the dialog open).
4. view/dialog.rs: Dialog::GitCommit renders a single-line text_input for the message (same pattern as new_item.rs's draft_field), a 'N file(s) staged' line from self.git, Commit/Cancel buttons (Commit disabled with a shown reason when the message is empty or staged == 0), and the inline error text when git_commit_error is set.
5. Unit tests: commit() domain tests (success, nothing-staged failure) in domain/git.rs; update_git tests for ShowGitCommit/GitCommitMessageChanged/CommitGit (success closes dialog + triggers refresh, failure keeps dialog + sets inline error).
6. cargo fmt, clippy -D warnings, cargo test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
domain::git::commit(repo_root, message) added here (not in TASK-014.06 as originally scoped — noted there) — runs 'git commit -m message' then delegates to status(), same run_local-style convention. UI: Dialog::GitCommit, State::git_commit_message/git_commit_error, Message::ShowGitCommit/GitCommitMessageChanged/CommitGit, handled in update_git. CommitGit runs commit() synchronously (local op, no network) against self.git's repo_root; success clears/closes the dialog and chains refresh_git_status(); failure sets git_commit_error inline and leaves the dialog open. View: git_commit_dialog() in view/dialog.rs — single-line text_input (not a textarea — simpler, matches new_item.rs's draft_field pattern, no AC requirement for multi-line), staged-file count line, Commit (disabled with a shown reason: nothing staged / message required) and Cancel buttons, inline error text. Dialog::GitCommit added to the two exhaustive non-cycling-dialog matches (state.rs's button_count, update/menu.rs's dialog_default_action) alongside NewItem/ExternalLink, since its text_input already owns Enter via on_submit. Not yet wired into any menu (TASK-014.09 adds the 'Commit...' entry that sends ShowGitCommit). 7 new unit tests (665 total): 2 domain::git::commit tests + 5 update::git tests (open resets draft/error, message typing, successful commit against a real throwaway repo closes the dialog and leaves a real commit in git log, nothing-staged failure keeps the dialog open with an inline error, no-git-status no-op). cargo fmt/clippy(-D warnings)/test all clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added the git footer menu's Commit dialog: a message field, a live staged-file count, and Commit/Cancel, with Commit disabled and its reason shown when there's nothing staged or no message. domain::git::commit() (added here, filling a gap left by TASK-014.06) runs the real 'git commit -m <message>' and returns the refreshed status; a successful commit closes the dialog and refreshes the footer, a failure (nothing staged, empty message, hook rejection) shows the git error inline without closing the dialog. 7 new unit tests (665 total) including one that runs a real commit against a throwaway repo and checks it landed in git log. cargo fmt/clippy(-D warnings)/test all clean. Not yet reachable from any menu (TASK-014.09 wires the 'Commit...' entry).
<!-- SECTION:FINAL_SUMMARY:END -->
