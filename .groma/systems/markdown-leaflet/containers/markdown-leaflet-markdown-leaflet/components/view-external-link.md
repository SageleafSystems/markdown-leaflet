---
type: C4 Component
title: External link
status: stable
groma:
  id: view-external-link
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/view/external_link.rs
      symbol: external_link_dialog
description: Renders the external-Markdown-link dialog
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/app/view/external_link.rs](../../../../../../src/app/view/external_link.rs) | [src/app/state.rs](../../../../../../src/app/state.rs) | Reads pending link to render dialog | Rust fn call |
