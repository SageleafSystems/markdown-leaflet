---
id: TASK-025
title: 'feat: external documents group below the navigation bar (gitea #33)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:59Z'
updated_date: '2026-12-02T16:57:27Z'
labels:
  - Kind/Feature
dependencies: []
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#33.

## Context

Part of #10, depends on #32 for how a document becomes "external." No state currently tracks more than one open document at a time — `Mode::Folder` has a single `selected: Document`.

## Scope

1. **State**: new tracking for the externally-opened documents of the current session — an ordered list of paths plus which one is active (e.g. a new, iced-free `domain/external.rs`, in the spirit of the other `domain/` modules).
2. **View**: a separate, rounded container shown between the navigation bar and the footer bar, listing externally-opened files. Clicking one activates it and renders it in the preview.
3. **History**: `domain/history.rs` already treats every visited `PathBuf` uniformly. Confirm Back/Forward moves correctly across internal and external entries, and that activating an external document from this group records a history entry the same way `Message::FileSelected` does today.
4. **Lifecycle**: closing the open folder or opening a different workspace clears the external-documents group, the same way it already clears history (see `docs/nav-history.spec.md` section 8).
5. **Reference**: capture a screenshot of the macOS Markdown Preview apps Back/Forward controls and external-document handling (via the repos headless-Chromium/manual screenshot workflow) and attach it to this issue as a visual reference before finalizing this groups look.
6. Update `docs/ARCHITECTURE.md`.

## Depends on

- #32 (external link detection feeds this list)

Refs #10
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Externally-opened documents in the current session are listed in a group between the nav bar and footer
- [ ] #2 Clicking an externally-opened document activates it in the preview and records a history entry
- [ ] #3 Back/Forward works correctly across internal and external document entries
- [ ] #4 Closing the folder or opening a different workspace clears the external-documents group
- [ ] #5 docs/ARCHITECTURE.md is updated
<!-- AC:END -->
