---
id: TASK-047
title: Apply menu/gutter palette to the right-click file menu and git popup
status: To Do
assignee: []
created_date: '2026-12-10T08:22:10Z'
labels: []
dependencies:
  - TASK-045
documentation:
  - backlog/docs/doc-002 - Menu-gutter-palette-—-design-details.md
  - docs/prototypes/menu-palette/README.md
ordinal: 56000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-045 prototyped a new visual language for floating surfaces and panel gutters — glass blur, recessed sidebar wells, raised-chip selection, and a single top-edge hairline on panels — against static HTML/CSS mockups (docs/prototypes/menu-palette/) and wrote up the reasoning in doc-002. Sean asked to pick a few real components and apply the prototype to them for real, per TASK-045's AC #4. This is the handoff: port the tokens and the two component patterns (the floating-surface chrome for menus/popups, and the raised-chip selection state) into the app's actual styling for the right-click file context menu and the git status popup menu, so the direction can be judged against the running app rather than a mockup.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Right-click file context menu uses the prototyped blur/translucency, bevel border, and raised-chip selected-row treatment from docs/prototypes/menu-palette/menu-and-gutter-wells.html
- [ ] #2 Git status popup menu is restyled with the same token set, so the two menus are visually consistent with each other
- [ ] #3 New palette tokens are added to docs/DESIGN.md's colors/components blocks rather than left as inline one-off values in component code
- [ ] #4 Both light and dark themes are verified against a screenshot of the running app, not just the HTML prototype
- [ ] #5 Destructive items (e.g. Move to Trash) keep the simple color-only treatment described in doc-002 rather than gaining extra borders or weight
<!-- AC:END -->
