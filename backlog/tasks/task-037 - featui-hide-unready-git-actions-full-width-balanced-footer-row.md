---
id: TASK-037
title: 'feat(ui): hide unready git actions + full-width balanced footer row'
status: Done
assignee:
  - sean@gravener.net
created_date: '2026-12-06T13:16:10Z'
updated_date: '2026-12-06T13:16:46Z'
labels: []
dependencies: []
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-036: two more rounds of feedback on the git status card.

1. Stage All / Unstage All / Commit... are implemented (GitStageAll, GitUnstageAll, ShowGitCommit and their handlers in src/app/update/git.rs) but the user judges them not ready to ship yet. Hide them from the git footer's actions menu (git_menu_entries in src/app/update/context_menu.rs) without deleting the underlying commands, handlers, or dialog -- this is a visibility change, not a feature removal, so it can be undone by restoring the three menu entries once the feature is ready.

2. The main status row (git_row in src/app/view/git_footer.rs) packed its branch/ahead-behind/changed-count/chevron groups tightly against the left edge, leaving the card's remaining width empty and the chevron sitting right after the last group instead of at the card's right edge. The user asked for the row's items to span the card's full width with the in-between space scaled to account for each group's own width and gaps -- i.e. the groups distributed across the row (branch pinned left, chevron pinned right, any present middle groups spread evenly between them) rather than left-aligned as a single packed cluster.

3. The user asked for a UI/UX spacing audit of the row once it spans the full width, to make sure gaps and alignment read as balanced rather than arbitrary.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Stage All, Unstage All, and Commit... no longer appear in the git footer's chevron menu; the surrounding menu dividers collapse to one between the network group (Fetch/Pull/Push) and the View Changed Files group, with no empty/double divider left behind
- [x] #2 The underlying GitStageAll/GitUnstageAll/ShowGitCommit messages, their update handlers, and the commit dialog are left in place (not deleted), so the feature can be re-exposed later by restoring the three menu entries
- [x] #3 The git status row's groups (branch, ahead/behind, changed-count/untracked, chevron) span the full width of the card: the branch group sits at the row's left edge and the chevron at its right edge, with any present middle groups spread with balanced space between them, instead of every group packed against the left edge
- [x] #4 The spacing is visually audited and balanced across the three practical shapes: branch-only (clean, no divergence), two groups (e.g. changes only, or divergence only), and all three groups present (divergence and changes) -- no group crowds another and no group looks stranded relative to the others
- [x] #5 Row content itself (which icons/counts appear, their colors, the second staged/unstaged breakdown row) is unchanged; this is a menu-visibility and layout-only change
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. In src/app/update/context_menu.rs's git_menu_entries, remove the Stage All/Unstage All/Commit... items and their surrounding Divider, leaving one divider between the network group and View Changed Files.
2. Mark the now-unreachable Message::ShowGitCommit/GitStageAll/GitUnstageAll variants #[allow(dead_code)] with a comment pointing at this task, rather than deleting them or their handlers/dialog.
3. Update context_menu.rs's existing menu-order and index-based tests for the new, shorter entry list.
4. In src/app/view/git_footer.rs's git_row, replace the single tightly-packed row with group-based composition: a branch group, an optional ahead/behind group, an optional changed/untracked group, and the chevron, joined with Length::Fill spacers instead of fixed small gaps -- this spans the row across the card's width with the branch at the left edge and the chevron at the right edge. Drop the now-redundant divider() rule function (the Fill gaps replace it).
5. Visually audit the result under Xvfb across branch-only, two-group, and three-group (divergence + changes) cases, adjusting internal group spacing if anything looks cramped or unbalanced.
6. cargo build/test/clippy -D warnings/fmt, restoring any test-mutated fixtures under tests/fixtures/ afterward (pre-existing, unrelated issue).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Menu: removed Stage All/Unstage All/Commit... items and the divider pair around them from git_menu_entries, leaving one divider between the network group and View Changed Files. Message::ShowGitCommit/GitStageAll/GitUnstageAll marked #[allow(dead_code)] (pointing at this task) since they're otherwise unreachable now -- handlers, dialog, and domain code untouched. Updated the two index/order-based tests in context_menu.rs for the shorter entry list. Row layout: git_row now builds a branch group, an optional ahead/behind group, an optional changed/untracked group, and the chevron, joined with Space::new().width(Fill) instead of fixed GAP_TIGHT gaps between groups and the old divider() rule lines (removed, now dead with the Fill gaps providing the separation). Visually verified under Xvfb across branch-only (clean), two-group (staged-only), and three-group (mixed) cases: branch sits at the card's left edge, chevron at its right edge, and present middle groups are evenly spread between them in every case -- no crowding or stranded groups. cargo build/test(684)/clippy -D warnings/fmt --check all clean; no fixture files were left mutated.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
git_menu_entries (src/app/update/context_menu.rs) no longer offers Stage All, Unstage All, or Commit... -- they're hidden pending readiness, not removed: their messages/handlers/dialog are intact, marked #[allow(dead_code)] with a comment pointing back here so they can be re-exposed by restoring the three menu entries. The surrounding dividers collapsed to the single one that already separated the network group from View Changed Files. git_row (src/app/view/git_footer.rs) was rebuilt around Length::Fill spacers between its branch/ahead-behind/changed-untracked/chevron groups in place of the old fixed small gaps and manual divider rules, so the row now spans the card's full width with the branch pinned left, the chevron pinned right, and whichever middle groups are present spread evenly between them. Verified visually under Xvfb across branch-only, two-group, and three-group cases -- balanced in all three, nothing crowded or stranded. Row content and the second staged/unstaged breakdown line are unchanged. cargo build, cargo test (684 passed), cargo clippy --all-targets -D warnings, and cargo fmt --check are all clean.
<!-- SECTION:FINAL_SUMMARY:END -->
