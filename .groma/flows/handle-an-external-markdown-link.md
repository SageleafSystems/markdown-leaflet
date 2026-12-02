---
type: Groma Flow
title: Handle an external Markdown link
groma:
  id: handle-an-external-markdown-link
---

Clicking a link to a Markdown file outside the open folder is classified before any OS hand-off; by default the reader is asked to choose Open Containing Folder, Open as External Document, or an external editor.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Reader](../actors/reader.md "reader") | [External link](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/update-external-link.md "update-external-link") | Click an external link |
| [External link](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/update-external-link.md "update-external-link") | [Links](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/links.md "links") | Classify the link target |
| [External link](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/update-external-link.md "update-external-link") | [State](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/state.md "state") | Open the external-link dialog |
| [External link](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/view-external-link.md "view-external-link") | [State](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/state.md "state") | Read pending link to render dialog |
