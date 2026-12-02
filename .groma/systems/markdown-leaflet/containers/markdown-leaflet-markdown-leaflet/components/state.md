---
type: C4 Component
title: State
status: stable
groma:
  id: state
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/state.rs
description: Owns State (NavState, MenuState, FindState) and input scopes
---

Owns State (with NavState, MenuState, FindState) and State::input_scopes. State::update is the decision point for user actions and timer messages; State::view translates current state into widgets and should not own navigation rules.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/app/state.rs](../../../../../../src/app/state.rs) | [src/domain/workspace.rs](../../../../../../src/domain/workspace.rs) | Opens folder or file | Rust fn call |
| [src/app/state.rs](../../../../../../src/app/state.rs) | [src/app/view/mod.rs](../../../../../../src/app/view/mod.rs) | Renders current state | Rust fn call |
| [src/app/state.rs](../../../../../../src/app/state.rs) | [src/platform/dialogs.rs](../../../../../../src/platform/dialogs.rs) | Opens file picker | rfd dialog |
| [src/app/state.rs](../../../../../../src/app/state.rs) | [src/app/update/images.rs](../../../../../../src/app/update/images.rs) | Loads images after open | Rust fn call |
