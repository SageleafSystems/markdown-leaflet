---
id: TASK-014.06
title: >-
  feat(domain): git write operations (fetch, pull --rebase, push, stage all,
  unstage all)
status: Done
assignee:
  - '@sean@gravener.net'
created_date: '2026-12-05T23:51:29Z'
updated_date: '2026-12-06T00:08:19Z'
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
- [x] #1 A GitWorkspace (or equivalent) trait/module exposes fetch(), pull_rebase(), push(), stage_all(), and unstage_all() operations distinct from the read-only status model in TASK-014.01
- [x] #2 fetch/pull/push are plain blocking functions with no shared/global or UI-thread state, safe to run via tokio::spawn_blocking exactly like TASK-014.01's status() — the async wrapper and in-flight state live in TASK-014.09
- [x] #3 Each operation surfaces success/failure (auth failure, merge conflict on pull, rejected push, network error) as a typed result, not a panic or swallowed error
- [x] #4 stage_all/unstage_all operate on the full working tree and report the resulting changed/staged/unstaged counts
- [x] #5 Unit tests cover success and at least one failure path per operation against a throwaway git fixture repo
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extend src/domain/git.rs (no new module) with write operations, reusing its run()/status() helpers: fetch(root), pull_rebase(root), push(root) returning Result<(), GitWriteError>; stage_all(root), unstage_all(root) returning Result<GitWorkspaceStatus, GitError> by running 'git add -A'/'git reset' then delegating to status() for the resulting counts.
2. Add GitWriteError (thiserror) with Spawn/AuthenticationFailed/Conflict/Rejected/Network/Other variants, classified from git's stderr text via substring matching (e.g. '[rejected]'/'non-fast-forward' -> Rejected, 'Authentication failed'/'could not read Username' -> AuthenticationFailed, 'Could not resolve host'/'Connection timed out' -> Network, 'CONFLICT' -> Conflict, else Other).
3. pull_rebase runs 'git pull --rebase'; on a conflict it runs 'git rebase --abort' before returning Err(Conflict) so the workspace is left clean, never mid-rebase.
4. Unit tests against real throwaway repos (reusing the existing Repo/TempDir test helpers): fetch success + fetch from a bad remote URL (network-classified failure); pull_rebase clean fast-forward success + a real conflicting pull that is auto-aborted; push success against a bare 'remote' repo + push rejected by a diverged bare remote; stage_all/unstage_all success (counts change) + outside-a-repository failure for each.
5. cargo fmt, clippy -D warnings, cargo test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added fetch/pull_rebase/push/stage_all/unstage_all to src/domain/git.rs (same file as status(), reusing its run()/Command conventions, no new module). GitWriteError (thiserror) classifies fetch/pull/push failures from git's stderr/stdout text into AuthenticationFailed/Conflict/Rejected/Network/Other; pull_rebase runs 'git rebase --abort' on a detected conflict before returning Err so the workspace is never left mid-rebase. stage_all/unstage_all run 'git add -A'/'git reset' then delegate to status() for the resulting counts, returning the existing GitError/GitWorkspaceStatus types rather than a new error type. All 5 functions are #[allow(dead_code)] until TASK-014.07/.09 wire them in. 13 new unit tests (654 total) against real throwaway repos: fetch success (remote-tracking ref updates) + failure (nonexistent remote path, no real network); pull_rebase clean fast-forward + a real conflicting rebase that is auto-aborted (asserts no .git/rebase-merge|rebase-apply and HEAD unchanged); push success + rejected-by-diverged-bare-remote (asserts GitWriteError::Rejected), both over a local bare repo (no real network); stage_all/unstage_all success + outside-a-repository failure. cargo fmt/clippy(-D warnings)/test all clean. AC2 reworded during finalization: as originally written it described UI-layer async/in-flight behavior that belongs to TASK-014.09 (which already has its own AC for it); reworded to what this domain layer actually guarantees (plain blocking functions safe for spawn_blocking).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Extended src/domain/git.rs with the V2 write operations: fetch(), pull_rebase() (auto-aborts on conflict), push(), stage_all(), unstage_all(). Failures from fetch/pull/push are classified into a new GitWriteError (AuthenticationFailed/Conflict/Rejected/Network/Other) from git's output text; stage_all/unstage_all reuse the existing GitError/GitWorkspaceStatus types and return the refreshed status after the operation. All five are blocking functions, same convention as TASK-014.01's status(), meant to be run via tokio::spawn_blocking by their caller (TASK-014.09 wires that up, along with in-flight UI state). 13 new unit tests against real throwaway/bare git repos (654 total), no real network calls. cargo fmt/clippy(-D warnings)/test all clean. Not yet wired into any UI (every new item is #[allow(dead_code)] until TASK-014.07/.09 consume it).
<!-- SECTION:FINAL_SUMMARY:END -->
