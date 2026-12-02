---
id: TASK-007
title: 'feat(config): Allow file/folder patterns to be excluded (gitea #125)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:46Z'
labels: []
dependencies: []
type: feature
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#125. Users may want to ignore paths like node_modules or .claude. Needs a sensible default ignore list, with an open question about whether the full default list should ship embedded.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A configurable list of file/folder exclude patterns is supported
- [ ] #2 Common programmer defaults (e.g. node_modules) are excluded out of the box
<!-- AC:END -->
