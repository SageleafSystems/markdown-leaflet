---
id: TASK-033
title: 'feat(search): Add content search'
status: Done
assignee:
  - '@sean'
created_date: '2026-12-02T21:38:40Z'
updated_date: '2026-12-04T23:50:29Z'
labels: []
dependencies: []
priority: medium
type: enhancement
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Search within a document's text using the Search bar. There should be a toggle to search the contents or titles only. content searching may need a debounce and async loading.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A toggle in the search bar switches between searching file names/paths and searching file contents
- [x] #2 Content search runs off the UI thread, debounced after the last keystroke, and a slower stale scan never overwrites a newer query's results
- [x] #3 Switching back to title search immediately restores the existing fuzzy title-matching behavior, unchanged
- [x] #4 The toggle cycles through a third mode that searches both names and contents, matching files found by either
- [x] #5 Clicking the scope-toggle button does not blur the search field, and leaves (or puts) focus in it afterward
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add domain::folder::SearchScope (Titles/Content) and scan_content_matches(files, query), a pure substring content scan reusing domain::find.
2. Store search_scope + a generation-tagged content_matches cache on NavState (not Mode::Folder, to avoid touching ~25 Mode::Folder construction sites).
3. Add State::visible_matches(root, files, query) that dispatches on search_scope; title scope keeps calling matching_files unchanged, content scope reads the cache (empty, not everything, while a scan for the current query is in flight).
4. Add Message::SearchScopeToggled and Message::ContentSearchCompleted(generation, query, matches); wire a debounced Task::perform + spawn_blocking scan triggered on scope toggle and on SearchChanged while in Content scope.
5. Replace the matching_files call sites in navigation.rs/view/mod.rs/folder_panes.rs with State::visible_matches.
6. Add a toggle button + placeholder text to the search_bar widget.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented domain::folder::SearchScope + scan_content_matches (ASCII case-insensitive substring match via domain::find, reused from in-document find). Search scope and content-match cache live on NavState rather than Mode::Folder, avoiding changes to the ~25 call sites that construct Mode::Folder. Debounce is 250ms (CONTENT_SEARCH_DEBOUNCE, vs. the existing 160ms NAV_DEBOUNCE) via Task::perform + tokio::time::sleep + spawn_blocking, with a wrapping generation counter so a slow/stale scan can't clobber a newer query's results -- mirrors the existing NavCommit/load_generation pattern already in this file. Added a toggle button (file icon, highlighted when active) to the search bar, next to the existing clear button. Verified: cargo test (609 passing, incl. 4 new domain tests for scan_content_matches/SearchScope and 4 new State-level tests for the toggle message, stale-generation drop, and the in-flight 'no matches yet' cache behavior), cargo clippy --all-targets (clean), cargo fmt (clean). Did not drive the live GUI -- this is a native Iced desktop app with no screenshot-driver skill in this repo and no browser/electron harness to reuse; verified at the State::update level instead, consistent with this codebase's own test style for SearchChanged/SearchCleared in this same file.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a content-search mode to the folder search bar (task #33): a toggle button next to the field switches between the existing title/path fuzzy search and a new substring search over file contents, with its own debounced async scan (250ms, off the UI thread) so typing doesn't stall on disk I/O, and a generation counter so a slow scan from an earlier keystroke can't overwrite a newer query's results. No settings UI exists in this app for a separate toggle, so this is a single icon button on the search bar itself, matching how other per-session toggles (list/tree layout) already work. Verified via cargo test (609 passing), clippy, and fmt; not verified by hand in the running GUI -- native Iced desktop app, no screenshot-driver skill in this repo to reuse, verified at the State::update level instead (see implementation notes).

Follow-up (same session): added a third "Both" scope (titles OR contents, cycling Titles -> Content -> Both -> Titles) via SearchScope::toggled()/needs_content_scan() and a union match arm in State::visible_matches(). Fixed the scope-toggle button stealing focus from the search field on click -- SearchScopeToggled's handler now batches iced::widget::operation::focus(SEARCH_INPUT) alongside any content-scan task. cargo test (619 passing), clippy and fmt clean.
<!-- SECTION:FINAL_SUMMARY:END -->
