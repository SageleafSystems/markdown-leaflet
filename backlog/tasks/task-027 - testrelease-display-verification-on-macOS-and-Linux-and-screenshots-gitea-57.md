---
id: TASK-027
title: >-
  test(release): display verification on macOS and Linux, and screenshots (gitea
  #57)
status: To Do
assignee: []
created_date: '2026-12-02T12:32:01Z'
updated_date: '2026-12-02T16:57:28Z'
labels:
  - Kind/Testing
  - Priority/High
dependencies: []
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#57.

Part of #49. Nothing automated checks how the app looks on a real desktop; `docs/MANUAL_TEST.md` is the checklist and it has never been completed on both platforms.

- [ ] macOS (26.6 is available): run the full checklist, the breakpoint sweep, the gutter and gradient checks, the images check, and the "macOS app bundle check" including Dock and Finder icon appearance and the Open With menu.
- [ ] Linux (X11 and Wayland): the same checklist, plus the taskbar icon.
- [ ] Record OS and Rust versions and the result of each step in the file, and file an issue for each failure.
- [ ] Capture promotional screenshots from the verified build: light and dark, minimap, find, gutters, a document with images (use disposable sample content only). These feed the README and the Product Hunt kit.

Agents cannot capture the screen in the current setup (Screen Recording is not granted to the session), so this is a human pass unless that permission is given.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 docs/MANUAL_TEST.md checklist, breakpoint sweep, and macOS app bundle check are completed and recorded on macOS
- [ ] #2 Same checklist plus taskbar icon check is completed and recorded on Linux (X11 and Wayland)
- [ ] #3 OS/Rust versions and pass/fail per step are recorded in the file; a follow-up issue is filed for each failure
- [ ] #4 Promotional screenshots (light/dark, minimap, find, gutters, a document with images) are captured from the verified build using disposable sample content
<!-- AC:END -->
