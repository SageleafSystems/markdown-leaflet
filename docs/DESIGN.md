---
name: Markdown Preview
description: A native, macOS-Finder-inspired Markdown viewer with Light, Dark, Nord, and Solarized themes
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
  resize-dark: "#FF9500"
  resize-light: "#D66B00"
  danger-dark: "#FF6B6B"
  danger-light: "#CE2B2B"
  warning-dark: "#EFBA3E"
  warning-light: "#B88307"
  file-icon-dark: "#81B8EB"
  file-icon-light: "#2E69A3"
  folder-icon-dark: "#EDBB67"
  folder-icon-light: "#9A691E"
  utility-icon-dark: "#9FC4AE"
  utility-icon-light: "#2A774B"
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
  xs: "4px"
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
    padding: "8px"
  search-pill:
    backgroundColor: "{colors.surface-alt-dark}"
    rounded: "{rounded.pill}"
    padding: "8px 12px"
---

# Design System: Markdown Preview

## Overview

**Creative North Star: "A Finder Window That Only Shows You Markdown"**

This is a native desktop app (Rust + [iced](https://iced.rs), not a web view), with a unified toolbar strip and rounded sidebar cards with 1px borders. The OS owns the window chrome. All four themes share the same layout.

The palette has four coordinated color themes: Light, Dark, Nord, and Solarized. Colors can be overridden by the config file for each theme; layout stays fixed.

**Key Characteristics:**
- Rounded, bordered sidebar cards — no shadows on persistent panels.
- Each theme's accent color marks selection and active toggle state.
- Icons are hand-drawn inline SVG line icons, one consistent stroke weight, never emoji.
- File, folder, and utility icons use separate color roles. Selected rows use `on-accent` so their icons remain legible.
- Appearance follows the OS by default, or the user can select Light, Dark, Nord, or Solarized in View. The menu persists the choice in TOML. Reload Theme applies palette edits without restarting.

## Colors

Each theme has a neutral ramp and semantic roles. The config file can override any role independently in `[theme.light]`, `[theme.dark]`, `[theme.nord]`, or `[theme.solarized]`.

### Primary
- **Accent:** Finder Green for Light and Dark, Frost Blue for Nord, and Teal for Solarized. Each accent drives selected sidebar/outline rows, active toolbar buttons, and `iced`'s built-in `primary`/`success` roles.

### Neutral
- **Background** (`#1C1C1F` dark / `#F6F6F8` light): the window's base fill, one step darker/lighter than Surface so panels read as raised-but-flat.
- **Surface** (`#252528` dark / `#FFFFFF` light): toolbar, sidebar, inspector, and outline panel fill.
- **Surface Alt** (`#2D2D30` dark / `#EDEDF1` light): hover state for list rows and the search pill's resting fill.
- **Border** (`#3B3B3F` dark / `#DBDBDE` light): the only separator the system uses — 1px, flat, between toolbar/content and around pills/menus. No shadows stand in for this role.
- **Text** (`#E6E6E8` dark / `#1A1A1E` light): primary reading color, body and row labels.
- **Text Muted** (`#8E8E93` dark / `#72727A` light): placeholder text, section labels, icon default color.
- **On Accent:** theme-specific readable text/icon color placed on top of the accent fill.
- **Resize Cue** (`#FF9500` dark / `#D66B00` light, 30% opacity): a single full-height line while hovering or dragging a resize zone.
- **File Icon** (`#81B8EB` dark / `#2E69A3` light): document and file glyphs.
- **Folder Icon** (`#EDBB67` dark / `#9A691E` light): folder glyphs.
- **Utility Icon** (`#9FC4AE` dark / `#2A774B` light): secondary utility actions such as editing.

### Named Rules
**The Dark-on-Accent Rule.** Selected rows use the `on-accent` foreground configured for the active theme.

**Selection Rule.** Accent fill marks selection and active state. Colored glyphs may appear without selection, but they remain small and semantic.

## Typography

**UI Font:** platform default UI sans-serif (resolved by iced/cosmic-text's system font lookup — no bundled font file, no custom family declared)

App chrome and navigation use `CHROME_FONT_SCALE` (currently `1.12`) in `src/app/mod.rs`; document text keeps its own renderer scale.

**Character:** Plain system UI type throughout. No display type — this is a task surface, not a marketing one.

### Hierarchy
- **Window title:** the OS title names the current document or folder; there is no in-app toolbar breadcrumb.
- **Chrome body** (Regular 400, 13px × chrome scale): list rows, outline entries, inspector values, and controls.
- **Label** (Regular 400, 11px × chrome scale, uppercase): sidebar section headers (`OUTLINE`, `DOCUMENT DETAILS`) and the inspector's field labels.

### Named Rules
**The One Weight-Step Rule.** Chrome uses regular weight; if something needs to stand out, change size or color, not weight.

## Layout

### Spacing scale

The base spacing unit is 8px (`layout/spacing.rs`: `UNIT`), with 4px (`HALF`) as the finest step; every new gap, margin, or inset is a multiple of 4px and named from that module or a constant built on it, never a bare pixel literal. Structural gaps are one unit: the well around a gutter card and the space between the preview's scrollbar and a docked right card are both 8px, so they always match. The preview text inset is 12px (1.5 units) and the space beside the scrollbar 16px (2 units). Controls share named sizes in `layout/spacing.rs`: icon buttons, pills, search, and gutter tabs pad 8px × 12px; sibling controls and icon-to-label gaps are 8px, tightly related controls 4px, and groups of related content 16px; gutter cards pad 12px. Menus and lists are the exception: their rows are deliberately dense, so each keeps its own named set (`spacing::menu`, `spacing::list`) and does not follow the grid. Menu rows are 1px apart with 6px × 8px padding in a panel padded 5px; file and folder rows are 2px apart with 4px × 8px padding and a 14px indent per level; outline rows pad 7px × 8px with a 12px indent per level. Take a menu or list size from its set, never from a literal.

The document has a left and a right gutter. The left gutter shows Files; the right gutter has permanent icon-and-label Outline and Details tabs and shows one at a time. A single toolbar button reveals or hides the right gutter without changing its tab. Ctrl+Page Up and Ctrl+Page Down cycle the right tabs and reveal the gutter. Opening a single file shows its parent folder in Files, with that file highlighted. Both gutters are resizable from 180–480px, with 12px internal padding and 8px surrounding wells. The document fills the remaining width with 12px internal padding. Below 1120px, or when the adjusted gutter widths would leave less than 420px for the preview, only the most recently activated gutter appears when both are open. Two docked gutters, once shown, hold down to 1088px before one gives way, so resizing around 1120px does not flicker. Closing the visible gutter in a window that shows only one closes the other too, so a hidden panel never appears in its place. Typing the first character in the toolbar search reveals Files; later keystrokes and clearing the field leave the panels alone. Below 720px the Files gutter, if open, becomes a mini-nav strip above the document: one horizontally scrolling row of file chips (relative path, selected chip in the accent pill) on a `surface-alt` fill with a 1px divider beneath, following the toolbar search filter. The right gutter overlays the document there so it remains reachable without squeezing the preview, and the strip stays above it. A gutter's stored width shrinks to keep 420px for the preview and returns when the window widens. All thresholds are defined once in `src/layout/breakpoint.rs`. Dragging stays continuous and preserves at least 420px for the side-by-side preview. On release, widths within 14px of an eligible 180, 220, 260, 320, 400, or 480px anchor settle there; other widths remain exact. The toolbar is pinned above all content and never scrolls. It uses one row in wide windows. Below 900px, search spans a second row while actions remain visible in the first. Below 560px, Open With joins search on the second row so the icon actions stay visible. The search field fills the width available to it in these compact layouts. Its Open control remains available in every mode. Recent entries in in-window menus use short labels so long paths do not widen the controls; the macOS system menu retains full path context. A subtle footer surface with a thin top divider shows file and heading counts on the left, and the app name and version on the right.

On macOS, the application menu bar groups About and Quit under the app name, opening and recent locations under File, panels and appearance under View, and shortcuts under Help. On Linux, compact File, View, and Help titles sit above the toolbar and open 230px floating command menus with separators, checkmarks, and shortcuts. Once a menu is open, hovering another title switches to it. Hovering Open Recent opens its submenu, which sits beside File or replaces it in windows narrower than 490px. Recent names stay on one line inside the panel. The toolbar Open control opens the same File menu. Clicking outside or pressing Escape closes the menu. Reload Theme reads the configured palette from disk; appearance choices are saved in the TOML config.

### Tooltips
Toolbar icon buttons show a hover tooltip below the control: a 6px-radius chip with a 1px `border`, `surface-alt` fill, `text` color, 4px × 8px padding, an 8px gap from the button, and a soft shadow so it reads over any content. Text is 11px × chrome scale, one line.

### Sidebar Well
The left gutter sits in a 8px `background`-colored gap along the window's left edge, top, and bottom — a "well" — rather than flush against them. An 8px full-height resize target is laid over the card's own right edge, on its inner padding, so it takes no layout width and never covers content. The target is invisible at rest but always uses the horizontal resize cursor and accepts a press. Hover or drag reveals one full-height 2px orange line, drawn on the card's outer edge and spanning the whole gutter; the cursor change and that line are the only cues. The line uses a 130ms ease-in opacity fade in both directions and remains visible through an active drag even after the pointer leaves the target. The card keeps its normal border throughout. The right gutter uses the same line and rounded card in an 8px well, with its resize target over the card's left edge. Both appearances use identical geometry.

## Elevation & Depth

Flat by design — no `box-shadow`/blur anywhere in the system except floating menus (a soft 16px shadow). Every panel boundary is a 1px `border` color, not a shadow. Depth between panels comes from the Background → Surface → Surface Alt lightness steps, not from elevation.

### Shadow Vocabulary
- **Overlay** (dark: `rgba(0,0,0,0.22)`, offset `0 6px`, blur `16px`): dropdown menus only.

### Named Rules
**The Flat-Panel Rule.** Toolbar, sidebars, inspector, and search pill are bordered, not shadowed. A shadow appearing on a panel (as opposed to a transient overlay) is a bug, not a style choice.

## Shapes

Small, consistent corner radii: 6px on buttons and selectable rows, 7px on the "Open With" control, 8px on floating menus, 10px on gutter cards (see **Sidebar Well**, above), and a full pill (999px) on the search field only. The toolbar stays square-cornered.

## Components

### Buttons (icon buttons)
- **Shape:** 6px radius, 6px padding, fixed 16px icon.
- **Default:** transparent background, with `text` or a semantic icon color.
- **Hover:** `surface-alt` fill.
- **Pressed:** `border` fill.
- **Active/toggled** (gutter shown): 16%-opacity accent-green fill, icon tinted accent green.

### Sidebar Rows (file list / outline entries)
- **Shape:** 6px radius, full width.
- **Default:** transparent, `text` color.
- **Hover:** `surface-alt` fill.
- **Pressed:** `border` fill, so the highlight never disappears between hover and selection. Every interactive control keeps a fill through hover, press and release.
- **Selected:** solid accent-green fill, `on-accent` text (see The Dark-on-Green Rule).
- **Folder list:** nested folders form an indented tree and start collapsed; the indent sits outside the highlight, which starts at the row's own icon. Each folder uses SVG disclosure and folder icons. Names and relative paths that do not fit the gutter end in an ellipsis instead of wrapping, and re-fit as the gutter is resized. Arrow Up/Down highlights visible folder and file rows; Arrow Right expands a folder, Arrow Left collapses it or moves to its parent, and Tab toggles a highlighted folder. Keyboard file movement waits 160ms before opening a preview. Search results show a muted relative parent path under each filename; selecting a result opens its ancestor folders. Empty folders and searches with no matches explain the state in place of a blank list.

### Search Pill
- **Style:** `surface-alt` background, 1px `border`, 999px (full pill) radius, 8px/12px padding. A magnifying-glass icon (`text-muted`) sits inline at 14px, and the nested text input is rendered transparent so the pill reads as one shape, not an input-inside-a-box.

### "Open With" Control
- **Style:** pencil icon (`text-muted`, 14px) beside a bordered `pick_list`, 7px radius, 1px `border` (accent-green on hover/open), 8px/12px padding, 13px text. Shows the "Open With" placeholder, never a remembered previous choice — there's no single "current editor" to reflect.
- **Menu:** `surface` background, 8px radius, 1px `border`, the one shadow in the system (see Elevation & Depth). Selected-row highlight is solid accent green with `on-accent` text, matching sidebar rows.

### Inspector Panel
- **Shape:** 220px default card width, resizable from 180–480px, 10px radius, 1px border, 12px internal padding, 8px outer well, 16px row spacing.
- **Content:** an 11px `text-muted` "DOCUMENT DETAILS" section label, then label/value pairs (Name, Location, Size, Modified, Headings, Words) — each an 11px muted label over a 13px value line.

### Error Banner
- **Style:** `danger` text and border at full opacity, `danger` background at 12% opacity, 6px radius, 8px padding. The only place in the system where a semantic color (not the accent) gets a background fill.

## Do's and Don'ts

### Do:
- **Do** keep both appearances structurally identical — same spacing, same radii, same component states — differing only in the neutral ramp and accent lightness.
- **Do** use the active theme's `on-accent` color for text/icons on selected rows.
- **Do** draw new icons as single-stroke inline SVG at the existing 1.75px stroke weight, tinted via the icon's own color param rather than baked into the SVG.
- **Do** reserve the pill (999px) radius for the search field; every other interactive shape uses the 6–8px step.

### Don't:
- **Don't** use semantic icon colors as large panel fills; they are small navigation cues.
- **Don't** add shadows to panels (toolbar, sidebars, inspector). Boundaries are borders; floating menus are the sanctioned exception.
- **Don't** use emoji or Unicode glyphs as icons — every glyph in the toolbar, sidebar, and lists is a drawn SVG from `src/ui/icons.rs`.
- **Don't** draw custom traffic lights or a unified title bar. The app styles everything *below* the OS-drawn window chrome, not the chrome itself.

## Rendered Markdown

Headings, list bullets, and ordered-list numbers use the theme `accent`; body text, links, and code keep their own colors. Line height follows the golden ratio and tracks the width of the text column: body leading is `1 + fill/φ`, where `fill` is the column width over φ⁷ em (about 60–70 characters), clamped between 1.25 and φ (1.618). Headings and code lines use that leading scaled toward 1 by φ. Back and Forward chevrons follow the sidebar toggle in the toolbar and dim, with no press action, when there is nowhere to go. Links to a Markdown file inside the open folder replace the current document; other links open in the system handler.

The preview pane has no padding at all. Its scrollbar sits on the pane's edge against the window edge, or 8 px (`RIGHT_GAP`, the same as the well) from a docked right gutter's card, rather than floating inside the pane, and the scrolled text runs under the toolbar and down to the window's bottom, so it is cut off at those edges with no gap. Only the scrolled content is inset, by 12 px on the left (`PREVIEW_INSET`) and 16 px on the right beside the scrollbar. The find bar uses the same left inset.

Images are drawn at their natural size and shrink, keeping their aspect ratio, to the width of the text column; they never scale up. Raster images get the same corner radius as the spacing unit's half; SVGs are drawn as they are. While an image decodes, a muted "Loading image…" box in the code-block surface holds its place. An image that cannot be shown (missing, outside the open folder, remote, unsupported, too large, or corrupt) becomes that same surface with its alt text and a muted one-line reason; a working image shows no caption. The alt text stays selectable and searchable either way.
