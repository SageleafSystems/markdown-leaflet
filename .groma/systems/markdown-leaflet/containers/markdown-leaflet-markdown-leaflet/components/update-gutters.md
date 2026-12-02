---
type: C4 Component
title: Gutters
status: stable
groma:
  id: update-gutters
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/update/gutters.rs
description: Opens/closes gutters and starts slide animations
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/app/update/gutters.rs](../../../../../../src/app/update/gutters.rs) | [src/gutter/mod.rs](../../../../../../src/gutter/mod.rs) | Updates visibility and drag state | Rust fn call |
