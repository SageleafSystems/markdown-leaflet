---
id: TASK-019
title: >-
  feat: responsive layout tiers with one nav control (stacked mini-nav) (gitea
  #24)
status: To Do
assignee: []
created_date: '2026-12-02T12:31:55Z'
labels:
  - Kind/Feature
dependencies: []
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#24. Draft spec, also committed as docs/prototype/RESPONSIVE_LAYOUT.md, replacing today's five unrelated breakpoint thresholds with one tier table (XS/S/M/L) and a single Files nav control with three presentations (docked card, stacked mini panel, collapsed bar). Nothing here is implemented; open questions are in the spec's section 12 and must be settled first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: read docs/prototype/RESPONSIVE_LAYOUT.md and resolve its open questions (section 12) before implementation
- [ ] #2 Layout tier/placement logic (tier from width with hysteresis, placement matrix) is unit-testable with no UI
<!-- AC:END -->
