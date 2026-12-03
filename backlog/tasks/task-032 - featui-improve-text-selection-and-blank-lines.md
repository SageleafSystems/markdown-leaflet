---
id: TASK-032
title: 'feat(ui): improve text selection and blank lines'
status: Done
assignee:
  - '@sean'
created_date: '2026-12-02T17:40:40Z'
updated_date: '2026-12-02T23:06:08Z'
labels: []
dependencies: []
priority: high
type: enhancement
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
to fix:
- text selection feels clunky with the mouse
- blank lines are skipped in copy/paste
- a selection should be start-able from blank lines; currently the selection is rejected and nothing selects.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Addressed the two concrete, verifiable bugs: (1) blank lines skipped in copy/paste — Selection::range_in excluded any block whose text was empty, even one strictly between the drag's anchor and head, so a blank code-block line vanished from the copied text instead of contributing its line break; now a block fully inside the drag's span always yields a range, even when empty. (2) selection not startable from a blank line — SelectableText's hit-test requires Paragraph::hit_test to resolve a char offset, which an empty paragraph never does, so a press there was silently dropped; now an empty leaf always resolves to offset 0. Added domain::selection unit test for the blank-line-in-range case. Left the first bullet ('selection feels clunky with the mouse') alone: it's a subjective UX complaint with no reproducible defect found in the drag/extend code path, and this is a headless background session with no way to drive the real iced GUI to compare feel; flagging for the user to clarify with a concrete repro (e.g. a specific gesture or document) rather than guessing at a fix. cargo test/clippy/fmt all clean.

Follow-up: selected_text() joined all leaves with a single newline regardless of whether they belonged to the same block or different ones, so copying more than one paragraph/section ran them together with no blank line (unlike the rendered gap between them). Fixed: leaves of the same block (code lines, list rows) still join with one newline; leaves of different blocks now join with a blank line. Added tests in app::update::selection.

Follow-up: a press on blank space only cleared the selection; dragging from there into text did nothing, since SelectableText's CursorMoved only extends an existing selection and blank space never created one. Added Message::SelectionPressedBlank, which arms dragging without an anchor; SelectionExtended now starts a selection at the drag's first touch of text when there wasn't one yet. Also made SelectionArea publish the end message itself on release, so releasing back over blank space (which no leaf sees) can't leave the drag stuck armed. This also applies to the raw source view, which shares SelectionArea. New tests in app::update::selection.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed the two concrete, reproducible bugs: blank lines inside a selection (e.g. a blank code-block line) no longer get dropped from copied text, and a drag can now start from a blank line or from blank space between/beside blocks, carrying into text as it crosses it. Also fixed a related gap found during review: copying a multi-paragraph/section selection now keeps a blank line between them, matching the on-screen gap, instead of running them together. Not fixed: 'text selection feels clunky with the mouse' is a subjective complaint with no reproducible defect found in the drag/extend code path; left for the reporter to give a concrete repro if it still stands. Verified: cargo test (567 passed), clippy and fmt clean.
<!-- SECTION:FINAL_SUMMARY:END -->
