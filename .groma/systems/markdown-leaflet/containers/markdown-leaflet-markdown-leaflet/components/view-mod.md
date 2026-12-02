---
type: C4 Component
title: Mod
status: stable
groma:
  id: view-mod
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/view/mod.rs
description: Translates current State into the top-level widget tree
---

Stacks the toolbar-plus-content block with each open gutter's floating card (iced::widget::Stack); the in-window menu row sits outside this stack, always visible.
