---
type: C4 Component
title: Keyboard
status: stable
groma:
  id: keyboard
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/update/keyboard.rs
description: Adapts iced key events into keymap::Chord and dispatches Command
---
