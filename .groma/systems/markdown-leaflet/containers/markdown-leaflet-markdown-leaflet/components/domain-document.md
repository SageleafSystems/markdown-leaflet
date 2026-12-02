---
type: C4 Component
title: Document
status: stable
groma:
  id: domain-document
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/domain/document.rs
description: Reads a Markdown file, builds its outline, reloads on change
---

Reads a Markdown file, splits off a leading frontmatter block before parsing render items, builds its outline, reloads after a disk change, and formats inspector values. Document::open only parses text; images are resolved separately.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/domain/document.rs](../../../../../../src/domain/document.rs) | [src/domain/frontmatter.rs](../../../../../../src/domain/frontmatter.rs) | Splits frontmatter | Rust fn call |
| [src/domain/document.rs](../../../../../../src/domain/document.rs) | [src/domain/outline.rs](../../../../../../src/domain/outline.rs) | Builds outline | Rust fn call |
