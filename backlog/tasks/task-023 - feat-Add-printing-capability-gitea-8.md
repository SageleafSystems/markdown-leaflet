---
id: TASK-023
title: 'feat: Add printing capability (gitea #8)'
status: In Progress
assignee: []
created_date: '2026-12-02T12:31:58Z'
updated_date: '2026-12-08T12:54:15Z'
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
- [ ] #1 File > Print… (Ctrl+P) is available for the currently open document, disabled when nothing is open
- [ ] #2 Printing renders the document body only (no toolbar, gutters, or menu chrome) to a PDF via printpdf, from the existing parsed Markdown AST
- [ ] #3 Printed output uses a fixed light palette regardless of the active on-screen theme
- [ ] #4 The generated PDF is handed to the OS via the opener crate so the OS print dialog/printer picker handles the rest
- [ ] #5 Images are scaled to fit the printed page width, and code blocks render in a styled monospace box
- [ ] #6 PDF-generation or opener failure surfaces an ErrorNotice instead of failing silently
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
<!-- SECTION:NOTES:END -->
