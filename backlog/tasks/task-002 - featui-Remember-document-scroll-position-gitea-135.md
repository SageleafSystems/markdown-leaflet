---
id: TASK-002
title: 'feat(ui): Remember document scroll position (gitea #135)'
status: Done
assignee:
  - '@sean'
created_date: '2026-12-02T12:31:42Z'
updated_date: '2026-12-02T21:39:26Z'
labels: []
dependencies: []
type: feature
ordinal: 500
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#135.

- when i activate another document, then return to a previously opened one at a scroll position that's not at the top, restore the scroll position
- also, we need a way to scroll the document one line at at time with arrow keys. Currently, pg+up/down work but we also need line by line scrolling keybinds. Please make recommendations here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Switching away from a document and back restores its previous scroll position
- [x] #2 Arrow keys scroll the document one line at a time
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Find where scroll position is tracked across document switches (domain::history). 2. Fix History::visit to jump to an existing entry for a revisited path instead of pushing a duplicate at scroll 0. 3. Add Command::ScrollLineUp/ScrollLineDown bound to Ctrl/Cmd+Up/Down, wired to a new LineScroll widget operation (mirrors PageScroll).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scroll restore: History::visit discarded the original entry and its stored scroll whenever the reader returned to an earlier document via a plain nav click (only Back/Forward reused entries). Now visit() jumps to an existing entry for the same path instead of truncating/duplicating; added revisiting_an_earlier_document_restores_its_scroll test. Line scrolling: added Command::ScrollLineUp/Down (Ctrl/Cmd+ArrowUp/Down, since plain arrows already drive NavUp/NavDown) and ui::locate_heading::LineScroll (24px step), documented in docs/USAGE.md and the Shortcuts dialog list. cargo test/clippy/fmt all clean (563 tests).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Scroll position: History::visit now jumps to an existing entry for a revisited document instead of discarding it, so switching away and back restores the previous scroll (new test: revisiting_an_earlier_document_restores_its_scroll). Line scrolling: Ctrl/Cmd+ArrowUp/Down now scroll the preview one line without moving the nav cursor (which plain arrows still do), via a new LineScroll operation mirroring the existing PageScroll. Documented in USAGE.md and the Shortcuts dialog. Verified: cargo test (563 passed), clippy and fmt clean.
<!-- SECTION:FINAL_SUMMARY:END -->
