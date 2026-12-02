---
id: TASK-016
title: 'feat(preview): opt-in remote images (gitea #30)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:53Z'
labels:
  - Kind/Feature
dependencies: []
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#30. Deferred from the images work. Fetching https images lets any document make network requests on open (IP leak, tracking pixels), so this must be opt-in: a config opt-in plus a per-document load-images action with a placeholder until allowed, backed by a small blocking HTTP client (ureq) with size/time limits and a memory/disk cache.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Remote (https) images are not fetched unless explicitly allowed
- [ ] #2 A per-document action lets the user opt in to loading remote images for that document
- [ ] #3 Fetches have size and time limits and are cached
<!-- AC:END -->
