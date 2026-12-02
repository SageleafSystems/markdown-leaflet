---
type: C4 Component
title: Images
status: stable
groma:
  id: update-images
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/update/images.rs
description: Resolves and loads image URLs for the open document
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/app/update/images.rs](../../../../../../src/app/update/images.rs) | [src/domain/images.rs](../../../../../../src/domain/images.rs) | Resolves image URL | Rust fn call |
| [src/app/update/images.rs](../../../../../../src/app/update/images.rs) | [src/ui/images.rs](../../../../../../src/ui/images.rs) | Stores decoded image | Rust fn call |
