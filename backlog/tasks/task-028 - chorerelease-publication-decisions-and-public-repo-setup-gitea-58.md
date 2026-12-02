---
id: TASK-028
title: 'chore(release): publication decisions and public repo setup (gitea #58)'
status: To Do
assignee: []
created_date: '2026-12-02T12:32:02Z'
updated_date: '2026-12-02T16:57:28Z'
labels:
  - Kind/Enhancement
  - Priority/High
  - Status/Need More Info
dependencies: []
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#58.

Part of #49. Decisions and chores that must happen before the repository is public. Most need the maintainer's call.

- [ ] **Decide the forge.** Docs say GitHub; `origin` is private Gitea; `AGENTS.md`, `SECURITY.md` and `CONTRIBUTING.md` assume different places. Pick the canonical public repo and tracker.
- [ ] **Decide history.** Publish full history or a fresh root commit (`scripts/build-public-snapshot.sh` builds the latter from a denylist). All 150+ commits carry the maintainer's name and email.
- [ ] **Secret scan** of all history with a real scanner (e.g. gitleaks) before publishing; the earlier scan covered 67 blobs and is out of date.
- [ ] **Public repo setup**: description, topics, enable private vulnerability reporting (SECURITY.md relies on it), branch protection, issue templates if wanted.
- [ ] **Point `cliff.toml` commit links at the public repo** (they still use the private Gitea URL), then regenerate `CHANGELOG.md`.
- [ ] **README and SECURITY wording**: replace "preparing for a public release" and "CI has not run on GitHub" once true; add the screenshots.
- [ ] **Run CI for real** on the public forge and fix whatever the first run finds (including the new `bundle-macos` job).
- [ ] **Branch cleanup**: about 15 stale local branches and several on `origin`.
- [ ] Decide whether `AGENTS.md` (mentions the private Gitea and `tea`) and `docs/` specs are public; the snapshot script excludes `LEDGER.md`, `docs/internal/`, and the plan and spec docs.
- [ ] Delete the stray untracked `Untitled.md` and empty `test/`, `test2/` folders in the working copy.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: maintainer decisions (forge, history strategy, what docs are public) must be made first; see the full checklist in the migrated issue body
<!-- AC:END -->
