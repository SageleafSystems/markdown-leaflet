---
id: TASK-036.01
title: 'feat(ui): split git status row into its own bordered card'
status: Done
assignee:
  - sean@gravener.net
created_date: '2026-12-06T12:33:01Z'
updated_date: '2026-12-06T13:01:30Z'
labels: []
dependencies: []
parent_task_id: TASK-036
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split out of TASK-036: the structural half of the layout change. Today `folder_sidebars` (src/app/view/folder_panes.rs) pushes `git_footer()` into the same `column!` as `file_list`, inside one `gutter_card` wrapper, so there is only one bordered card for the whole left sidebar. This subtask makes the git row its own sibling card at the left gutter's own root level, below the nav card, with a gap between them -- a sibling of the nav's existing card, not a child pushed inside it and not a new border added around the nav's content. The nav card itself must come out of this change pixel-for-pixel what it was before TASK-014 ever touched it.

See TASK-036 for the corrected ASCII prototype of the target layout.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The left sidebar's gutter_card renders the git status row as a second, independent box at its own root level, a sibling of the main (nav) card -- not nested inside the nav card's border and not a new border added around the nav's content
- [x] #2 The nav card is visually unchanged from before this change: no new border, padding, or style was added around it
- [x] #3 The new git status box reuses the same ring/border styling (radius, color) as the nav card, so the two read as siblings in one visual system
- [x] #4 A gap consistent with existing stacked-panel spacing separates the two cards
- [x] #5 The status row is hidden exactly as before (outside a repo / before the first status reply), leaving the nav card alone filling the sidebar in that case
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. In src/app/view/gutters.rs, extract the existing ring/border-drawing (the accent_card_inner + accent_card nested containers) out of gutter_card into a private ring_card() helper, parameterized so it can render with or without a header and with fill-height or shrink-to-content sizing.
2. Add a CardMetrics struct (appearance, width, side, content_pad) to keep gutter_card's argument count reasonable, and add a footer: Option<Element> parameter to gutter_card. When footer is Some, render a second ring_card (no header, shrink height) below the main (nav) ring_card in a column with spacing::GAP, all still inside the same outer margin/sidebar_well wrapper gutter_card already applies once.
3. In folder_panes.rs, stop wrapping the nav column in any new container/style -- it goes back to exactly what it was pre-TASK-014. folder_sidebars returns the git_footer() element separately (not merged into the nav column), and folder_overlays/the three other gutter_card call sites pass it through as the new footer parameter (None everywhere except the left docked nav card).
4. git_footer() goes back to returning its plain content (no border/padding of its own) since gutter_card now supplies the box around it.
5. Verify under Xvfb that the nav card has exactly one border (no inner nesting) and the git card is an independent sibling box below it with a gap, across: changes present (one-row and two-row git card), no changes (clean, single-row), and outside a repo (git card absent, nav card alone fills the slot).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Wrapped the nav column (nav_new_item_field + file_list) in its own container styled with theme::sidebar_card (spacing::list::CARD_PAD padding). When git_footer() is Some, it is stacked below the nav card in a column with spacing::GAP, instead of being pushed into the nav's own column. git_footer()'s container also switched from width(Fill) alone to the same sidebar_card style + CARD_PAD, so it now reads as its own bordered panel (its content/button styling is unchanged here; that's TASK-036.02). Verified visually with --__ml-mock-git-status=mixed under Xvfb: two separate rounded/bordered cards stacked with a gap, nav on top and git status below, matching the reference layout. cargo build/test/clippy -D warnings/fmt --check all clean (684 tests).

Corrected after user feedback: the first pass wrapped the nav's own column in a new theme::sidebar_card container inside the existing gutter_card and stacked the footer below that inner-bordered nav -- a nested/double border, not a root-level sibling. Reworked: gutters.rs's gutter_card now takes an optional footer and renders it as a second, independent ring_card() (same accent_card/accent_card_inner ring styling, radius and border as the nav) stacked below the main card with spacing::GAP, inside the same outer well/margin gutter_card already applied once -- the nav card itself goes back to being exactly what gutter_card produced before TASK-014 (no new border/padding around it). Extracted ring-drawing into a private ring_card() helper (shared by both boxes, parameterized by header presence and fill-vs-shrink height) and bundled appearance/width/side/content_pad into a new CardMetrics struct to keep gutter_card's argument count under clippy's too-many-arguments limit now that footer was added. All three other gutter_card call sites (right docked, right overlay, welcome left) pass footer: None. git_footer() reverted to returning plain content with no border of its own. Re-verified visually under Xvfb across all three states: two-row breakdown, single-row clean, and no-repo (nav card alone fills the slot) -- in every case the nav card has exactly one border and the git card is an independent sibling below it with a gap. cargo build/test(684, after restoring two test-mutated fixture files under tests/fixtures/ -- a pre-existing, unrelated fixture-mutation issue in the document tests, not caused by this change)/clippy -D warnings/fmt --check all clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
gutter_card (src/app/view/gutters.rs) now renders the git status row as a second, independent accent-ringed box (ring_card()) stacked below the main nav card with a spacing::GAP gap, both inside the same outer well/margin -- not nested inside the nav's own border. The nav card is unchanged from before TASK-014 (no extra border/padding was added around it). The new git box shares the nav card's width, radius and border via the same ring_card()/CardMetrics path. folder_sidebars/folder_overlays (folder_panes.rs) were reworked to pass the git status element through as gutter_card's new footer parameter instead of merging it into the nav's own column. Verified visually under Xvfb across changes-present (breakdown), no-changes (clean, single row), and no-repo (git card absent, nav card alone fills the slot). cargo build, cargo test (684 passed), cargo clippy --all-targets -D warnings, and cargo fmt --check are all clean.
<!-- SECTION:FINAL_SUMMARY:END -->
