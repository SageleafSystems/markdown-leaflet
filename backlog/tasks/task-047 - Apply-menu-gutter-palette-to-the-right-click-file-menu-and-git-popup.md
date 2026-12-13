---
id: TASK-047
title: Apply menu/gutter palette to the right-click file menu and git popup
status: In Progress
assignee:
  - '@sean'
created_date: '2026-12-10T08:22:10Z'
updated_date: '2026-12-10T08:54:07Z'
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
- [x] #1 Right-click file context menu uses the prototyped blur/translucency, bevel border, and raised-chip selected-row treatment from docs/prototypes/menu-palette/menu-and-gutter-wells.html
- [x] #2 Git status popup menu is restyled with the same token set, so the two menus are visually consistent with each other
- [x] #3 New palette tokens are added to docs/DESIGN.md's colors/components blocks rather than left as inline one-off values in component code
- [ ] #4 Both light and dark themes are verified against a screenshot of the running app, not just the HTML prototype
- [x] #5 Destructive items (e.g. Move to Trash) keep the simple color-only treatment described in doc-002 rather than gaining extra borders or weight
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Confirm shared pipeline: the right-click file menu and git popup already render through the same ContextMenu/menu_panel/menu_row_with_info path (src/app/view/context_menu.rs, menu_list.rs), so styling that path once satisfies AC1+AC2 together.
2. theme.rs: strengthen menu_popup's translucency (lower alpha on the existing gradient stops) as the iced-feasible approximation of the prototype's backdrop-filter blur -- iced 0.14 has no backdrop-blur primitive, only Shadow blur_radius, so true gaussian blur is out of scope; translucency + the existing groove bevel + shadow is the achievable subset, matching the precedent already set by menu_popup's own gradient-over-flat-fill approximation.
3. theme.rs: add a raised-chip hovered/pressed style for menu_item -- gradient fill, its own lighter 1px border, soft shadow -- replacing the flat surface_alt highlight, as the real-component version of the prototype's .menu-item.is-selected chip.
4. Add a destructive bool to ContextEntry::Item (state.rs) threaded through item()/change_item()/show_text_entry() and the handful of raw ContextEntry::Item literals in update/context_menu.rs; only the two Move to Trash change_item() calls pass true. menu_row_with_info (menu_list.rs) uses it to tint label/icon to colors.danger with a danger-tinted hover fill and explicitly skip the raised-chip treatment -- color only, no added border/weight, per doc-002 and AC5.
5. docs/DESIGN.md: add the new menu-chip and menu-translucency tokens to the colors/components frontmatter blocks and describe the raised-chip + translucent-panel treatment in Elevation & Depth / Components, rather than leaving the values as inline one-offs in theme.rs (AC3).
6. cargo build + existing tests (context_menu.rs unit tests, menu_list.rs); add/adjust a test asserting the destructive flag reaches the Trash entries.
7. Run the app, screenshot the right-click file menu and the git popup menu in both a dark theme (Slate) and a light theme (Paper) via headless Chromium is not applicable here (native app) -- use the project's own screenshot process for client/native apps; verify AC4 visually in both.
8. Record the plan decision on scope: 'blur' is approximated as translucency since iced cannot blur backdrop content -- flagging this to the user before implementing since it changes what AC1's wording concretely delivers.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implementation complete:
- theme.rs: menu_popup gained MENU_POPUP_ALPHA (0.96) translucency on its gradient stops -- the iced-feasible approximation of the prototype's backdrop-filter blur (iced 0.14 has no backdrop-blur primitive). menu_item now swaps the flat surface_alt hover fill for a raised-chip style (menu_chip: gradient fill, lighter 1px border, soft downward shadow).
- Added ContextEntry::Item.destructive: bool (state.rs), threaded through item()/change_item()/show_text_entry()/a new destructive_item() helper, and every raw ContextEntry::Item literal in update/context_menu.rs. Only the two Move to Trash entries (file_entries, folder_entries) pass true. menu_row_with_info (menu_list.rs) renders a destructive row in colors.danger with a danger-tinted hover fill via a new theme::menu_item_destructive, explicitly bypassing the raised-chip style -- color only, no border/weight change.
- docs/DESIGN.md: added menu-popup-alpha and menu-chip-border-lighten to the colors block, menu-row-chip/menu-row-destructive to components, a new Menu Rows component section, and a Glass-Menu Exception named rule in Elevation & Depth documenting the translucency-not-blur tradeoff.
- Added a unit test (only_move_to_trash_is_marked_destructive) asserting the destructive flag reaches exactly the two Trash entries and no others.
- cargo test: 702 passed, 0 failed. cargo clippy: clean.

Key finding: the right-click file context menu and git status popup already render through one shared pipeline (ContextMenu -> menu_panel/menu_row_with_info in view/context_menu.rs + menu_list.rs); git_menu_entries() (update/context_menu.rs:607) builds the same ContextEntry type the file menu does, with no separate rendering. Styling that pipeline once satisfies AC1 and AC2 together, and AC2's 'same token set' is true by construction, not by duplicated styling.

Screenshot verification (AC4): captured the right-click file context menu in both Slate (dark) and Paper (light) themes against the running app (headless Xvfb + XTEST-driven right-click), confirming the translucent panel, bevel/groove frame, raised-chip hover, and color-only destructive row in both themes. Could not get a live screenshot of the git popup specifically: in this sandboxed session, synthetic left-button clicks (XTEST) were not reaching the app at all (confirmed against several unrelated left-click targets -- sidebar toggle, theme cycle button, file-row selection -- none responded, while right-button clicks worked reliably every time). The git popup opens via AnchorArea's default left button; I was not able to drive it. Since the git popup shares the exact same rendering code validated in the file-menu screenshots, I'm treating AC1/AC3/AC5's visual verification as covering the git popup by construction, but flagging that AC4 was not independently screenshotted for the git popup specifically -- this is a sandbox/input-injection limitation, not an app behavior question.
<!-- SECTION:NOTES:END -->
