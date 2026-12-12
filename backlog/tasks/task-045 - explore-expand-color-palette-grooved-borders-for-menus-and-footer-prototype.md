---
id: TASK-045
title: >-
  explore: expand color palette + grooved borders for menus and footer
  (prototype)
status: To Do
assignee:
  - '@sean'
created_date: '2026-12-09T18:07:57Z'
updated_date: '2026-12-12T08:02:58Z'
labels: []
dependencies: []
ordinal: 54000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Context menus (right-click, git popup, file menus) currently use a background shade too close to the surrounding panel backgrounds, so menus don't read as distinct floating surfaces. The footer has the same problem. We want to expand the theme color palette with more shades/hues so menus, popups, and the footer can be visually distinguished from adjacent surfaces, and explore a retro/skeuomorphic grooved border treatment (1px lighter highlight + 1px darker shadow per edge) between UI elements for a subtle 3D ridge/groove look. This is exploratory: prototype against one or two existing menus before committing to a direction across the app.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Color palette (per theme) is extended with additional background shades/hues distinct enough to separate menu/popup surfaces from page/panel backgrounds
- [ ] #2 Footer background uses a visually distinct shade from adjacent panel backgrounds
- [ ] #3 A reusable grooved-border style (1px highlight + 1px shadow) is prototyped and documented, demonstrating a 3D ridge/groove look between elements
- [ ] #4 At least one context/right-click menu and the git popup menu are updated to use the new palette and grooved borders as a prototype
- [ ] #5 A written list of remaining prototype tasks (e.g. other menus/popups still to update, palette tokens still to define, light/dark theme parity) is captured in the task and kept current as work progresses
- [ ] #6 Prototype is visually verified in both light and dark themes via screenshot
<!-- AC:END -->
