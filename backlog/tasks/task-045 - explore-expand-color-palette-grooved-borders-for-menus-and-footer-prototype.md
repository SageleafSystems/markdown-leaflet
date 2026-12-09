---
id: TASK-045
title: >-
  explore: expand color palette + grooved borders for menus and footer
  (prototype)
status: In Progress
assignee:
  - '@sean'
created_date: '2026-12-09T18:07:57Z'
updated_date: '2026-12-09T18:12:42Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Audit current surfaces: context/git menus used theme::menu_popup() -> c.surface, the same shade as cards and panels; footer used a flat 0.7/0.3 background/surface blend. Both read as nearly identical to adjacent backgrounds.
2. Add theme::groove_colors(base) + theme::groove_ring(color) helpers: compute a lighter highlight and darker shadow off a base color, and a plain 1px ring container style built from them.
3. Make menu_popup() and footer_panel() pick a shade pushed further from background/surface (direction-aware: lighten on dark themes, darken on light themes) instead of the old flat blend/raw surface color.
4. Wrap menu_list::menu_panel() in two nested 1px containers (outer = highlight, inner = shadow) around the existing bordered/shadowed popup, prototyping the beveled groove look. Both the right-click context menu (context_menu.rs) and the git actions popup (built through update/context_menu.rs::dropdown, same ContextMenu/menu_panel path) pick this up for free.
5. Verify with cargo build + cargo test (theme:: suite), then visually check Slate/Harbor/Nightfall (dark) and Linen/Paper (light) via a screenshot.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
iced::Border has one color for all four sides, no native per-edge bevel. groove_colors/groove_ring fake a ridge by nesting two 1px containers of flat color (highlight outer ring, shadow inner ring) around the popup's existing bordered panel -- a visible two-tone frame, not a true per-corner bevel. If the prototype reads too flat/cheap, a custom canvas widget drawing distinct top/left vs bottom/right line segments is the next step up in fidelity.
Applied so far: theme::menu_popup() and theme::footer_panel() now compute a shade pushed further from background/surface (lighten on dark themes, darken on light themes) instead of reusing c.surface / a flat blend outright. menu_list::menu_panel() wraps the popup in the new groove ring. This covers the right-click context menu and the git actions dropdown, since both share menu_panel().

Remaining prototype tasks (keep current):
- [done] Distinguish menu/popup background shade from surrounding panel surface (menu_popup)
- [done] Distinguish footer background shade from surrounding panel background (footer_panel)
- [done] Prototype a 1px highlight/shadow groove frame and apply it to the shared menu_panel (covers right-click context menu + git actions dropdown)
- [ ] Decide whether the flat two-ring groove is convincing enough, or whether a custom canvas-drawn bevel (distinct top/left vs bottom/right lines, true per-corner) is needed
- [ ] Extend groove framing to other chrome: toolbar panel, sidebar cards, dialogs -- once the look is approved
- [ ] Consider adding explicit palette tokens (e.g. surface_popup, surface_footer) to Colors/ParsedPalette instead of deriving shades at paint time, if users should be able to override them per-theme
- [ ] Re-check contrast/distinction across all 5 themes (Slate, Harbor, Nightfall, Linen, Paper), not just one dark + one light
- [ ] Screenshot verification in light and dark themes (AC)
<!-- SECTION:NOTES:END -->
