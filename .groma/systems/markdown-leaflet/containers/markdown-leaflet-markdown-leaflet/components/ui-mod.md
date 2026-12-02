---
type: C4 Component
title: UI
status: stable
groma:
  id: ui-mod
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/ui/mod.rs
description: Declares the rendering-helper modules with no application state
---

Rendering helpers that know nothing about application state: palettes, icons, and widgets. Pure module declarations; no logic of its own.
