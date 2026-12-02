---
type: Groma Flow
title: Load and show an image
groma:
  id: load-and-show-an-image
---

After a document opens or reloads, State asks the image-loading update handler to resolve and decode each image URL off the UI thread; the result is stored in the ImageStore and read back when the preview renders.

## Steps

| From | To | Action |
| --- | --- | --- |
| [State](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/state.md "state") | [Images](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/update-images.md "update-images") | Load images after open |
| [Images](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/update-images.md "update-images") | [Images](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/domain-images.md "domain-images") | Resolve image URL |
| [Images](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/update-images.md "update-images") | [Images](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/ui-images.md "ui-images") | Store decoded image |
| [Document](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/view-document.md "view-document") | [Images](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/ui-images.md "ui-images") | Read image load state |
