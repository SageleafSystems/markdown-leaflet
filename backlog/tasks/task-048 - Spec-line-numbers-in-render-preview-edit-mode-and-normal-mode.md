---
id: TASK-048
title: 'Spec: line numbers in render preview (edit mode and normal mode)'
status: Done
assignee:
  - sean@gravener.net
created_date: '2026-12-12T07:58:53Z'
updated_date: '2026-12-12T08:23:53Z'
labels: []
dependencies: []
ordinal: 55000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Users reading or editing markdown in the leaflet often want to reference specific lines (e.g. when discussing a doc, reporting an issue, or navigating a long file), but the render preview currently gives no line anchor. We want to spec out adding an option to show line numbers in the render preview, available both in edit mode and normal (view-only) mode, before building it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Spec document captures whether line numbers map to source markdown lines or rendered output lines, and how that mapping behaves across block elements (lists, code blocks, tables, headings)
- [x] #2 Spec document covers the toggle: where it lives in the UI, whether it is a global preference or per-document, and its default state
- [x] #3 Spec document covers behavior parity and differences between edit mode and normal mode
- [x] #4 Spec document addresses interaction with existing preview features (e.g. print/PDF export, scrolling/sync-scroll if present)
- [x] #5 Spec document lists open questions or decisions needed before implementation begins
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Researched current rendering: `app::view::document::render_markdown` (Preview), `ui::source_view::render_source` (Source — already has per-line numbers for Markdown, hidden for plain text, issue #79), and `app::view::folder_panes::source_editor` (Edit mode, iced `text_editor` widget with no built-in gutter).
2. Write a specification doc covering: line-number scope (source line vs. rendered-block line), mapping across block types in the rendered Preview, the Edit-mode gutter feasibility against iced 0.14's `text_editor` API, the toggle (setting location, default, persistence pattern mirrored from `PreviewConfig::minimap`), and open questions.
3. Link the spec doc to this task via --doc, same pattern as doc-1/TASK-023.
4. Leave scope/approach open questions flagged for user review before any implementation task is created.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spec written as doc-003, linked via --doc. Key findings from reading the current rendering code: Source view (ui::source_view) already has always-on line numbers for Markdown files (issue #79) — not in scope to change. Preview (render_markdown) has no per-line concept, only blocks; recommend numbering by each block's starting source line, not every wrapped visual line or every list/table sub-row (the latter needs markdown::Item internals iced doesn't expose, same wall TASK-023 hit for tables). Edit mode's text_editor has no public gutter hook in iced 0.14 and would drift on soft-wrapped lines; recommend deferring Edit-mode numbering to a follow-up pending user review.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Converted this task into a specification instead of an implementation: doc-003 covers the numbering unit (block-start source line, not every wrapped line), the toggle (new PreviewConfig::line_numbers, default off, global, mirroring the existing minimap toggle's save/update/TOML pattern), Edit-mode vs. normal-mode parity (Edit mode's text_editor has no built-in gutter hook in iced 0.14 and risks drifting out of alignment on soft-wrapped lines — recommends deferring it to a follow-up), interaction with print/minimap/find/zoom, and four open questions flagged for user review (Edit-mode scope, numbering granularity, one toggle vs. two, toggle placement) before any implementation task is created.
<!-- SECTION:FINAL_SUMMARY:END -->
