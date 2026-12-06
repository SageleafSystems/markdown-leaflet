---
id: TASK-036.01
title: 'feat(ui): split git status row into its own bordered card'
status: Done
assignee:
  - sean@gravener.net
created_date: '2026-12-06T12:33:01Z'
updated_date: '2026-12-06T12:40:58Z'
labels: []
dependencies: []
parent_task_id: TASK-036
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split out of TASK-036: the structural half of the layout change. Today `folder_sidebars` (src/app/view/folder_panes.rs) pushes `git_footer()` into the same `column!` as `file_list`, inside one `gutter_card` wrapper, so there is only one bordered card for the whole left sidebar. This subtask makes the git row its own sibling card below the nav card, with a gap between them, instead of a child pushed inside the nav's card.

See TASK-036 for the full ASCII prototype of the target layout.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The left sidebar's gutter_card for the file nav contains only the nav content; the status row is a second, sibling bordered container below it
- [x] #2 The new container reuses theme::sidebar_card (or a style with the same radius and border color) rather than a one-off style
- [x] #3 A gap consistent with existing stacked-panel spacing separates the two cards
- [x] #4 The status row is hidden exactly as before (outside a repo / before the first status reply), leaving the nav card alone filling the sidebar in that case
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. In src/app/view/folder_panes.rs `folder_sidebars`: wrap the existing nav column (nav_new_item_field + file_list) in its own container styled with theme::sidebar_card, padded with spacing::list::CARD_PAD, filling remaining height.
2. When self.git_footer() returns Some, stack it below the nav card in a column![nav_card, footer] with spacing::GAP between them and height(Fill) on the column; when None, the nav card alone fills the slot unchanged.
3. Leave git_footer()'s own content/button styling untouched (that's TASK-036.02); only change where/how its container sits relative to the nav.
4. Verify by running the app and toggling: with changes present (two-row and one-row git card), with none (git row hidden, nav card alone fills height), and outside a repo.
5. cargo test / clippy / fmt.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Wrapped the nav column (nav_new_item_field + file_list) in its own container styled with theme::sidebar_card (spacing::list::CARD_PAD padding). When git_footer() is Some, it is stacked below the nav card in a column with spacing::GAP, instead of being pushed into the nav's own column. git_footer()'s container also switched from width(Fill) alone to the same sidebar_card style + CARD_PAD, so it now reads as its own bordered panel (its content/button styling is unchanged here; that's TASK-036.02). Verified visually with --__ml-mock-git-status=mixed under Xvfb: two separate rounded/bordered cards stacked with a gap, nav on top and git status below, matching the reference layout. cargo build/test/clippy -D warnings/fmt --check all clean (684 tests).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
folder_sidebars now wraps the nav column in its own theme::sidebar_card container; when git_footer() is Some, it is a sibling card below it in a spacing::GAP column, no longer a child pushed into the nav's own column. git_footer()'s container picked up the same sidebar_card style + CARD_PAD so it reads as a bordered panel rather than a plain full-width row. No repo / before first status reply: footer stays None and the nav card alone fills the slot, unchanged from before. Verified by running the app under Xvfb with --__ml-mock-git-status=mixed and screenshotting: two separate rounded/bordered cards, nav on top with a gap above the git status card below, matching the reference layout. cargo build, cargo test (684 passed), cargo clippy --all-targets -D warnings, and cargo fmt --check are all clean. Row content and button/pill styling are untouched -- that's TASK-036.02.
<!-- SECTION:FINAL_SUMMARY:END -->
