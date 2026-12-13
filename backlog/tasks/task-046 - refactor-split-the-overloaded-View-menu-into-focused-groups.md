---
id: TASK-046
title: 'refactor: split the overloaded View menu into focused groups'
status: To Do
assignee: []
created_date: '2026-12-09T18:25:26Z'
labels: []
dependencies:
  - TASK-045
ordinal: 55000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The View menu (src/app/view/menu.rs, AppMenu::View) has grown into one long flat list: panel visibility toggles, zoom controls, 5 theme choices, every font choice, an external-links toggle, one row per installed editor (Double-Click Opens: ...), and Reload Theme. At the fixed 230px menu popup width (menu_list::MENU_WIDTH) several of these rows (theme names, font names, the editor list) don't fit comfortably, and the menu is long enough to run toward the bottom of the window. This surfaced while prototyping new menu visuals in TASK-045 and needs its own follow-up rather than growing that task's scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The View menu's row count/height is reduced by moving some of its current items into a clearly labeled submenu, a separate top-level menu, or a dialog (choice left to implementation, documented in the plan)
- [ ] #2 No row's label is clipped or wrapped awkwardly at the current MENU_WIDTH, including the longest installed-editor label and the longest theme/font name
- [ ] #3 Every action currently reachable from the View menu (visibility toggles, zoom, theme choice, font choice, external-link setting, default editor choice, reload theme) remains reachable after the refactor
- [ ] #4 Existing keyboard shortcuts for commands exposed in this menu are unchanged
- [ ] #5 Manual verification: open the refactored menu(s) with several editors installed and confirm no row needs horizontal scrolling or clipping
<!-- AC:END -->
