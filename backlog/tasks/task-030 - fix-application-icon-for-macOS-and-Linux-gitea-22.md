---
id: TASK-030
title: 'fix: application icon for macOS and Linux (gitea #22)'
status: To Do
assignee: []
created_date: '2026-12-02T12:32:16Z'
labels:
  - Kind/Enhancement
  - Priority/High
dependencies:
  - TASK-026
  - TASK-027
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#22. Original report: icons were not showing up in a dev install; needs a test. macOS packaging/signing (bundle.sh, .icns, .dmg) and the Linux package/icon are tracked separately; this closes once display verification (#57) confirms the macOS/Linux icon appearance and the signing/notarization work (#56) lands.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Application icon displays correctly in a dev install on macOS and Linux
- [ ] #2 Dock, Finder, and Open With icon appearance is verified on macOS
- [ ] #3 Linux package and launcher icon are verified
<!-- AC:END -->
