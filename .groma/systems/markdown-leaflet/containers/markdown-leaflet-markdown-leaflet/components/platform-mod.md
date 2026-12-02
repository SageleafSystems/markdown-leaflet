---
type: C4 Component
title: Platform
status: stable
groma:
  id: platform-mod
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/platform/mod.rs
description: Declares the OS-integration modules
---

Operating-system integration: dialogs, opening links, the native menu bar. Pure module declarations (native_menu and macos_open are macOS-only); no logic of its own.
