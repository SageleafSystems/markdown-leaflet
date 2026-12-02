---
id: TASK-011
title: 'build(macos): ship signed arm64 .dmg in next release (gitea #90)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:49Z'
updated_date: '2026-12-02T16:57:26Z'
labels: []
dependencies: []
type: task
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#90.

Deferred from v0.1.0-alpha (Linux-only). The ad-hoc signed .app/.dmg build (scripts/bundle-macos.sh) isn't essential for the first alpha and needs hands-on verification on the Mac that builds it, which didn't fit this cycle.

Not a regression: macOS support in source and the bundling script is unchanged, only the packaged release artifact is missing from v0.1.0-alpha.

- [ ] Build target/macos/Markdown Leaflet.app and the .dmg on the M3
- [ ] Verify Dock/Finder icon, Open With, and Finder open-file behavior
- [ ] Attach the .dmg to the next tagged release
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A signed arm64 macOS .dmg is produced and attached to the release
<!-- AC:END -->
