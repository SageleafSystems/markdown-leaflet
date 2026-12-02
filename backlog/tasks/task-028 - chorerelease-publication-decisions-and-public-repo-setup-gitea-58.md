---
id: TASK-028
title: 'chore(release): publication decisions and public repo setup (gitea #58)'
status: To Do
assignee: []
created_date: '2026-12-02T12:32:02Z'
labels:
  - Kind/Enhancement
  - Priority/High
  - Status/Need More Info
dependencies: []
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#58. Part of umbrella #49. Decisions and chores before the repository goes public; most need the maintainer's call: canonical forge/tracker (docs say GitHub, origin is Gitea), publish full history vs. a fresh root commit (scripts/build-public-snapshot.sh), a real secret scan (e.g. gitleaks) of all history, public repo setup (description, topics, private vulnerability reporting, branch protection), pointing cliff.toml at the public repo and regenerating CHANGELOG.md, updating README/SECURITY wording, running CI for real on the public forge, stale-branch cleanup, deciding whether AGENTS.md/docs/specs are public, and deleting stray untracked files (Untitled.md, test/, test2/).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: maintainer decisions (forge, history strategy, what docs are public) must be made first; see the full checklist in the migrated issue body
<!-- AC:END -->
