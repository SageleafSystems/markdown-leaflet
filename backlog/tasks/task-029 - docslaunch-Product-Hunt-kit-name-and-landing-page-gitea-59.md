---
id: TASK-029
title: 'docs(launch): Product Hunt kit, name and landing page (gitea #59)'
status: To Do
assignee: []
created_date: '2026-12-02T12:32:16Z'
updated_date: '2026-12-02T16:57:28Z'
labels:
  - Kind/Documentation
  - Priority/Medium
dependencies:
  - TASK-017
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#59.

Part of #49. Nothing here exists yet. Depends on the screenshots from the display verification issue and on the name decision.

- [ ] **Name and positioning.** "Markdown Preview" is generic and collides with a different product of the same name installed on macOS (bundle id `doc.md-preview`; the README credits `pluk-inc/markdown-preview` as the inspiration). Two apps with one display name collide in Spotlight, Launchpad and Finder. Pick a distinct name, check trademark and domain, and update the bundle name, binary name, window title and docs. State what makes it different (native, fast, folder-first, GPL).
- [ ] **Gallery**: 240x240 thumbnail (the icon exists), 1270x760 gallery images, light and dark.
- [ ] **Demo**: a 30 to 60 second GIF or video as the first asset.
- [ ] **Copy**: tagline (60 characters or fewer), description (260 or fewer), maker's first comment, topics.
- [ ] **Landing page** on sageleafsystems.com with the download link and screenshots (use the headless Chromium workflow for page screenshots).
- [ ] **Launch logistics**: Tuesday to Thursday date, a hunter or self-hunt, a plan to answer comments all day, and a release already published with a working download.
- [ ] Fix the user-visible gaps worth fixing first: #29 (images in paragraphs and badge rows), #45 (keyboard-activatable dialog buttons), #32 (external link dialog).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A distinct, trademark/domain-checked product name is chosen and applied to bundle name, binary name, window title, and docs
- [ ] #2 Product Hunt gallery images, demo clip, and copy (tagline, description, first comment, topics) are prepared
- [ ] #3 A landing page with download link and screenshots is live on sageleafsystems.com
- [ ] #4 Launch date, hunter, and comment-answering plan are set, with a working release published
<!-- AC:END -->
