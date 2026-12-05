---
id: TASK-034
title: >-
  feat(filenav): remove unnecessary left padding and fix scrollbar edge clipping
  in file nav
status: Done
assignee:
  - sean@gravener.net
created_date: '2026-12-03T19:53:56Z'
updated_date: '2026-12-05T10:16:53Z'
labels: []
dependencies: []
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reported in gitea #137: in the file nav tree, a flat (folder-less) list of files still reserves the chevron alignment slot on the left, so rows do not span to the left edge. Separately, when the vertical scrollbar appears on the file nav, rows are drawn full-width underneath it, so the scrollbar overlaps the row's rounded right edge and the selection highlight looks clipped square instead of rounded.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A file list with no folders anywhere in the tree renders file rows with no reserved chevron slot, flush to the left edge
- [x] #2 A file list that does have folders at some depth still aligns file icons under folder icons as before
- [x] #3 When the file nav's vertical scrollbar is visible, row backgrounds (including the selection highlight) do not get clipped or squared off by the scrollbar; their right rounded corner stays visible
- [x] #4 Existing nav/scroll tests continue to pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. folder_tree_rows/folder_file_row: thread a has_folders bool (computed once from the root FolderNode.folders.is_empty() in file_list) so the chevron-alignment slot is only reserved when the tree actually contains folders.
2. file_list's main scrollable: reserve a right-side gutter in the row content equal to a narrow scrollbar's width+margin, and configure that scrollable's vertical Scrollbar to fit within that gutter, so the scrollbar paints in the reserved strip instead of over the row's rounded right edge.
3. cargo test for existing nav_scroll/folder tests; manually sanity check layout logic.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Threaded has_folders (from root FolderNode.folders.is_empty()) through folder_tree_rows/folder_file_row; chevron-alignment slot now only reserved when the tree actually has folders. Added spacing::list::SCROLL_GUTTER/SCROLLBAR_WIDTH/SCROLLBAR_MARGIN; file_list's scrollable now right-pads its content by SCROLL_GUTTER and sizes its vertical Scrollbar to fit inside that gutter, so it no longer paints over a row's rounded right edge. cargo fmt, clippy -D warnings, and cargo test (600 passed) all clean. Could not visually confirm under a real display in this environment (headless Xvfb + wgpu didn't render); AC3 needs a manual check on a real desktop session.

User confirmed scrollbar gutter fix verified on real desktop session; AC3 visually confirmed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Chevron slot only reserved when the tree has folders; scrollbar now paints inside a reserved gutter instead of over the row's rounded right edge, fixing the clipped-square selection highlight. All 4 ACs verified (AC3 confirmed by user on a real desktop session). cargo fmt/clippy/test clean (621 tests).
<!-- SECTION:FINAL_SUMMARY:END -->
