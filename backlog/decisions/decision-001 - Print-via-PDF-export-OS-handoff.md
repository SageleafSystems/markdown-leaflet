---
id: decision-001
title: Print via PDF export + OS handoff
date: '2026-12-08T12:53:58Z'
status: proposed
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
TASK-023 asks for printing. Iced has no native print dialog. Two options for producing the printable page: (a) generate a PDF directly from the parsed Markdown AST with a small crate (printpdf), or (b) render HTML and shell out to a headless browser to print to PDF. (a) keeps the dependency and security surface small; (b) reuses more on-screen styling but adds a heavier, environment-dependent runtime dependency (a locally available headless browser).
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Use printpdf: render the current document's existing parsed Markdown AST into a print-styled PDF written to the OS temp dir, then hand the path to the opener crate (already a dependency, same pattern as external_link.rs) so the OS's own viewer/print dialog takes over.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
No in-app print preview or page-range picker for v1 (the OS dialog provides printer selection). Print styling (fixed light palette, body-only, page-width wrap) must be implemented as a second, print-specific rendering pass over the AST, separate from the on-screen Iced widget rendering, since printpdf cannot reuse Iced's layout engine.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Render HTML and shell out to a headless browser (e.g. headless Chromium) to produce the PDF — rejected for v1: adds an environment-dependent external dependency and a larger security surface for a feature that doesn't need pixel-identical reuse of on-screen styling.
<!-- SECTION:ALTERNATIVES:END -->

