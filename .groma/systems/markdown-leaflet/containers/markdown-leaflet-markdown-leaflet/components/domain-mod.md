---
type: C4 Component
title: Domain
status: stable
groma:
  id: domain-mod
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/domain/mod.rs
description: Declares the pure document/folder/editing domain modules
---

Rules that run without an iced window: documents, folders, scanning, and recents. document and outline use iced::widget::markdown item types by decision. Pure module declarations; no logic of its own.
