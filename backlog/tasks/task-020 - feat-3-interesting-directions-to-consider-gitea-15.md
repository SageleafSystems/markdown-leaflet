---
id: TASK-020
title: 'feat: 3 interesting directions to consider (gitea #15)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:56Z'
updated_date: '2026-12-02T16:57:27Z'
labels:
  - Kind/Enhancement
  - Priority/Medium
dependencies: []
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#15.

1. A Markdown knowledge workspace
Document relationships, backlinks, interactive graph views, embedded diagrams, and rich navigation without Electron.

2. A keyboard-first developer environment
Modal navigation, fuzzy commands, workspace layouts, split views, terminal integration, and fully customizable shortcuts.

3. A visual automation builder
Interactive node-based workflows, live execution indicators, draggable components, and configurable properties panels.

Explore pane_grid, canvas, overlay, markdown, text_editor, and the advanced::widget APIs first. Those are the foundations that would let you build something genuinely distinctive rather than a conventional document viewer.

The bigger question is which experience you want to own completely: the window layout, the navigation system, or the document-rendering surface. Iced can accommodate all three, but the engineering cost increases significantly as you move toward custom text rendering.

Useful references: Iced source and examples · Widget catalog · The Iced Book

## Screenshots

![image](/attachments/8390e846-3336-43d3-9f68-8bf796559e70)
![image](/attachments/81b9e8f0-dea0-4698-8960-546f9a125e56)
![image](/attachments/b9b0b647-e734-417f-8128-64e53add12b8)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: this is a direction-setting discussion, not a scoped deliverable -- pick one direction (or none) before further decomposition
<!-- AC:END -->
