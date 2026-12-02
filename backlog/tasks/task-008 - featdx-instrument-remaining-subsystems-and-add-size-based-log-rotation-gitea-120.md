---
id: TASK-008
title: >-
  feat(dx): instrument remaining subsystems and add size-based log rotation
  (gitea #120)
status: To Do
assignee: []
created_date: '2026-12-02T12:31:46Z'
labels: []
dependencies: []
type: enhancement
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#120. Follow-up to the (closed) logging-foundation issue #83, which landed Milestones 1+2 plus app/cli/fs instrumentation. This extends instrumentation to the remaining subsystems and adds size-based log rotation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Remaining subsystems emit structured log instrumentation consistent with #83's foundation
- [ ] #2 Log files rotate based on size
<!-- AC:END -->
