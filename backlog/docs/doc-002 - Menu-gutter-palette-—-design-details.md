---
id: doc-002
title: Menu & gutter palette — design details
type: guide
created_date: '2026-12-10T08:09:13Z'
updated_date: '2026-12-10T08:09:16Z'
---
# Menu & gutter palette — design details (TASK-045)

Exploratory visual language for context menus, popup surfaces, and panel
gutters, worked out against two references: the macOS Mojave vibrancy
context menu, and a soft rounded SaaS sidebar comp (Hugeicons). Prototyped
as static HTML/CSS in `docs/prototypes/menu-palette/` — read this doc
alongside those files, not instead of them.

## What a "gutter" actually is

Not a border strip beside a panel. It's a **well**: a shallow recess
carved into the surrounding surface, with a narrow rail of controls
floating inside it. Two cues make it read as recessed rather than flat:

- An inset shadow on the edge facing the light source, and an inset
  highlight on the edge facing away — the inverse of how a raised chip
  is lit (see below).
- A background a touch darker/denser than the panel it's cut into.

Reference: `backdrop-filter: blur(8px)` well + `box-shadow: inset 1px 1px
2px <dark>, inset -1px -1px 1px <light>` in `menu-and-gutter-wells.html`.

## Raised chips (selection state)

The selected row in a menu, tree, or outline is not a flat background
tint. It's a raised chip:

- Its own 1px border, slightly lighter than the surrounding separator.
- A soft shadow underneath it (it sits above the list, not in it).
- A bright hairline along its top edge, catching light
  (`inset 0 1px 0 <bevel-hi>`).

This is the opposite bevel direction from a well — chips are raised,
wells are recessed. Keeping that direction consistent is what makes the
UI read as having real depth instead of random borders.

## Panel edge definition

A panel's only edge cue, outside of its content, is a single bright
hairline along the **top** — not a border on all four sides. Combine
with a two-layer drop shadow (soft ambient + a tighter contact shadow) so
the panel feels like it's sitting slightly above the canvas rather than
cut into it.

## Glass/translucency

Blur alone does nothing against a flat background — there must be
something behind the glass for it to distort. Two requirements:

1. Lower the surface's own opacity substantially (translucent gradient,
   not a near-opaque tint) and pair it with a real `backdrop-filter:
   blur() saturate() brightness()`.
2. Give the canvas behind glass panels actual texture — a soft colored
   gradient mesh (a couple of radial accent-color glows), not a flat
   fill. Without this, increasing blur on a flat canvas is visually
   indistinguishable from not blurring at all.

Context menus get the strongest blur/saturation (they float furthest
above the content). Wells and rail chips get a lighter touch.

## Destructive rows

Kept simple on purpose: text and icon in the danger color, a
danger-tinted hover background, no extra border or weight. It should
read as different in color only, not in shape — shape changes are
reserved for selection/raised state.

## Light vs. dark

Both themes share the exact same structure and the same CSS custom
properties; only the token values flip (surface opacity, bevel direction
stays the same physically but the highlight/shadow colors invert). Never
hand-tune one theme's layout independently of the other's — if a value
needs to change for one theme, it's a token value change, not a
structural one.

## Open questions before porting into `docs/DESIGN.md`

- Confirm the recessed well treatment doesn't fight with the app's
  existing resize-handle/gutter conventions already documented there.
- Decide how much of the glass/blur treatment is affordable at the
  renderer's actual compositing cost before committing it app-wide.
- Light theme hasn't been checked against a real light-mode screenshot
  of the app yet — only against the standalone prototype's own canvas.

## Remaining prototype work (tracked on TASK-045)

- Pick 1–2 real menus (right-click file menu, git popup) to restyle
  first, per the task's acceptance criteria.
- Verify both themes with an actual screenshot of the running app, not
  just the HTML mock.
- Define the extended palette tokens in `docs/DESIGN.md`'s `colors:`
  block once a direction is confirmed, rather than inventing new ad hoc
  names in app code.
