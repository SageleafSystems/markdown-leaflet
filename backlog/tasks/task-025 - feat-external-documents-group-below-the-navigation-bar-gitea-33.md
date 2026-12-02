---
id: TASK-025
title: 'feat: external documents group below the navigation bar (gitea #33)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:59Z'
labels:
  - Kind/Feature
dependencies: []
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#33. Part of #10 (not open), depends on the (closed) external-link-detection issue #32 for how a document becomes 'external'. No state currently tracks more than one open document at a time. Scope: new state tracking for externally-opened documents, a view group between the nav bar and footer, History/Back-Forward correctness across internal and external entries, and clearing the group on folder/workspace close.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Externally-opened documents in the current session are listed in a group between the nav bar and footer
- [ ] #2 Clicking an externally-opened document activates it in the preview and records a history entry
- [ ] #3 Back/Forward works correctly across internal and external document entries
- [ ] #4 Closing the folder or opening a different workspace clears the external-documents group
- [ ] #5 docs/ARCHITECTURE.md is updated
<!-- AC:END -->
