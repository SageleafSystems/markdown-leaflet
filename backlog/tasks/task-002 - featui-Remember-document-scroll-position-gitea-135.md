---
id: TASK-002
title: 'feat(ui): Remember document scroll position (gitea #135)'
status: In Progress
assignee:
  - '@sean'
created_date: '2026-12-02T12:31:42Z'
updated_date: '2026-12-02T21:29:22Z'
labels: []
dependencies: []
type: feature
ordinal: 500
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#135.

- when i activate another document, then return to a previously opened one at a scroll position that's not at the top, restore the scroll position
- also, we need a way to scroll the document one line at at time with arrow keys. Currently, pg+up/down work but we also need line by line scrolling keybinds. Please make recommendations here.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Switching away from a document and back restores its previous scroll position
- [ ] #2 Arrow keys scroll the document one line at a time
<!-- AC:END -->
