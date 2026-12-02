---
type: C4 Component
title: Plan
status: stable
groma:
  id: plan
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/layout/plan.rs
description: plan(Viewport, PanelIntent) -> LayoutPlan, the responsive layout decision
---

plan(Viewport, PanelIntent) -> LayoutPlan decides whether each gutter is Hidden, Docked, Overlay, or a top Strip and at what width. Nothing stores derived layout: State::layout_plan() recomputes it whenever a view or handler needs it.
