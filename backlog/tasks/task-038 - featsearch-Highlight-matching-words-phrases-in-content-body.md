---
id: TASK-038
title: 'feat(search): Highlight matching words/phrases in content body'
status: Done
assignee:
  - '@sean'
created_date: '2026-12-06T13:16:16Z'
updated_date: '2026-12-06T15:00:34Z'
labels: []
dependencies: []
priority: medium
type: enhancement
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Currently, the results return correctly but don't highlight the matches within the file contents. We want to show the matches with a well designed highlighter effect on the text
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Opening a file from a content-search result (scope Content or Both) highlights every occurrence of the search query in its rendered body, in both Preview and Source view
- [x] #2 A file not matched by the content scan, or one opened while the Find bar is open, shows no content-search highlight (the Find bar's own highlight still works unchanged)
- [x] #3 Highlighting a content-search match does not regress the in-document Find bar, selection, or any existing preview/source rendering behavior (verified by the existing and new automated test suite)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add State::content_highlight(path, query): the substring to highlight in a document's body when the in-document Find bar isn't open, the folder search bar's scope is Content/Both, and the open document is one the content scan matched for that exact query (empty otherwise, including a stale content_query while a newer scan is in flight).
2. Thread a new highlight: &str through app::view::document::render_markdown and ui::source_view::render_source, folded into the existing find param as a (find, highlight) tuple on render_markdown to stay under clippy::too_many_arguments; used as the highlighted query whenever find.visible is false.
3. Wire folder_panes.rs's folder_detail to compute content_highlight once per render and pass it into both the Preview and Source render calls.
4. Add State-level tests for content_highlight's cases: matched file, unmatched file, stale content_query, Find-bar-visible precedence, and title-only scope.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added State::content_highlight(path, query) which, when the in-document Find bar is closed, the folder search bar's scope is Content/Both, and the open document was one the completed content scan matched for the exact current query, returns that query as the substring to highlight -- otherwise empty (stale content_query, title-only scope, unmatched file, or Find bar open). Threaded a new 'highlight: &str' parameter through app::view::document::render_markdown (folded into the existing find param as a (find, highlight) tuple to stay at 7 args under clippy::too_many_arguments) and ui::source_view::render_source, used as the highlighted query in place of find.query whenever find.visible is false -- reusing the existing syntax::slice/FindViewer highlight machinery rather than adding a second one. folder_panes.rs's folder_detail computes content_highlight once per render and passes it to both the Preview and Source render calls. Added 5 State-level tests covering: matched file, unmatched file, stale content_query (scan for a later keystroke still in flight), Find-bar-visible precedence, and title-only scope. Verified: cargo test (626 passing, up from 621), cargo clippy --all-targets (clean), cargo fmt --check (clean). Did not drive the live GUI -- same constraint noted on TASK-033 (native Iced desktop app, no screenshot-driver skill in this repo); verified at the State/render-function level instead.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Content-search results now highlight their matches once a file is opened: previously scan_content_matches only decided which files were listed, so opening a matched file showed no indication of where the query occurred in its body. Added State::content_highlight to compute what to highlight from the folder search bar's own query and the completed content-scan cache, and wired it into both render_markdown (Preview) and render_source (Source view) as a fallback used whenever the in-document Find bar itself isn't open -- so it reuses the same highlight rendering (ui::syntax::slice / FindViewer) the Find bar already uses, rather than building a second highlighter. No change to the Find bar's own behavior, to scan_content_matches, or to the nav list. Verified with cargo test (626 passing), clippy (clean), fmt (clean); not driven through the live GUI (no screenshot/driver harness in this repo, consistent with TASK-033).
<!-- SECTION:FINAL_SUMMARY:END -->
