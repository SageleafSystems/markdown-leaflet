---
id: TASK-009
title: 'feat(preview): remote images on macOS and Windows (gitea #100)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:47Z'
labels: []
dependencies: []
type: bug
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#100. Deferred from the (closed) remote-images issue #30 and its follow-up PR #99: ureq's rustls feature pulls in ring, whose build script needs a real C cross-toolchain per target, which failed when cross-compiling for aarch64-apple-darwin and x86_64-pc-windows-msvc.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Remote image loading works on macOS and Windows builds, not only the platform it was built on
<!-- AC:END -->
