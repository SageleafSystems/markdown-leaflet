---
id: TASK-026
title: >-
  build(release): signing, notarization, universal build and release workflow
  (gitea #56)
status: To Do
assignee: []
created_date: '2026-12-02T12:32:00Z'
labels:
  - Kind/Feature
  - Priority/High
  - Status/Blocked
dependencies: []
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#56. Part of the (closed-when-children-close) release-readiness umbrella #49. Turns tagged source into downloadable, trusted releases: Developer ID signing and notarization for the macOS .dmg (needs an Apple Developer account), a universal macOS binary (arm64+x86_64 via lipo), a tag-triggered release workflow building macOS/Linux artifacts and checksums, and the actual v0.1.0 release process. Blocked on an Apple Developer account and CI runners.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 macOS .dmg is signed with a Developer ID and successfully notarized
- [ ] #2 Release build produces a universal (arm64+x86_64) macOS binary
- [ ] #3 A tag-triggered CI workflow builds macOS .dmg, Linux package, and checksums and attaches them to the GitHub/Gitea release
- [ ] #4 Bundle identifier and final product name are recorded before the first signed build
<!-- AC:END -->
