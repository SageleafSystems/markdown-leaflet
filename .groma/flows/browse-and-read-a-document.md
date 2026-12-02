---
type: Groma Flow
title: Browse and read a document
groma:
  id: browse-and-read-a-document
---

The reader interacts with the app, which dispatches the resulting Message through State::update, opens the selected folder or file through the workspace and document domain, and renders the result back to the reader.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Reader](../actors/reader.md "reader") | [Subscription](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/subscription.md "subscription") | Click, type, or resize |
| [Subscription](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/subscription.md "subscription") | [Message](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/message.md "message") | Publish as Message |
| [Mod](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/update-mod.md "update-mod") | [State](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/state.md "state") | Apply transition |
| [State](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/state.md "state") | [Workspace](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/workspace.md "workspace") | Open folder or file |
| [Workspace](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/workspace.md "workspace") | [Walk](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/walk.md "walk") | Scan Markdown paths |
| [Document](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/domain-document.md "domain-document") | [Frontmatter](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/frontmatter.md "frontmatter") | Split frontmatter |
| [Document](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/domain-document.md "domain-document") | [Outline](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/outline.md "outline") | Build outline |
| [State](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/state.md "state") | [Mod](../systems/markdown-leaflet/containers/markdown-leaflet-markdown-leaflet/components/view-mod.md "view-mod") | Render current state |
