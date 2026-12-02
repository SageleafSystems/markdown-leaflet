---
id: TASK-030
title: 'fix: application icon for macOS and Linux (gitea #22)'
status: To Do
assignee: []
created_date: '2026-12-02T12:32:16Z'
updated_date: '2026-12-02T16:57:28Z'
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
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#22.

Original report: the icons were not showing up in a dev install; needs a test.

## Status (updated 2026-11-15)
- [x] **macOS**: `scripts/bundle-macos.sh` builds a signed `Markdown Preview.app` with an `.icns` (scaled to macOS icon margins) and an optional `.dmg`; CI builds it on every push (merge `0841b1e`). Finder open-file support is in (#53).
- [x] **macOS visual check** of the Dock, Finder and Open With appearance (see the macOS bundle check in `docs/MANUAL_TEST.md`; tracked in #57).
- [x] **Linux**: package and launcher icon, tracked in #55.
- [ ] Developer ID signing, notarization and the universal build, tracked in #56.

This issue can close when #55 and #57 are done.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Application icon displays correctly in a dev install on macOS and Linux
- [ ] #2 Dock, Finder, and Open With icon appearance is verified on macOS
- [ ] #3 Linux package and launcher icon are verified
<!-- AC:END -->
