---
type: C4 Component
title: Layout
status: stable
groma:
  id: layout-mod
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/layout/mod.rs
description: Declares the pure responsive layout rule modules
---

Where panels sit at a given window width. Pure rules with no iced dependency: plan() turns a Viewport and the user's PanelIntent into a LayoutPlan that the toolbar, menus, and panes all render from. Pure module declarations and re-exports; no logic of its own.
