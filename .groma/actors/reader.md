---
type: C4 Actor
title: Reader
status: stable
groma:
  id: reader
---

A person browsing and reading local Markdown files in a folder: opening files, navigating the tree, searching, and optionally editing.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [Reader](reader.md "reader") | [src/app/subscription.rs](../../src/app/subscription.rs) | Clicks, types, resizes | iced input events |
| [Reader](reader.md "reader") | [src/app/update/gutters.rs](../../src/app/update/gutters.rs) | Drags or toggles a gutter | iced pointer events |
| [Reader](reader.md "reader") | [src/app/update/external_link.rs](../../src/app/update/external_link.rs) | Clicks an external link | iced pointer events |
