---
type: C4 Component
title: Gutters
status: stable
groma:
  id: view-gutters
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/view/gutters.rs
description: Builds a side's floating gutter card
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/app/view/gutters.rs](../../../../../../src/app/view/gutters.rs) | [src/gutter/mod.rs](../../../../../../src/gutter/mod.rs) | Reads state to render the card | Rust fn call |
