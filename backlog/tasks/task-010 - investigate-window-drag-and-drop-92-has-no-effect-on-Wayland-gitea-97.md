---
id: TASK-010
title: 'investigate: window drag-and-drop (#92) has no effect on Wayland (gitea #97)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:48Z'
labels: []
dependencies: []
type: bug
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#97. Follow-up to (closed) #92: dropping a file/folder/zip onto the window only works on X11, Windows, and macOS. winit 0.30 (pinned by iced 0.14) never emits the Wayland drop event.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dropping a file, folder, or zip onto the window opens it on Wayland, matching X11/Windows/macOS behavior, or the investigation documents why that isn't currently possible with winit 0.30/iced 0.14
<!-- AC:END -->
