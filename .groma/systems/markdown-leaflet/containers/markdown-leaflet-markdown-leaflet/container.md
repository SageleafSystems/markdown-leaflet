---
type: C4 Container
title: markdown_leaflet
status: stable
groma:
  id: markdown-leaflet-markdown-leaflet
  parent: markdown-leaflet
  technology: Rust, iced
description: The iced desktop application
---

The single application binary. Its main boundary is between filesystem/document rules (domain/, config/, layout/) and the iced UI event loop (app/, ui/, gutter/). main.rs starts the app; app/ owns State, the Message enum, and the update/view split; domain/ holds pure document, folder, and editing logic; platform/, process/, and logging/ handle OS integration, the detached-launcher lifecycle, and tracing.
