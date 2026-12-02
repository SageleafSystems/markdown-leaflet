---
id: TASK-007
title: 'feat(config): Allow file/folder patterns to be excluded (gitea #125)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:46Z'
updated_date: '2026-12-02T16:57:25Z'
labels: []
dependencies: []
type: feature
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#125.

- eg, a user may want to ignore node_modules, or .claude for example
- let's add a list of common programmer defaults to ignore
- NOTE: I'm not sure if its wise to keep the entire ignore list in the config toml (but maybe its okay). 
- ideally this can also be set from the UI with an icon and dialog
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A configurable list of file/folder exclude patterns is supported
- [ ] #2 Common programmer defaults (e.g. node_modules) are excluded out of the box
<!-- AC:END -->
