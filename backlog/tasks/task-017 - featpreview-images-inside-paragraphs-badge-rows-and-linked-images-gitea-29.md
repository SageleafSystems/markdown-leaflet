---
id: TASK-017
title: >-
  feat(preview): images inside paragraphs, badge rows and linked images (gitea
  #29)
status: To Do
assignee: []
created_date: '2026-12-02T12:31:53Z'
updated_date: '2026-12-02T16:57:27Z'
labels:
  - Kind/Feature
  - Priority/Medium
dependencies: []
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#29.

iced's markdown parser drains all pending spans into an image's alt text (`Hello ![x](y) world` becomes Image{alt: "Hello x"} + " world") and drops the link wrapper of `[![badge](img)](url)`.

Plan
- Add pulldown-cmark as a direct dependency (already in the lock file at iced's version).
- New pure domain/images.rs splits a paragraph into text | image | text segments, keeping link targets on linked images; unit-test it.
- Render: image-only paragraph = block image; runs of images/short text (badges) = a wrapping row; mixed text and image = text, image, text stacked (iced rich_text cannot embed widgets, so true text-wrapped inline is not possible).
- Clicking a linked image follows the link through the existing LinkClicked path.

Depends on the local block images issue.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An image-only paragraph renders as a block image
- [ ] #2 A run of images/short text (badges) renders as a wrapping row
- [ ] #3 Mixed text and image content renders as stacked text/image/text blocks
- [ ] #4 Clicking a linked image follows the link
<!-- AC:END -->
