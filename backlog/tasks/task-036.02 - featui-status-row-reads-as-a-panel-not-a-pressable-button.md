---
id: TASK-036.02
title: 'feat(ui): status row reads as a panel, not a pressable button'
status: Done
assignee:
  - sean@gravener.net
created_date: '2026-12-06T12:33:02Z'
updated_date: '2026-12-06T12:42:35Z'
labels: []
dependencies:
  - TASK-036.01
parent_task_id: TASK-036
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split out of TASK-036: the visual-style half. Once TASK-036.01 gives the git row its own card container, `git_footer()` (src/app/view/git_footer.rs) still wraps its content in a `button` styled with `pill_button_style` (a pill shape, hover/pressed states) — that was the right affordance when the row sat inside the nav card and needed to read as clickable, but once it is its own bordered section it should look like a static panel (same as the nav card), not a pressable button. The chevron/row still opens the actions menu via the existing `AnchorArea`; only the visual affordance changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The status row's container no longer uses button/pill_button_style (background, hover, pressed states); it uses the same flat panel style as the file nav card
- [x] #2 The chevron/row still opens the actions menu via the existing AnchorArea with no regression
- [x] #3 No visual button affordance (pill shape, hover highlight, pressed state) remains anywhere on the row
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. In src/app/view/git_footer.rs, drop the button(content).style(pill_button_style) wrapper; pass content straight into AnchorArea (AnchorArea intercepts the press itself, independent of button).
2. Delete the now-unused pill_button_style function and the button import; drop Border if it becomes unused.
3. Build/test/clippy/fmt and visually re-check under Xvfb with --__ml-mock-git-status=mixed that no pill/hover/pressed affordance remains and the chevron still opens the menu.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Removed the button(content).style(pill_button_style) wrapper; content now goes straight into AnchorArea, which intercepts the press itself (independent of button). Deleted the now-dead pill_button_style function and the unused button/Border imports. Verified under Xvfb with --__ml-mock-git-status=mixed: the row now renders flat/edge-to-edge inside its sidebar_card, no pill shape or button background. AnchorArea's press handling is unchanged by this edit (only its content widget changed), and no code path that opens the git actions menu was touched. cargo build/test(684)/clippy -D warnings/fmt --check all clean. Added a V3-layout section to docs/MANUAL_TEST.md covering the card split and the loss of button affordance.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
git_footer() no longer wraps its content in a button styled with pill_button_style; the content goes directly into AnchorArea (which already intercepted the press itself, independent of any button). pill_button_style and the button/Border imports it needed were removed as dead code. Visually confirmed under Xvfb with --__ml-mock-git-status=mixed: the row now renders as a flat edge-to-edge panel inside its bordered card, matching the nav card's style, with no pill shape, hover highlight, or pressed look. AnchorArea's press/overlay mechanics were not touched -- only the widget passed as its content changed -- so the chevron/row still opens the actions menu with no regression. cargo build, cargo test (684 passed), cargo clippy --all-targets -D warnings, and cargo fmt --check are all clean. Added a V3-layout section to docs/MANUAL_TEST.md covering the two-card split and the button-affordance removal.
<!-- SECTION:FINAL_SUMMARY:END -->
