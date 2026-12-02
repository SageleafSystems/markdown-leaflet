---
type: C4 Component
title: Opener
status: stable
groma:
  id: opener
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/platform/opener.rs
description: Trait for opening links, editors, and the system Trash
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/platform/opener.rs](../../../../../../src/platform/opener.rs) | [Operating system](../../../../../externals/operating-system.md "operating-system") | Opens links, editors, trash | OS APIs |
