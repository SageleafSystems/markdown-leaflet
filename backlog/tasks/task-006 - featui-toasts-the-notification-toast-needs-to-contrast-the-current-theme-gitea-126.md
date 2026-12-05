---
id: TASK-006
title: >-
  feat(ui:toasts): the notification toast needs to contrast the current theme
  (gitea #126)
status: Done
assignee:
  - sean@gravener.net
created_date: '2026-12-02T12:31:45Z'
updated_date: '2026-12-05T10:16:53Z'
labels: []
dependencies: []
type: enhancement
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#126.

- current the toast blends in with the background; it should stand out a little. 
- the toast design needs an iteration and design love and maturity
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Notification toast is visually distinct from the background in every theme
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Anchor toast_background to c.surface (the preview pane behind it) with a fixed, larger step (lighten 0.14 dark / darken 0.09 light) instead of a subtle surface_alt-relative tweak.
2. Strengthen toast_ring's accent mix (0.4 -> 0.55) and deepen its shadow slightly, so the accent-colored edge reads more clearly in every theme.
3. Add theme::toast_contrast_tests asserting the fill is perceptibly distinct from surface, and the ring leans toward accent more than a plain border, across all 5 built-in appearances — an automatable proxy for AC1 since this environment can't render the GPU UI to screenshot it.
4. cargo fmt, clippy -D warnings, cargo test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
toast_background now steps off surface (what the preview pane is actually painted with) by a larger, fixed amount, and toast_ring's accent mix increased from 0.4 to 0.55 with a slightly deeper shadow. Added 2 unit tests across all 5 appearances verifying the fill stands out from surface and the ring leans toward accent. cargo fmt/clippy(-D warnings)/test all pass (602 tests).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Toast background/ring strengthened against surface + accent across all 5 appearances, with unit tests. Already merged to main (8289235). cargo fmt/clippy/test clean.
<!-- SECTION:FINAL_SUMMARY:END -->
