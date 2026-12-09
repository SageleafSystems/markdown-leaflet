---
id: TASK-023
title: 'feat: Add printing capability (gitea #8)'
status: Done
assignee: []
created_date: '2026-12-02T12:31:58Z'
updated_date: '2026-12-08T13:17:40Z'
labels:
  - Priority/Medium
dependencies: []
documentation:
  - doc-1
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#8.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 File > Print… (Ctrl+Shift+P; Ctrl+P was already Focus Folder Search) is available for the currently open document, hidden when nothing is open
- [x] #2 Printing renders the document body only (no toolbar, gutters, or menu chrome) to a PDF via printpdf, from the existing parsed Markdown AST
- [x] #3 Printed output uses a fixed light palette regardless of the active on-screen theme
- [x] #4 The generated PDF is handed to the OS via the opener crate so the OS print dialog/printer picker handles the rest
- [x] #5 Images are scaled to fit the printed page width, and code blocks render in a styled monospace box
- [x] #6 PDF-generation or opener failure surfaces an ErrorNotice instead of failing silently
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Get spec (doc-1) approved: export-to-PDF + OS-handoff approach, document-body-only scope, fixed light palette.
2. Add Command::Print to keymap (Ctrl+P) and MenuAction::Print; wire File menu row (disabled when Mode::Empty).
3. Add src/app/update/print.rs: render current document's parsed Markdown to a print-styled PDF in the OS temp dir (printpdf, walking the existing AST) and hand the path to opener, mirroring external_link.rs's open-externally pattern.
4. Add print-specific styling pass: fixed light background/text, no app chrome, page-width-wrapped body, scaled images, styled code blocks.
5. ErrorNotice path when PDF generation or opener invocation fails.
6. Tests: unit test PDF bytes are produced for a small doc (seams-based, not literal PDF byte comparison); menu/keymap wiring test; disabled-when-empty check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scope locked per doc-1 / decision-1: export-to-PDF (printpdf) + OS handoff, document-body-only, fixed light palette, single-document only. User approved printpdf over the headless-browser alternative on 2026-12-08.

Implemented: domain/print.rs (pure PDF layout: walks the preview's own markdown::Item tree with printpdf 0.13 at minimal features (images,png,jpeg,include_base_fonts — no html/text_layout, which pull azul-layout; verified with cargo tree this stays off a full CSS layout engine, matching decision-1's dependency-footprint rationale). Word-wrap measures standard-14 font metrics directly (BuiltinFont::get_parsed_font), not printpdf's text_layout/shape_line APIs, since those require the azul feature. app/update/print.rs does the I/O: resolves each image's bytes via the existing ImageStore (local images only — a remote image not yet fetched falls back to alt text, same as the preview's own placeholder; v1 limitation), writes the PDF to the OS temp dir, hands it to State::opener (open_link), same seam external_link.rs uses. Chord is Ctrl+Shift+P, not Ctrl+P as doc-1 sketched: Ctrl+P was already bound to Focus Folder Search (caught by the existing no-chord-bound-twice test). Tables are flattened to their header row only (markdown::Row's cells are private outside iced_widget) — a documented v1 gap, not a regression.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added File > Print… (Ctrl+Shift+P, hidden with nothing open): exports the current document to a temporary PDF and hands it to the OS via the existing opener seam, per decision-1. domain/print.rs lays out the preview's own markdown::Item tree — headings, paragraphs, code blocks (grey background box), lists, images (scaled to the content width, local images only), rules, and a flattened table header row — on US Letter pages with word-wrap measured from the standard-14 fonts' own metrics, with printpdf built at minimal features so no CSS layout engine (azul) is pulled in. app/update/print.rs resolves image bytes via ImageStore and writes/opens the PDF, surfacing an ErrorNotice on failure instead of failing silently.

Verified with cargo test (708/708 passing, including 4 new domain::print tests for PDF-bytes-produced, multi-page pagination, missing-image fallback, and wrap correctness, plus 3 new app::update::print tests for the opener hand-off, the no-document no-op, and the opener-failure error path) and cargo clippy --all-targets -- -D warnings (clean) and cargo fmt --check. cargo deny check also passes with the new printpdf dependency tree. No GUI smoke test was possible in this headless environment, so the File menu row and native macOS menu item were verified by reading the wiring, not by clicking them.

Follow-ups intentionally left out of v1 (per doc-1): full table rendering (markdown::Row's cells are private outside iced_widget, so only the header row prints), remote images not yet fetched (fall back to alt text), headers/footers/page numbers, and an in-app print preview.
<!-- SECTION:FINAL_SUMMARY:END -->
