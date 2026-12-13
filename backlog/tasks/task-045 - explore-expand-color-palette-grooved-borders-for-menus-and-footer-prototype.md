---
id: TASK-045
title: >-
  explore: expand color palette + grooved borders for menus and footer
  (prototype)
status: In Progress
assignee:
  - '@sean'
created_date: '2026-12-09T18:07:57Z'
updated_date: '2026-12-10T08:16:59Z'
labels: []
dependencies: []
documentation:
  - doc-002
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

Round 2, from feedback on the first prototype pass:
- Groove rings had no radius of their own -> a square of flat color showed behind the rounded popup corners. groove_ring() now takes a radius and menu_list::menu_panel() nests the rings at radius+1/radius+2 so they stay concentric with the popup (MENU_POPUP_RADIUS=8).
- Borders/rings read too light -> groove_colors() highlight/shadow offsets raised (0.12/0.18 -> 0.32/0.4) and the menu popup border itself now mixes toward black (0.25) instead of using the flat theme border color.
- Not enough distinction from backgrounds -> menu_popup() background is now a subtle linear gradient (Radians(1.75), a slight off-vertical tilt), brightest at the center stop and dimmer at both edges, instead of a flat fill.
- Hover bleed-through: mouse_area never captures CursorMoved (only presses), so hovering a menu item or the gaps between rows let the hover-triggered styles on whatever was rendered underneath keep updating. Added ui::hover_barrier::HoverBarrier, a small custom widget that passes events to its content and then unconditionally captures CursorMoved; wrapped the context menu/dropdown click-away backdrop in it (app/view/context_menu.rs) so no cursor move reaches the real content below while a menu is open.
- View menu is too long/narrow for its own content (AppMenu::View crams visibility toggles, zoom, 5 theme choices, every font choice, an external-links toggle, one row per installed editor, and reload-theme into one flat 230px list) -- filed as its own follow-up, TASK-046 (depends on TASK-045), rather than growing this task scope.

Remaining prototype tasks, updated (keep current):
- [done] Distinguish menu/popup background shade from surrounding panel surface
- [done] Distinguish footer background shade from surrounding panel background
- [done] Prototype a 1px highlight/shadow groove frame on the shared menu_panel
- [done] Fix square-corner artifact around the groove rings (now radius-matched/concentric)
- [done] Strengthen groove/border contrast (raised offsets + darker popup border)
- [done] Add a subtle center-bright angled gradient to the menu popup for more separation from backgrounds
- [done] Stop hover state bleeding through the menu to layers below (new HoverBarrier widget)
- [done] File the oversized View menu as its own follow-up (TASK-046), out of this tasks scope
- [ ] Decide whether the gradient + groove combination is convincing enough as a direction, or needs another pass
- [ ] Extend the approved framing to other chrome: toolbar panel, sidebar cards, dialogs
- [ ] Consider explicit palette tokens (surface_popup, surface_footer) if users should override these per-theme
- [ ] Re-check contrast/distinction across all 5 themes (Slate, Harbor, Nightfall, Linen, Paper)
- [ ] Screenshot verification in light and dark themes (AC)

Round 3: extended the groove ring to the gutter cards, per feedback ("same border treatment ... on the cards with rounded borders in the left/right gutters").
- Factored the menu popup groove nesting into a shared theme::groove_frame(content, base, inner_radius) helper (was menu_list-only code); menu_list::menu_panel() now calls it instead of duplicating the two-container nesting.
- Exposed theme::CARD_RADIUS (was a private const) so gutters.rs can pass it to groove_frame.
- gutters.rs::ring_card() wraps both CardSkin::Accent (file nav/outline/details) and CardSkin::Status (git status footer card) in the same groove_frame, derived from the plain surface color so the frame stays consistent regardless of a status cards tint.

Remaining prototype tasks, updated (keep current):
- [done] Extend the approved groove-ring framing to the gutter cards (file nav, outline, details, git status footer)
- [ ] Decide whether the gradient + groove combination (menus) and plain groove (cards) are convincing enough as a direction, or need another pass
- [ ] Extend further to toolbar panel / dialogs if the look is approved
- [ ] Consider explicit palette tokens (surface_popup, surface_footer) if users should override these per-theme
- [ ] Re-check contrast/distinction across all 5 themes (Slate, Harbor, Nightfall, Linen, Paper)
- [ ] Screenshot verification in light and dark themes (AC)

Round 4: the inner groove ring (the shadow one, sitting right against the panel own border) was darkened by as much as the outer highlight ring was lightened, so the two collapsed into one indistinct dark edge instead of reading as a bevel. groove_colors() now darkens the inner ring far less (0.4 -> 0.1) while keeping the outer highlight at 0.32, so the highlight stays the clearly visible edge and the inner ring is just a faint lift off the panel border.

Round 5: clarified feedback was about the gutter cards own inner border (the file nav/outline/details ring and the git footer cards stroke), not the groove ring between them -- that border used the plain theme c.border right next to the new outer groove, so the two competed instead of the groove alone drawing the eye.
Added theme::card_inner_border(c) = mix(c.border, c.surface, 0.45), and routed it through:
- sidebar_card() border (also used by accent_card() in GradientStyle::Fill via ..sidebar_card(appearance))
- accent_card() GradientStyle::Border flat ring segments and the tint base (was raw c.border)
- status_card() (git footer row) border mix base (was raw c.border before tinting toward the status color)
Updated two accent_card gradient tests (border_style_ring_fades_to_accent_at_both_ends, opacity_scales_how_far_the_ring_leans_toward_the_accent) that asserted the literal old c.border value, to assert against card_inner_border(&c) instead -- the ring color legitimately changed.

Round 6: screenshot showed the groove ring around the file nav card reading as one uniformly bright cyan-ish edge on Nightfall (dark theme) -- too bright. groove_colors() lighten amount for the outer/highlight ring was 0.32, pushing a dark surface quite far toward white; brought it down to 0.14 (shadow darken left close to where it was, 0.1 -> 0.12, for a touch more contrast against the now-dimmer highlight). Tried to grab a real screenshot to self-verify (grim: no screen-capture protocol in this headless compositor; import/X11: DISPLAY not reachable here) -- could not confirm visually in this job, numeric change only.
<!-- SECTION:NOTES:END -->
