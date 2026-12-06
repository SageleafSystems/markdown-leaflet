---
id: TASK-036
title: >-
  feat(ui): git footer as its own bordered section below the file nav (V3
  layout)
status: Done
assignee: []
created_date: '2026-12-06T12:32:44Z'
updated_date: '2026-12-06T12:45:28Z'
labels: []
dependencies: []
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-014: the user reviewed the shipped git footer and says it reads wrong. Right now `git_footer()` (src/app/view/git_footer.rs) renders as a `button` with a pill/border shape, appended as a plain child inside the file nav's own bordered card (`folder_sidebars` in src/app/view/folder_panes.rs, pushed onto the same `column!` as `file_list`). That makes the whole git status row look and feel like a single clickable button floating inside the nav, rather than a distinct area of the sidebar.

The user's reference screenshot (attached to this task) shows the left sidebar as two separate rounded, bordered sections stacked vertically with a gap between them: a tall card for the file nav (unchanged), and a shorter card below it, flush to the bottom of the sidebar, for the git status/actions row. Both share the same corner radius and border weight as the nav card (`theme::sidebar_card`), so they read as siblings in the same visual system, not a button sitting inside the other card.

ASCII prototype of the target layout (left sidebar column only):

```
+-------------------------------+
|                               |
|   /-----------------------\   |
|   |  File Nav             |   |
|   |  -------------        |   |
|   |  > docs/              |   |
|   |    readme.md          |   |
|   |    changelog.md       |   |
|   |  > src/               |   |
|   |                       |   |
|   |                       |   |
|   \-----------------------/   |
|                               |
|   /-----------------------\   |
|   | git  main  ^2 v0 *3 +1 v| |
|   \-----------------------/   |
|                               |
+-------------------------------+
```

Key differences from today's layout:
- Two bordered/rounded containers, same radius and border color as `theme::sidebar_card`, not one card with the footer nested inside it.
- A visible gap between the two cards (same gap used elsewhere between stacked sidebar panels), not the footer flush against the nav card's bottom edge.
- The git card fills the sidebar's width and sits at the bottom, same as today, but is no longer a `button` -- clicking anywhere in the row should not read as "pressing" a button; only the chevron/row opens the actions menu via the existing `AnchorArea`, same interaction as now, just without the button-press visual affordance (hover/pressed states copied from `theme::count_badge`).
- No change to the row's *content* (branch, ahead/behind, changed dot, untracked count, staged/unstaged breakdown, chevron) or to the actions menu itself -- this is a container/layout change only.

Scope is confined to src/app/view/folder_panes.rs (`folder_sidebars`), src/app/view/git_footer.rs, and src/ui/theme.rs (new or reused container style). No domain or menu logic changes.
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
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The git status row is now its own bordered, rounded card (theme::sidebar_card) stacked below the file nav's card with a gap between them (TASK-036.01), and the row no longer looks or behaves like a pressable button -- the pill/hover/pressed styling was removed and the content sits directly in the existing AnchorArea, which still opens the actions menu on click (TASK-036.02). Row content (branch, ahead/behind, changed dot, untracked count, staged/unstaged breakdown, chevron) and the menu itself were untouched. Verified visually under Xvfb across the three layout states: two-row breakdown, single-row clean, and hidden outside a repo (nav card alone fills the sidebar). cargo build, cargo test (684 passed), cargo clippy --all-targets -D warnings, and cargo fmt --check all clean. docs/MANUAL_TEST.md got a new V3-layout section. Both subtasks Done.
<!-- SECTION:FINAL_SUMMARY:END -->
