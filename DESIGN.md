---
name: Markdown Preview
description: A native, macOS-Finder-inspired Markdown viewer with light and dark modes
colors:
  background-dark: "#1C1C1F"
  surface-dark: "#252528"
  surface-alt-dark: "#2D2D30"
  border-dark: "#3B3B3F"
  text-dark: "#E6E6E8"
  text-muted-dark: "#8E8E93"
  background-light: "#F6F6F8"
  surface-light: "#FFFFFF"
  surface-alt-light: "#EDEDF1"
  border-light: "#DBDBDE"
  text-light: "#1A1A1E"
  text-muted-light: "#72727A"
  accent-dark: "#30D158"
  accent-light: "#1AB04E"
  on-accent: "#121610"
  danger-dark: "#FF6B6B"
  danger-light: "#CE2B2B"
  warning-dark: "#EFBA3E"
  warning-light: "#B88307"
typography:
  chromeScale: 1.12
  title:
    fontFamily: "platform default UI sans-serif"
    fontSize: "14px"
    fontWeight: 600
  body:
    fontFamily: "platform default UI sans-serif"
    fontSize: "13px"
    fontWeight: 400
  label:
    fontFamily: "platform default UI sans-serif"
    fontSize: "11px"
    fontWeight: 400
    letterSpacing: "0.04em"
rounded:
  sm: "6px"
  md: "7px"
  lg: "8px"
  pill: "999px"
spacing:
  2xs: "2px"
  xs: "6px"
  sm: "8px"
  md: "12px"
  lg: "16px"
components:
  sidebar-row-selected:
    backgroundColor: "{colors.accent-dark}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.sm}"
    padding: "7px 8px"
  icon-button-active:
    backgroundColor: "{colors.accent-dark}"
    rounded: "{rounded.sm}"
    padding: "6px"
  search-pill:
    backgroundColor: "{colors.surface-alt-dark}"
    rounded: "{rounded.pill}"
    padding: "6px 14px"
---

# Design System: Markdown Preview

## Overview

**Creative North Star: "A Finder Window That Only Shows You Markdown"**

This is a native desktop app (Rust + [iced](https://iced.rs), not a web view), and it dresses like one: a unified toolbar strip, rounded sidebar cards with 1px borders instead of shadows, and a single accent color used sparingly for selection and active state. It deliberately does not try to redraw macOS's own window chrome (traffic lights, the title bar itself) — those belong to the OS, and only the content below them is this app's to style. Everything in the system exists in a light and a dark variant with the same structure and the same accent, so switching modes never reshuffles the UI, only its brightness.

The palette is intentionally restrained: two neutral ramps (one per appearance) plus one accent green, no secondary or tertiary color. Hierarchy comes from size and weight, not from color variety.

**Key Characteristics:**
- Rounded, bordered sidebar cards — no shadows on persistent panels.
- One accent color (`#30D158` dark / `#1AB04E` light) used only for selection and active toggle state.
- Icons are hand-drawn inline SVG line icons, one consistent stroke weight, never emoji.
- Appearance (light/dark) is detected from the OS once at launch; both palettes share identical structure and values, differing only in lightness.

## Colors

A two-neutral-ramp-plus-one-accent palette: each appearance (light/dark) gets its own 6-step neutral ramp, and both share the same semantic accent, danger, and warning hues shifted only as far as contrast requires.

### Primary
- **Finder Green** (`#30D158` dark / `#1AB04E` light): the single accent. Used for selected sidebar/outline rows, the active state of a toolbar icon button, and anywhere `iced`'s built-in `primary`/`success` palette roles surface (focused inputs, primary buttons). At ~0.65 relative luminance in both modes, it needs a dark foreground, never white — see **The Dark-on-Green Rule** below.

### Neutral
- **Background** (`#1C1C1F` dark / `#F6F6F8` light): the window's base fill, one step darker/lighter than Surface so panels read as raised-but-flat.
- **Surface** (`#252528` dark / `#FFFFFF` light): toolbar, sidebar, inspector, and outline panel fill.
- **Surface Alt** (`#2D2D30` dark / `#EDEDF1` light): hover state for list rows and the search pill's resting fill.
- **Border** (`#3B3B3F` dark / `#DBDBDE` light): the only separator the system uses — 1px, flat, between toolbar/content and around pills/menus. No shadows stand in for this role.
- **Text** (`#E6E6E8` dark / `#1A1A1E` light): primary reading color, body and row labels.
- **Text Muted** (`#8E8E93` dark / `#72727A` light): breadcrumbs, placeholder text, section labels (OUTLINE, INSPECTOR), icon default color.
- **On Accent** (`#121610`, shared by both appearances): text/icon color placed on top of the accent fill.

### Named Rules
**The Dark-on-Green Rule.** Text or an icon placed on the accent green fill is always `on-accent` (`#121610`), never white, in both appearances — the accent's luminance (~0.65) gives far better contrast against a near-black foreground than against white.

**The One Accent Rule.** Green marks selection and active state only. It never appears as a background for ordinary content, a link color, or a decorative fill — if green shows up anywhere, something is selected or toggled on.

## Typography

**UI Font:** platform default UI sans-serif (resolved by iced/cosmic-text's system font lookup — no bundled font file, no custom family declared)

App chrome and navigation use `CHROME_FONT_SCALE` (currently `1.12`) in `src/app.rs`; document text keeps its own renderer scale.

**Character:** Plain system UI type throughout; the only typographic move the app makes is a single weight step (Semibold) on the toolbar title. No display type — this is a task surface, not a marketing one.

### Hierarchy
- **Title** (Semibold 600, 14px × chrome scale): the toolbar's document/folder breadcrumb — the only Semibold text in the app.
- **Chrome body** (Regular 400, 13px × chrome scale): list rows, outline entries, inspector values, and controls.
- **Label** (Regular 400, 11px × chrome scale, uppercase): sidebar section headers (`OUTLINE`, `DOCUMENT DETAILS`) and the inspector's field labels.

### Named Rules
**The One Weight-Step Rule.** The entire app uses regular weight except the toolbar title. Don't add a second emphasis weight — if something needs to stand out, change size or color, not weight.

## Layout

The document has a left and a right gutter. The outline occupies the left gutter by default; its toggle sits above that gutter. Right-clicking the toggle opens a menu to move the outline to either gutter. Document details occupy the right gutter, with their toggle at the toolbar's right edge. Both panels are independently optional, 200px rounded cards with 12px internal padding and 10px surrounding wells. If both panels are on the right, the outline sits beside the document and details remain at the outer edge. Folder mode can also show a separate, resizable file list before the left gutter; its toolbar toggle sits above that list. The document pane fills the remaining width with 12px internal padding. The toolbar is pinned above all content and never scrolls. It uses one row in wide windows, moves search and document actions to a second row below 900px, and gives each its own row below 560px. The current document title clips within its available space. Its Open menu remains available in every mode, so switching files or folders never requires returning to the welcome screen.

### Sidebar Well
The folder file list sits in a 10px `background`-colored gap along the window's left edge, top, and bottom — a "well" — rather than flush against them. A 6px invisible drag handle fills the gap on its right edge; dragging it resizes the list (180–480px) and shows a horizontal-resize cursor. The outline and document details use the same rounded card, border, and padding in 10px wells.

## Elevation & Depth

Flat by design — no `box-shadow`/blur anywhere in the system except floating menus (a soft 16px shadow). Every panel boundary is a 1px `border` color, not a shadow. Depth between panels comes from the Background → Surface → Surface Alt lightness steps, not from elevation.

### Shadow Vocabulary
- **Overlay** (dark: `rgba(0,0,0,0.22)`, offset `0 6px`, blur `16px`): dropdown menus only.

### Named Rules
**The Flat-Panel Rule.** Toolbar, sidebars, inspector, and search pill are bordered, not shadowed. A shadow appearing on a panel (as opposed to a transient overlay) is a bug, not a style choice.

## Shapes

Small, consistent corner radii: 6px on buttons and selectable rows, 7px on the "Open With" control, 8px on floating menus, 10px on all three sidebar cards (see **Sidebar Well**, above), and a full pill (999px) on the search field only. The toolbar stays square-cornered.

## Components

### Buttons (icon buttons)
- **Shape:** 6px radius, 6px padding, fixed 16px icon.
- **Default:** transparent background, `text` color icon.
- **Hover:** `surface-alt` fill.
- **Pressed:** `border` fill.
- **Active/toggled** (sidebar shown, inspector open): 16%-opacity accent-green fill, icon tinted accent green. This is the only state where an icon changes color instead of just gaining a background.

### Sidebar Rows (file list / outline entries)
- **Shape:** 6px radius, full width.
- **Default:** transparent, `text` color.
- **Hover:** `surface-alt` fill.
- **Selected:** solid accent-green fill, `on-accent` text (see The Dark-on-Green Rule).
- **Folder list:** nested folders form an indented tree and start collapsed. Each folder uses SVG disclosure and folder icons. Search results show a muted relative parent path under each filename; selecting a result opens its ancestor folders. Empty folders and searches with no matches explain the state in place of a blank list.

### Search Pill
- **Style:** `surface-alt` background, 1px `border`, 999px (full pill) radius, 6px/14px padding. A magnifying-glass icon (`text-muted`) sits inline at 14px, and the nested text input is rendered transparent so the pill reads as one shape, not an input-inside-a-box.

### "Open With" Control
- **Style:** pencil icon (`text-muted`, 14px) beside a bordered `pick_list`, 7px radius, 1px `border` (accent-green on hover/open), 6px/10px padding, 13px text. Shows the "Open With" placeholder, never a remembered previous choice — there's no single "current editor" to reflect.
- **Menu:** `surface` background, 8px radius, 1px `border`, the one shadow in the system (see Elevation & Depth). Selected-row highlight is solid accent green with `on-accent` text, matching sidebar rows.

### Inspector Panel
- **Shape:** 200px fixed card width, 10px radius, 1px border, 12px internal padding, 10px outer well, 14px row spacing.
- **Content:** an 11px `text-muted` "DOCUMENT DETAILS" section label, then label/value pairs (Name, Location, Size, Modified, Headings, Words) — each an 11px muted label over a 13px value line.

### Error Banner
- **Style:** `danger` text and border at full opacity, `danger` background at 12% opacity, 6px radius, 8px padding. The only place in the system where a semantic color (not the accent) gets a background fill.

## Do's and Don'ts

### Do:
- **Do** keep both appearances structurally identical — same spacing, same radii, same component states — differing only in the neutral ramp and accent lightness.
- **Do** use `on-accent` (`#121610`) for any text/icon on the accent-green fill, in both appearances.
- **Do** draw new icons as single-stroke inline SVG at the existing 1.75px stroke weight, tinted via the icon's own color param rather than baked into the SVG.
- **Do** reserve the pill (999px) radius for the search field; every other interactive shape uses the 6–8px step.

### Don't:
- **Don't** add a second accent color. Selection and "on" state are green; nothing else gets a persistent color fill.
- **Don't** add shadows to panels (toolbar, sidebars, inspector). Boundaries are borders; floating menus are the sanctioned exception.
- **Don't** use emoji or Unicode glyphs as icons — every glyph in the toolbar, sidebar, and lists is a drawn SVG from `src/icons.rs`.
- **Don't** draw custom traffic lights or a unified title bar. The app styles everything *below* the OS-drawn window chrome, not the chrome itself.
