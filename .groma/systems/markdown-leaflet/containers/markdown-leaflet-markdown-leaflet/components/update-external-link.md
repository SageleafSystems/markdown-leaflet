---
type: C4 Component
title: External link
status: stable
groma:
  id: update-external-link
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/update/external_link.rs
description: Handles the external-Markdown-link dialog decision
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/app/update/external_link.rs](../../../../../../src/app/update/external_link.rs) | [src/domain/links.rs](../../../../../../src/domain/links.rs) | Classifies the link target | Rust fn call |
| [src/app/update/external_link.rs](../../../../../../src/app/update/external_link.rs) | [src/app/state.rs](../../../../../../src/app/state.rs) | Opens the external-link dialog | Rust fn call |
