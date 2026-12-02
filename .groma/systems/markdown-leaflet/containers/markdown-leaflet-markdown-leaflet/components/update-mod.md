---
type: C4 Component
title: Mod
status: stable
groma:
  id: update-mod
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/update/mod.rs
      symbol: update
description: Routes Message variants to the per-area update handler modules
---

Routes each Message variant to one handler module per area (files, menu, navigation, keyboard, find, gutters, layout, selection, images, tasks, history, new item, notifications, context menu, edit, external link, focus, minimap).

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/app/update/mod.rs](../../../../../../src/app/update/mod.rs) | [src/app/state.rs](../../../../../../src/app/state.rs) | Applies transitions | Rust fn call |
