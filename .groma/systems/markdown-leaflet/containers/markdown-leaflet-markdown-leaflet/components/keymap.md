---
type: C4 Component
title: Keymap
status: stable
groma:
  id: keymap
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/domain/keymap.rs
description: 'The keybinding table: Command, Scope, Chord, Binding, resolve()'
---

The single source for dispatch, tooltip and menu-row chord hints, the Help dialog, and the README shortcut table: Command, Scope, Chord, Binding, defaults(), and resolve(scopes, chord).
