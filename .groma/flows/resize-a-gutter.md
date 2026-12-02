---
type: Groma Flow
title: Resize a gutter
groma:
  id: resize-a-gutter
---

The reader drags or toggles a gutter; the gutter update handler updates GutterState, which computes the resize anchor; the gutter view reads that state back to render the card at its new width.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Reader](../actors/reader.md "reader") | [Gutters](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/update-gutters.md "update-gutters") | Drag or toggle a gutter |
| [Gutters](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/update-gutters.md "update-gutters") | [Mod](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/gutter-mod.md "gutter-mod") | Update visibility and drag state |
| [Mod](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/gutter-mod.md "gutter-mod") | [Resize](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/resize.md "resize") | Compute width and snap anchor |
| [Gutters](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/view-gutters.md "view-gutters") | [Mod](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/gutter-mod.md "gutter-mod") | Read state to render the card |
