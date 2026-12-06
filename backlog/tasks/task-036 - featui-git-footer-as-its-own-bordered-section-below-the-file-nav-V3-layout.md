---
id: TASK-036
title: >-
  feat(ui): git footer as its own bordered section below the file nav (V3
  layout)
status: Done
assignee: []
created_date: '2026-12-06T12:32:44Z'
updated_date: '2026-12-06T13:01:42Z'
labels: []
dependencies: []
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-014: the user reviewed the shipped git footer and says it reads wrong. Right now `git_footer()` (src/app/view/git_footer.rs) renders as a `button` with a pill/border shape, appended as a plain child inside the file nav's own bordered card (`folder_sidebars` in src/app/view/folder_panes.rs, pushed onto the same `column!` as `file_list`). That makes the whole git status row look and feel like a single clickable button floating inside the nav, rather than a distinct area of the sidebar.

The user's reference screenshot (attached to this task) shows the left sidebar as two separate rounded, bordered sections stacked vertically with a gap between them: a tall card for the file nav (unchanged), and a shorter card below it, flush to the bottom of the sidebar, for the git status/actions row. Both share the same corner radius and border weight, so they read as siblings in the same visual system -- not one card nested inside the other, and not a button sitting inside the nav's card.

Corrected ASCII prototype of the target layout (left sidebar column only; this supersedes an earlier version of this prototype that nested a new border inside the nav card -- see notes):

```
left gutter slot
+------------------------------------+
|  +--- gutter_card (nav, unchanged) -+ |
|  |  [header: toggle / New / etc.] | |
|  |  docs/                         | |
|  |  readme.md                     | |
|  |  changelog.md                  | |
|  +---------------------------------+ |
|                                      |
|  +--- git status card (new, sibling, same radius/border) --+
|  |  main  ^2 v0 *3 +1              v |
|  +------------------------------------+
+--------------------------------------+
```

Key differences from today's layout:
- The git status row becomes an independent, root-level box in the left gutter's own slot -- a sibling to the nav's existing card, not nested inside it and not a one-off border added to the nav. The nav card itself is pixel-for-pixel what it was before TASK-014 ever touched it.
- A visible gap between the two cards (same gap used elsewhere between stacked sidebar panels), not the row flush against the nav card's bottom edge.
- The git card fills the sidebar's width and sits at the bottom, same as today, but is no longer a `button` -- clicking anywhere in the row should not read as "pressing" a button; only the chevron/row opens the actions menu via the existing `AnchorArea`, same interaction as now, just without the button-press visual affordance.
- No change to the row's *content* (branch, ahead/behind, changed dot, untracked count, staged/unstaged breakdown, chevron) or to the actions menu itself -- this is a container/layout change only.

Scope is confined to src/app/view/folder_panes.rs (`folder_sidebars`, `folder_overlays`), src/app/view/gutters.rs (`gutter_card`, which needs to grow a `footer` box at its own root level rather than inside its single content area), and src/app/view/git_footer.rs. No domain or menu logic changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Left sidebar renders the git status row inside its own bordered, rounded container visually separate from the file nav's card, with a gap between the two, matching the reference screenshot
- [x] #2 The git section's border radius and border color match the file nav card's (theme::sidebar_card), so the two read as siblings in the same visual system
- [x] #3 The git row is no longer styled or behaves as a pressable button; only the chevron/row still opens the actions menu through the existing AnchorArea, with no button press/hover affordance applied to the whole row
- [x] #4 Git row content (branch, ahead/behind, changed dot, untracked count, staged/unstaged breakdown, chevron) and the actions menu are unchanged
- [x] #5 Layout holds correctly when there is no repo (row hidden, nav card alone fills the sidebar), when there are no changes (single-row git card), and when staged/unstaged breakdown is shown (two-row git card)
- [x] #6 Manual test steps for the new layout are added to docs/MANUAL_TEST.md
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented via two subtasks: TASK-036.01 (structural split into sibling sidebar_card containers) and TASK-036.02 (dropped the button/pill_button_style affordance). Visually verified under Xvfb (--__ml-mock-git-status=mixed/clean, and a non-repo folder): two-row (staged+unstaged breakdown), single-row (clean), and hidden (non-repo, nav card alone fills height) all render correctly as two separate bordered/rounded cards with a gap, matching the reference screenshot. cargo build/test(684)/clippy -D warnings/fmt --check all clean throughout. Added a V3-layout manual-test section to docs/MANUAL_TEST.md.

Correction: the first implementation wrapped the nav's own column in a new theme::sidebar_card container inside the existing gutter_card, then stacked the git row below that inner-bordered nav -- the user caught this as a double/nested border, not a root-level sibling. Reworked: gutter_card (src/app/view/gutters.rs) now takes an optional footer box and renders it as a second, independent accent-ringed card stacked below the main (nav) card with a spacing::GAP gap, inside the same outer well/margin -- the nav card is untouched (exactly what gutter_card produced before TASK-014). Extracted the ring-drawing logic into a private ring_card() helper shared by both boxes, and bundled appearance/width/side/content_pad into a new CardMetrics struct to keep gutter_card's argument count under clippy's limit now that footer was added. git_footer() goes back to returning plain content (no border of its own) since gutter_card now supplies it. Re-verified visually under Xvfb: the nav card has exactly one border (no inner nesting) and the git status card is a true sibling below it with a gap, matching the corrected ASCII prototype.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The git status row is a second, independent bordered/rounded box at the left gutter's own root level (gutter_card's new footer parameter in src/app/view/gutters.rs), stacked below the file nav's card with a gap -- not nested inside the nav's card, and the nav card itself is unchanged from before TASK-014. Both boxes share the same accent-ring styling (radius, border) via a shared ring_card() helper. The row no longer looks or behaves like a pressable button (TASK-036.02, unaffected by the structural correction); only the chevron/row opens the actions menu via the existing AnchorArea. Row content and the menu are unchanged. An initial implementation nested a new border inside the nav card instead of making the git row a root-level sibling -- caught by the user from a screenshot and corrected (see TASK-036.01's notes); the ASCII prototype in this task's description was updated to match. Verified visually under Xvfb across all three layout states (breakdown, clean/single-row, no-repo). cargo build, cargo test (684 passed), cargo clippy --all-targets -D warnings, and cargo fmt --check all clean. docs/MANUAL_TEST.md's V3-layout section covers the corrected structure. Both subtasks Done.
<!-- SECTION:FINAL_SUMMARY:END -->
