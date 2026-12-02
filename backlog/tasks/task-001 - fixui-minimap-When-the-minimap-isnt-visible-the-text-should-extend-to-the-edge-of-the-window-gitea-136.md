---
id: TASK-001
title: >-
  fix(ui/minimap): When the minimap isn't visible, the text should extend to the
  edge of the window (gitea #136)
status: Done
assignee:
  - '@sean'
created_date: '2026-12-02T12:31:41Z'
updated_date: '2026-12-02T21:39:26Z'
labels: []
dependencies: []
type: bug
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#136.

Currently, the minimap disappear and leaves a gap.

![image](/attachments/f0b59545-aa75-4382-8ce3-5ca5cb469117)

![image](/attachments/682afbaa-8a82-44a5-8b97-9f7eaacfa8d0)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When the minimap is hidden, the rendered text extends to fill the freed space to the window edge
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Trace why reserve_right (text inset) and the minimap strip's own visibility (with_minimap) used different conditions. 2. Add State::minimap_visible() combining config.preview.minimap, geometry overflow, and non-empty blocks. 3. Use it for both the text's reserve_right and whether with_minimap draws the strip at all.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Root cause: reserve_right only checked config.preview.minimap (the setting), while with_minimap's own 'scrolls' check also required content_height > viewport_height and non-empty blocks. When the minimap had nothing to show, the text still reserved minimap::WIDTH, leaving a gap. Fixed by factoring both call sites onto one State::minimap_visible() predicate (src/app/view/folder_panes.rs). cargo test/clippy/fmt all clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Unified the condition that gates the minimap strip's own drawing with the one that reserves space for it in the text layout, so the two can no longer disagree. Verified: cargo test (563 passed), clippy and fmt clean.
<!-- SECTION:FINAL_SUMMARY:END -->
