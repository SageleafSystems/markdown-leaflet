---
id: TASK-016
title: 'feat(preview): opt-in remote images (gitea #30)'
status: Done
assignee:
  - sean
created_date: '2026-12-02T12:31:53Z'
updated_date: '2026-12-08T08:14:12Z'
labels:
  - Kind/Feature
dependencies: []
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#30.

Deferred from the images work. Fetching https images lets any document make network requests on open (IP leak, tracking pixels), so keep it off by default.

Plan
- Config opt-in plus a per-document 'load images' action; placeholder until allowed.
- Small blocking HTTP client (ureq) on a Task, size and time limits, memory/disk cache.

Depends on the local block images issue.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Remote (https) images are not fetched unless explicitly allowed
- [x] #2 A per-document action lets the user opt in to loading remote images for that document
- [x] #3 Fetches have size and time limits and are cached
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Already implemented: PreviewConfig::load_remote_images defaults false (config/mod.rs), gating ImageStore::plan's remote fetch; Message::AllowRemoteImages / ImageStore::allow_remote give a per-document session opt-in (ui/images.rs, app/view/document.rs:436, context_menu.rs); domain/remote_images.rs enforces a 10s timeout, MAX_FILE_BYTES size cap, and a TTL/budget-evicted disk cache. Verified via existing test suite: cargo test remote_image (10/10 passing, including remote_images_default_off_and_the_toggle_keeps_other_settings and remote_images_load_automatically_when_the_global_setting_allows_it).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
No code changes needed. All three acceptance criteria were already satisfied by earlier work (landed alongside TASK-009's cross-platform fetch fix): remote https images stay off by default and are gated per-document via a session opt-in action, and fetches are time/size-limited and disk-cached. Confirmed by reading domain/remote_images.rs, ui/images.rs, app/update/images.rs, config/mod.rs, and app/view/document.rs, and by running the relevant test suite (all passing).
<!-- SECTION:FINAL_SUMMARY:END -->
