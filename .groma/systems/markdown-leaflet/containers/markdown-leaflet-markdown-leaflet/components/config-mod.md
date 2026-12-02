---
type: C4 Component
title: Config
status: stable
groma:
  id: config-mod
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/config/mod.rs
    - scanner: rust
      file: src/config/palette.rs
      symbol: parse_color
description: Loads user settings and appearance overrides from TOML
---

Loads user settings, parses palette overrides to plain RGB, supplies ScanRules, and preserves TOML while saving appearance. It does not import iced or theme.
