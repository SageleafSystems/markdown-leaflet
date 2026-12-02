---
id: TASK-021
title: 'feat: Custom widgets - the real power (gitea #13)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:56Z'
updated_date: '2026-12-02T16:57:27Z'
labels:
  - Kind/Enhancement
  - Priority/Medium
dependencies: []
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#13.

Iced exposes a lower-level Widget trait through its advanced feature.

A custom widget can take control of:
- Layout and measurement
- Rendering
- Mouse, keyboard, and touch events
- Internal widget state
- Child widgets and event propagation
- Overlays and interaction feedback
You could invent a new type of control that doesn't exist in GTK, Qt, HTML, or any standard widget library.

For example, imagine a document navigation component that visually shows browsing history as a branching graph, with each document represented by a node. You could draw the connections, animate navigation, and implement keyboard-based selection.

You wouldn't need to force that interaction into a conventional list or tree widget.

See the Iced advanced API documentation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: this is exploratory/speculative; identify a concrete custom widget to build before implementation
<!-- AC:END -->
