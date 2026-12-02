---
type: C4 Component
title: Document
status: stable
groma:
  id: view-document
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/view/document.rs
description: Renders the open document's preview
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/app/view/document.rs](../../../../../../src/app/view/document.rs) | [src/ui/images.rs](../../../../../../src/ui/images.rs) | Reads image load state | Rust fn call |
