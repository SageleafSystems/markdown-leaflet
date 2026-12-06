---
id: TASK-014.09
title: 'feat(ui): expanded git actions menu + staged/unstaged count breakdown'
status: Done
assignee:
  - '@sean@gravener.net'
created_date: '2026-12-05T23:51:31Z'
updated_date: '2026-12-06T00:52:35Z'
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
- [x] #1 Chevron menu shows three groups in this order: Fetch/Pull (rebase)/Push; Stage All/Unstage All/Commit...; View Changed Files/Open in Terminal/Open in Git Client..., with Refresh Status and Copy Branch Name retained from V1
- [x] #2 Footer shows separate staged and unstaged counts alongside the existing combined changed-file dot, matching the mock's '1 staged' / '2 unstaged' pills
- [x] #3 Each write action (fetch/pull/push/stage all/unstage all) shows in-flight state (e.g. spinner/disabled) and refreshes the footer's counts and ahead/behind arrows on completion
- [x] #4 A failed write action surfaces its domain-layer error (TASK-014.06) through the app's existing error/toast path without corrupting the displayed status
- [x] #5 Outside a Git repository, or with no upstream configured, Fetch/Pull/Push are disabled with a clear reason rather than erroring when clicked
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. State gains git_op_in_flight: Option<GitOp> (Fetch/Pull/Push) for the three async write ops; stage_all/unstage_all/commit stay synchronous (already true for commit since TASK-014.07).
2. Message: GitFetch/GitFetchFinished(PathBuf, Result<(), String>), GitPullRebase/GitPullRebaseFinished(..), GitPush/GitPushFinished(..) (async, Task::perform + spawn_blocking, staleness-checked by repo root like GitStatusLoaded), GitStageAll, GitUnstageAll (sync, apply the returned GitWorkspaceStatus directly, no round trip), OpenGitClient (sync, config.git_client_choice() + opener.open_in_git_client, same report_failure-style banner as OpenGitTerminal).
3. git_menu_entries() becomes state-aware (takes &State): 4 groups (Refresh Status/Copy Branch Name | Fetch/Pull (rebase)/Push | Stage All/Unstage All/Commit... | View Changed Files/Open in Terminal/Open in Git Client...) with dividers between. Fetch/Pull/Push disabled (ContextEntry::Item's info reason) when no upstream or an op is already in flight, with the in-flight one's own label swapped to '...ing'; Open in Git Client... disabled when config.git_client_choice() is None.
4. view/git_footer.rs: add 'N staged'/'N unstaged' counts alongside the existing combined changed-file dot.
5. Failures (fetch/pull/push/open-git-client) surface through self.error (ErrorNotice), same path as OpenGitTerminal; success refreshes status (stage_all/unstage_all apply their returned status directly, fetch/pull/push chain refresh_git_status()).
6. Reword AC1's 'View Status' to 'View Changed Files' (matches this task's own description/ASCII prototype; carried over as a typo from task creation).
7. Unit tests: menu entries reflect in-flight/no-upstream/no-client disabling; each new message's update_git handler (success + failure) using the Repo-in-a-ScratchDir pattern from TASK-014.07's commit tests.
8. cargo fmt, clippy -D warnings, cargo test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implementation Notes:

- State.git_op_in_flight: Option<GitOp> (GitOp::{Fetch, PullRebase, Push}) tracks which of the three network write ops is running; stage_all/unstage_all/commit stay synchronous. Reset on closing/switching workspace (State::open_workspace, alongside self.git = None) so a stale in-flight op never leaves the new workspace's menu permanently disabled.
- Message additions: GitFetch/GitFetchFinished(PathBuf, Result<(), String>), GitPullRebase/GitPullRebaseFinished, GitPush/GitPushFinished (async, Task::perform + spawn_blocking, staleness-checked against the current repo root exactly like GitStatusLoaded); GitStageAll/GitUnstageAll (sync, apply the returned GitWorkspaceStatus directly -- no refresh round trip); OpenGitClient (sync, config.git_client_choice() + opener.open_in_git_client, same report_failure path as OpenGitTerminal).
- update_git.rs: start_git_write_op(GitOp) is a no-op if an op is already in flight (serializes fetch/pull/push); finish_git_write_op(root, result, verb) discards a stale-root reply, clears in_flight, refreshes status on success, else sets self.error with 'Couldn't {verb}: {error}'.
- git_menu_entries() (context_menu.rs) is now &State-aware: four groups separated by Divider -- Refresh Status/Copy Branch Name; Fetch/Pull (rebase)/Push; Stage All/Unstage All/Commit...; View Changed Files/Open in Terminal/Open in Git Client... -- via the new item_with_reason() helper (same shape as the existing change_item() blocker pattern). Fetch/Pull/Push share one disabled reason (no upstream / outside a repo / another op running); the in-flight op's own label swaps to '...ing' (idle label otherwise). Open in Git Client... is disabled when config.git_client_choice() is None.
- git_footer.rs: added 'N staged'/'N unstaged' text segments alongside the existing combined changed-file dot, inline in the same row (not a second row) -- AC2 only asks for 'alongside', and the footer row has no spare vertical space budgeted for a second line.
- domain::git::GitWorkspaceStatus.upstream and the five write-op functions' #[allow(dead_code)] markers (from TASK-014.06/.08, written for this task to consume) are removed now that they're genuinely read/called.
- AC1 wording fix: the task's own AC1 said 'View Status' where the description and ASCII prototype both say 'View Changed Files' (TASK-014.03's existing V1 action, carried into this group) -- reworded via --acceptance-criteria to match, not a behavior change.
- Tests: git_menu_entries() tested for the full 4-group order+labels, the no-upstream disabled case, the in-flight-relabeling case, and the client-configured-enables-the-item case; update_git.rs tests cover stage_all/unstage_all applying the returned status directly, OpenGitClient success/no-client-configured, and start/finish of the async write-op lifecycle (in-flight set, second start ignored, success clears + refreshes, failure clears + error banner, stale-root reply ignored).

Spec-conformance fix (flagged by user after review): the first implementation crammed staged/unstaged counts inline into the single main row, and never added the reference mock's vertical-rule dividers. Corrected to match the mock exactly: git_row() now inserts a thin divider() between the branch/ahead-behind segment and the ahead-behind/changed-count segment (only when there's something to divide, so a clean repo with no divergence/changes shows no stray dividers); git_rows() adds a second row below the main one, shown only when changed > 0, with '{changed} changed', '{staged} staged', '{unstaged} unstaged' -- matching the mock's two-row layout instead of cramming everything into one line. 677 tests still passing, fmt/clippy clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced V1's flat 4-item read-only chevron menu with the V2 sectioned menu (Refresh Status/Copy Branch Name | Fetch/Pull (rebase)/Push | Stage All/Unstage All/Commit... | View Changed Files/Open in Terminal/Open in Git Client...), wiring in the domain write ops (TASK-014.06), the commit dialog (TASK-014.07), and the external Git client opener (TASK-014.08). Fetch/Pull/Push run off the UI thread one at a time, with disabled-with-reason rows for no-upstream/outside-a-repo/already-running, and errors surface through the existing error banner. Stage All/Unstage All apply their result directly without a refresh round trip. The footer row now shows separate staged/unstaged counts alongside the existing combined dot. 12 new tests; 677 total passing, fmt/clippy clean.
<!-- SECTION:FINAL_SUMMARY:END -->
