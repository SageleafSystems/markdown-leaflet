---
id: doc-001
title: Print feature spec (TASK-023)
type: specification
created_date: '2026-12-08T12:52:28Z'
updated_date: '2026-12-08T12:52:37Z'
---
# Printing — prototype spec (TASK-023)

## Scope decision

Markdown Leaflet is an Iced desktop app with no native print dialog available
through the framework. Rather than build a print-layout engine, v1 prints by
**exporting the current document to a temporary PDF and handing it to the OS**,
the same "open externally" pattern already used for linked files
(`src/app/update/external_link.rs`). The OS's own PDF viewer supplies the real
print dialog, page setup, and printer selection — all for free, on both Linux
and macOS, and consistent with "the app reads local Markdown files and opens
links through the OS" from the README's Project status.

**In scope**
- `File > Print…` (and `Ctrl+P`) on the currently open document.
- Renders the document body only: no app chrome, gutters, toolbar, or menu.
- Fixed light "paper" palette regardless of active theme (Slate/Nightfall/etc.
  stay on-screen only) — printed output should look like a printed page, not a
  screenshot of dark mode.
- Export happens from the already-rendered Markdown AST, not from scraping the
  live Iced widget tree.
- One file at a time. No batch/folder printing, no page-range picker, no print
  preview pane inside the app.

**Out of scope (follow-up tasks if wanted)**
- Headers/footers, page numbers, a "Save as PDF…" distinct from printing.
- Per-print paper size / margin controls inside the app (the OS dialog already
  has these).
- Printing the file tree or outline panel.
- Windows (README: "Windows has not been verified").

## Menu placement

```
┌ File ──────────────────┐
│ Open File…        Ctrl+O│
│ Open Folder…            │
│ Open Recent          › │
│ Close Current           │
├──────────────────────────┤
│ Print…            Ctrl+P│   <- new
├──────────────────────────┤
│ Clear Image Cache        │
├──────────────────────────┤
│ Quit               Ctrl+Q│
└──────────────────────────┘
```

Disabled (greyed, no message) when `Mode::Empty` — nothing open to print.
Follows the existing `menu_row` pattern (`src/app/view/menu.rs`), gets a
`Command::Print` keymap entry alongside `Command::OpenFile` etc., and a
`MenuAction::Print` dispatched the same way `MenuAction::OpenFile` is.

## Flow

```
 User: File > Print…  (or Ctrl+P)
        │
        ▼
 ┌─────────────────────────┐
 │ render current doc to    │
 │ a print-styled HTML/PDF  │   <- new: src/app/update/print.rs
 │ in the OS temp dir        │
 └─────────────────────────┘
        │
        ▼
 ┌─────────────────────────┐        success        ┌──────────────┐
 │ hand the .pdf path to    │ ─────────────────────▶│ OS print flow │
 │ `opener` (already a dep) │                        │ (OS handles  │
 └─────────────────────────┘                        │ it from here)│
        │ failure                                    └──────────────┘
        ▼
 ┌─────────────────────────┐
 │ ErrorNotice: "Couldn't   │
 │ prepare this document    │
 │ for printing."           │
 └─────────────────────────┘
```

No new dialog, no spinner for the common case — generating a single-document
PDF from the existing render pipeline should be fast enough to do synchronously
on the update thread. If profiling says otherwise, move it onto the existing
`iced::Task` async path used for file loads.

## What the printed page looks like

```
┌──────────────────────────────── 8.5in ────────────────────────────────┐
│                                                                          │
│   # Document Title                                                      │
│   ════════════════                                                      │
│                                                                          │
│   Body text wraps to the page width, using a fixed light background    │
│   and dark text — independent of Slate/Nightfall/Harbor/Linen/Paper.   │
│                                                                          │
│   - list item                                                           │
│   - list item                                                           │
│                                                                          │
│   ```                                                                   │
│   code block, monospace, light background box                          │
│   ```                                                                   │
│                                                                          │
│   [ image ]   (scaled to fit the text column, same as on-screen)        │
│                                                                          │
│                                                                          │
└──────────────────────────────────────────────────────────────────────┘
```

No app-chrome elements appear:

```
BEFORE (screen)                      AFTER (print)
┌───┬──────────────┬───┐             ┌─────────────────┐
│ F │              │ O │             │                 │
│ i │   document   │ u │             │    document     │
│ l │              │ t │    ──▶      │    body only    │
│ e │              │ l │             │                 │
│ s │              │ i │             │                 │
└───┴──────────────┴───┘             └─────────────────┘
 gutter    body    gutter
```

## Open question for review

Rendering engine for the PDF: the app already pulls in Iced's `markdown`
feature for on-screen rendering, but Iced doesn't do PDF output. The two
realistic options are (a) a small PDF-generation crate (e.g. `printpdf`) driven
by walking the same parsed Markdown AST used for the preview, or (b) rendering
an HTML version of the document and shelling out to a locally available
renderer (e.g. headless Chromium) to print it to PDF. (a) keeps the dependency
footprint and security surface smaller and matches `deny.toml`'s likely spirit;
(b) reuses more of the existing styling but adds a heavier, environment-
dependent runtime dependency. Recommend (a) for v1 unless there's a reason to
expect most target machines already have a headless browser installed.
