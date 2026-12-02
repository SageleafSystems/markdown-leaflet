---
type: C4 Component
title: Workspace
status: stable
groma:
  id: workspace
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/domain/workspace.rs
description: Opens a file or folder into a Workspace and restores selection
---

Opens a file or folder into a Workspace (scan, selection restore, failures) and keeps a visible selection across rescans. Runs on a blocking worker via State::request_open; the result returns as Message::WorkspaceOpened.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/domain/workspace.rs](../../../../../../src/domain/workspace.rs) | [src/domain/walk.rs](../../../../../../src/domain/walk.rs) | Scans Markdown paths | Rust fn call |
