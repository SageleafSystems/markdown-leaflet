---
type: C4 Component
title: Mod
status: stable
groma:
  id: gutter-mod
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/gutter/mod.rs
description: 'GutterState: visibility, active side, tabs, widths, drag, cue fades'
---

GutterState holds the user's visibility and active-side intent, each gutter's tab, widths, drag, cue fades, and card slides. Shared verbatim between Mode::Folder and Mode::Welcome.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/gutter/mod.rs](../../../../../../src/gutter/mod.rs) | [src/gutter/resize.rs](../../../../../../src/gutter/resize.rs) | Computes width and snap anchor | Rust fn call |
