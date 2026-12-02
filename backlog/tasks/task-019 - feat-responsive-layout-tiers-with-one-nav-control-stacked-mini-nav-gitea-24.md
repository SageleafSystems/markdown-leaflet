---
id: TASK-019
title: >-
  feat: responsive layout tiers with one nav control (stacked mini-nav) (gitea
  #24)
status: To Do
assignee: []
created_date: '2026-12-02T12:31:55Z'
updated_date: '2026-12-02T16:57:27Z'
labels:
  - Kind/Feature
dependencies: []
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#24.

Draft spec, also committed as `docs/prototype/RESPONSIVE_LAYOUT.md`. Related: #5 (responsive coordination), #1 (breakpoint audit). Open questions are in section 12.

---

# Responsive layout prototype

Status: **draft v0** for issues #5 (responsive coordination) and #1 (breakpoint audit). Nothing here is implemented. Once accepted, this replaces the Layout section of `DESIGN.md` and the breakpoint table in `src/layout/breakpoint.rs`.

The wireframes are ASCII so they diff, review, and render in this app. They are schematic, not pixel-accurate: one character is about 16 px wide.

```text
Legend
[|=]   toggle Files (left)         [=|]   toggle Outline/Details (right)
(*)    selected file               [-] [+]  expanded / collapsed folder
[v] [^] nav bar collapsed / expanded
:::    preview dimmed behind a drawer or sheet
======  horizontal resize grip (stacked nav only)
```

## 1. What is wrong today

- **Five unrelated thresholds.** `breakpoint.rs` has 490 (menu), 560 and 900 (toolbar), 720 and 1120 (gutters). Each belongs to a different widget, so the shape changes at five widths that do not line up.
- **The same width renders differently.** Which gutter survives depends on which was activated last, on stored gutter widths (the 420 px preview budget), and on a 32 px hold that remembers the previous width.
- **Resizing mutates the user's choices.** Closing the visible gutter in a one-gutter window closes the other too, and a resize can hide a panel the user opened.
- **Two nav controls.** The mini-nav chip strip (below 720 px) is a second, different navigation control from the Files tree.

## 2. Principles

1. **State is the user's; placement is the layout's.** Whether Files and the right gutter are open, the right tab, and the stored widths change only through user action. Resizing the window changes only *where* a panel is drawn, never whether it is open.
2. **Placement is a pure function of width tier and the two open flags.** No recency, no stored-width budget deciding who survives. The same inputs always draw the same screen.
3. **One nav control, three presentations.** Files is always the same tree with the same filter, selection, and keyboard model. Only its location and density change (section 6).
4. **One tier table.** Toolbar, menu, Files, and the right gutter all read the same four tiers. No widget carries its own width literal.
5. **Uniform hysteresis.** Every tier boundary holds 16 px on the way back, so a window edge hovering at a boundary does not flicker.
6. **Docked panels never squeeze the preview below 420 px.** Stored widths shrink toward the 180 px floor to keep that; they return when there is room.

## 3. Tiers

| Tier | Width | Files (left) | Outline / Details (right) | Toolbar | Menu |
|------|-------|--------------|---------------------------|---------|------|
| **L** Wide | 1120 and up | Docked card | Docked card | One row | File menu cascades Open Recent |
| **M** Medium | 720 to 1119 | Docked card | Docked if Files is closed, else drawer | One row, flexible search | Cascades |
| **S** Small | 560 to 719 | Stacked mini panel above preview | Drawer over preview | Two rows | Open Recent replaces File menu |
| **XS** Tiny | below 560 | Collapsed bar, expands to mini panel | Full-width sheet over preview | Stacked: search and Open With share row two | Replaces |

Tier from width, with the 16 px hold applied when growing back: `XS < 560`, `S < 720`, `M < 1120`, else `L`. This collapses today's 490, 560, 720, 900, and 1120 into 560, 720, and 1120. The 490 and 900 thresholds go away; the toolbar's `Full` density reaches down to 720 by letting the search field flex (to be verified against the real toolbar widths).

## 4. Anatomy

Top to bottom, in every tier:

1. **Menu bar**: Linux and Windows only. macOS uses the system menu bar.
2. **Toolbar**: pinned, never scrolls. Left toggle at the left edge, right toggle at the right edge, so each toggle sits next to the panel it controls.
3. **Error banner**: when present, above the body, full width.
4. **Body**: Files, preview, right gutter, arranged by tier.
5. **Footer**: file and heading counts left; app name and version right. Version only in S, counts only in XS.

## 5. Wireframes by tier

### L: 1120 and up

Both panels docked. The preview takes the remainder and never drops under 420 px. Both cards resize from the 20 px target in the gap beside them (180 to 480 px, snapping as today).

```text
+------------------------------------------------------------------------+
| File  View  Help                                                       |
+------------------------------------------------------------------------+
| [|=] (search files....................)  [Open With v] [Open]     [=|] |
+------------------------------------------------------------------------+
| +---------------+ +--------------------------------+ +---------------+ |
| |FILES          | |PREVIEW                         | |Outline|Details| |
| |[-] docs       | |# Title                         | |Title          | |
| | (*) README.md | |xxxxxxxxxxxxxxxxxx              | | Section       | |
| | guide.md      | |xxxxxxxxxxxx                    | | Section       | |
| |[+] src        | |                                | |  Detail       | |
| |notes.md       | |## Section                      | |               | |
| |               | |xxxxxxxxxxxxxxxx                | |               | |
| |               | |xxxxxxxxxxxxxxxxxx              | |               | |
| +---------------+ +--------------------------------+ +---------------+ |
+------------------------------------------------------------------------+
| 42 files - 12 headings                           Markdown Preview v0.x |
+------------------------------------------------------------------------+
```

Both closed: the preview fills the body.

```text
+------------------------------------------------------------------------+
| [|=] (search files....................)  [Open With v] [Open]     [=|] |
+------------------------------------------------------------------------+
| +--------------------------------------------------------------------+ |
| |PREVIEW                                                             | |
| |# Title                                                             | |
| |xxxxxxxxxxxxxxxxxx                                                  | |
| |xxxxxxxxxxxx                                                        | |
| +--------------------------------------------------------------------+ |
+------------------------------------------------------------------------+
| 42 files - 12 headings                           Markdown Preview v0.x |
+------------------------------------------------------------------------+
```

### M: 720 to 1119

One docked panel at most. **Files has priority** over the right gutter for the docked slot.

**M-a.** Files open, right closed: Files docked.

```text
+--------------------------------------------------------+
| [|=] (search........)  [Open With v] [Open]      [=|]  |
+--------------------------------------------------------+
| +---------------+ +----------------------------------+ |
| |FILES          | |PREVIEW                           | |
| |[-] docs       | |# Title                           | |
| | (*) README.md | |xxxxxxxxxxxxxxxxxx                | |
| | guide.md      | |xxxxxxxxxxxx                      | |
| |[+] src        | |                                  | |
| |notes.md       | |## Section                        | |
| |               | |xxxxxxxxxxxxxxxx                  | |
| |               | |xxxxxxxxxxxxxxxxxx                | |
| +---------------+ +----------------------------------+ |
+--------------------------------------------------------+
| 42 files - 12 headings           Markdown Preview v0.x |
+--------------------------------------------------------+
```

**M-b.** Both open: Files stays docked and the right gutter becomes a drawer over the preview's right edge, 320 px or the preview width minus 40 px, whichever is smaller. The dimmed preview to its left is a click target that closes the drawer. Esc also closes it. Neither action touches the Files flag.

```text
+--------------------------------------------------------+
| [|=] (search........)  [Open With v] [Open]      [=|]  |
+--------------------------------------------------------+
| +---------------+ +----------------+-----------------+ |
| |FILES          | |PREVIEW:::::::::|Outline|Details  | |
| |[-] docs       | |::::::::::::::::|Title            | |
| | (*) README.md | |::::::::::::::::| Section         | |
| | guide.md      | |::::::::::::::::| Section         | |
| |[+] src        | |::::::::::::::::|  Detail         | |
| |notes.md       | |::::::::::::::::|                 | |
| |               | |::::::::::::::::|                 | |
| |               | |::::::::::::::::|                 | |
| +---------------+ +----------------+-----------------+ |
+--------------------------------------------------------+
| 42 files - 12 headings           Markdown Preview v0.x |
+--------------------------------------------------------+
```

**M-c.** Files closed, right open: the right gutter docks, because the slot is free.

```text
+--------------------------------------------------------+
| [|=] (search........)  [Open With v] [Open]      [=|]  |
+--------------------------------------------------------+
| +----------------------------------+ +---------------+ |
| |PREVIEW                           | |Outline|Details| |
| |# Title                           | |Title          | |
| |xxxxxxxxxxxxxxxxxx                | | Section       | |
| |xxxxxxxxxxxx                      | | Section       | |
| |                                  | |  Detail       | |
| |## Section                        | |               | |
| |xxxxxxxxxxxxxxxx                  | |               | |
| |xxxxxxxxxxxxxxxxxx                | |               | |
| +----------------------------------+ +---------------+ |
+--------------------------------------------------------+
| 42 files - 12 headings           Markdown Preview v0.x |
+--------------------------------------------------------+
```

### S: 560 to 719

Files leaves the side and **stacks above the preview** as the mini nav. The right gutter is a drawer over the preview; the nav stays visible above it.

**S-a.** Files open, right closed. The nav shows about four rows by default, with its own filter field in the header. A horizontal grip below it resizes its height (see section 6). When Files is closed the nav row disappears and the preview takes the space.

```text
+----------------------------------------+
| [|=]  [Open With v]  [Open]       [=|] |
| (search..............................) |
+----------------------------------------+
| +------------------------------------+ |
| |FILES  (filter...)                  | |
| |[-] docs                            | |
| | (*) README.md                      | |
| | guide.md                           | |
| +------------------------------------+ |
|              ======                    |
+----------------------------------------+
| +------------------------------------+ |
| |PREVIEW                             | |
| |# Title                             | |
| |xxxxxxxxxxxxxxxxxx                  | |
| |xxxxxxxxxxxx                        | |
| |                                    | |
| +------------------------------------+ |
+----------------------------------------+
| 42 files - 12 headings            v0.x |
+----------------------------------------+
```

**S-b.** Right gutter open as a drawer.

```text
+----------------------------------------+
| [|=]  [Open With v]  [Open]       [=|] |
| (search..............................) |
+----------------------------------------+
| +------------------------------------+ |
| |FILES  (filter...)                  | |
| |[-] docs                            | |
| | (*) README.md                      | |
| | guide.md                           | |
| +------------------------------------+ |
|              ======                    |
+----------------------------------------+
| +-------------+----------------------+ |
| |PREVIEW::::::|Outline|Details       | |
| |:::::::::::::|Title                 | |
| |:::::::::::::| Section              | |
| |:::::::::::::| Section              | |
| |:::::::::::::|  Detail              | |
| +-------------+----------------------+ |
+----------------------------------------+
| 42 files - 12 headings                 |
+----------------------------------------+
```

### XS: below 560

The nav collapses to a **one-line bar** showing the current file. The chevron expands it in place into the same mini panel. The right gutter becomes a full-width sheet with an explicit close control.

**XS-a.** Nav collapsed. This is the resting state.

```text
+--------------------------+
| [|=]  [Open]       [=|]  |
| (search.....) [With v]   |
+--------------------------+
| [v] (*) README.md        |
+--------------------------+
| +----------------------+ |
| |PREVIEW               | |
| |# Title               | |
| |xxxxxxxxxxxxxxxxxx    | |
| |xxxxxxxxxxxx          | |
| |                      | |
| |## Section            | |
| |xxxxxxxxxxxxxxxx      | |
| +----------------------+ |
+--------------------------+
| 42 files - 12 headings   |
+--------------------------+
```

**XS-b.** Nav expanded. Choosing a file opens it and collapses the bar again.

```text
+--------------------------+
| [|=]  [Open]       [=|]  |
| (search.....) [With v]   |
+--------------------------+
| [^] (*) README.md        |
+--------------------------+
| +----------------------+ |
| |FILES                 | |
| |[-] docs              | |
| | (*) README.md        | |
| | guide.md             | |
| +----------------------+ |
+--------------------------+
| +----------------------+ |
| |PREVIEW               | |
| |# Title               | |
| +----------------------+ |
+--------------------------+
| 42 files - 12 headings   |
+--------------------------+
```

**XS-c.** Right gutter as a sheet.

```text
+--------------------------+
| [|=]  [Open]       [=|]  |
| (search.....) [With v]   |
+--------------------------+
| [v] (*) README.md        |
+--------------------------+
| +----------------------+ |
| |Outline|Details   [x] | |
| |Title                 | |
| | Section              | |
| | Section              | |
| |  Detail              | |
| |                      | |
| |                      | |
| +----------------------+ |
+--------------------------+
| 42 files - 12 headings   |
+--------------------------+
```

### Welcome (no folder or file)

One centered column in every tier. Recents are capped at `min(420 px, width - 32 px)` and no panel toggles do anything until a folder is open.

```text
+------------------------------------------------------------------------+
| [|=] (search files....................)  [Open With v] [Open]     [=|] |
+------------------------------------------------------------------------+
|                                                                        |
|                                                                        |
|                             [ file icon ]                              |
|             Open a Markdown file or folder to get started.             |
|                                                                        |
|                  [ Open File... ]  [ Open Folder... ]                  |
|                                                                        |
|                                 RECENT                                 |
|                       notes/        ~/code/notes                       |
|                      spec.md       ~/code/spec.md                      |
+------------------------------------------------------------------------+
| 42 files - 12 headings                           Markdown Preview v0.x |
+------------------------------------------------------------------------+
```

```text
+--------------------------+
| [|=]  [Open]       [=|]  |
| (search.....) [With v]   |
+--------------------------+
|                          |
|      [ file icon ]       |
|     Open a Markdown      |
|     file or folder.      |
|                          |
|     [ Open File... ]     |
|    [ Open Folder... ]    |
|                          |
|          RECENT          |
|          notes/          |
|         spec.md          |
+--------------------------+
| 42 files - 12 headings   |
+--------------------------+
```

## 6. The nav control: three presentations

| | Docked card | Stacked mini panel | Collapsed bar |
|---|---|---|---|
| Used in | L, M | S, and XS when expanded | XS resting |
| Position | Left of preview | Above preview, full width | Above preview, full width |
| Width | 180 to 480 px, snaps to 180, 220, 260, 320, 400, 480 | Full width less the side margin | Full width less the side margin |
| Height | Full body height | Default 4 rows; resize 96 to 50% of body height; snap anchors 96, 144, 208, 288 px | One row |
| Resize handle | Vertical, 20 px target beside the card | Horizontal grip below the panel, 20 px target | None |
| Filter | Toolbar search reveals Files | Own filter field in the header, same query as the toolbar search | Typing in the toolbar search expands the bar |
| Row density | Standard | Compact (smaller vertical padding; same tree, same icons) | One row: current file path, ellipsized from the left |
| Tree behavior | Collapsed by default; Arrow, Tab keys as today | Identical | Chevron toggles; Arrow Down also expands |
| After choosing a file | Stays | Stays | Collapses |

The mini panel is the docked card turned on its side, not a new widget. It is the same view function given a different `Presentation`.

## 7. Placement matrix

`Docked` = beside the preview. `Stacked` = above the preview. `Drawer` and `Sheet` = over the preview. `Bar` = collapsed nav bar. A closed panel is `Hidden` and takes no space.

| Tier | Files | Right | Files placement | Right placement |
|------|-------|-------|-----------------|-----------------|
| L | open | open | Docked | Docked |
| L | open | closed | Docked | Hidden |
| L | closed | open | Hidden | Docked |
| M | open | open | Docked | **Drawer** |
| M | open | closed | Docked | Hidden |
| M | closed | open | Hidden | **Docked** |
| S | open | open | Stacked | Drawer |
| S | open | closed | Stacked | Hidden |
| S | closed | open | Hidden | Drawer |
| XS | open | open | Bar (expanded on demand) | Sheet |
| XS | open | closed | Bar | Hidden |
| XS | closed | open | Hidden | Sheet |

Open flags are the same on both sides of every tier boundary. The only thing that changes is the placement column.

## 8. Toolbar and menu by tier

| Tier | Toolbar | Footer | Menu |
|------|---------|--------|------|
| L | One row: left toggle, search (fixed 280 px), Open With, Open, right toggle | Counts, app name, version | Cascading Open Recent |
| M | One row: same controls, search flexes between 160 and 280 px | Same | Cascading |
| S | Row 1: left toggle, Open With, Open, right toggle. Row 2: search, full width | Counts, version | Open Recent replaces File |
| XS | Row 1: left toggle, Open, right toggle. Row 2: search and Open With | Counts only | Replaces |

## 9. Scenario catalogue

Each scenario states the intended behavior in all tiers. Rows marked **new** change today's behavior.

| # | Scenario | Behavior |
|---|----------|----------|
| 1 | Launch with no folder | Welcome column (section 5). Panel toggles disabled. |
| 2 | Open a folder | Files opens in the tier's presentation. No file is selected, so the preview shows an empty-state message. |
| 3 | Open a single file | Files shows the parent folder with the file highlighted. Same presentation rules. |
| 4 | Select a file | Preview renders it. XS collapses the bar; other tiers keep the nav as is. |
| 5 | Toolbar search, first character | Files opens if closed (a user-initiated state change) and applies the filter. Later keystrokes and clearing leave panel state alone. |
| 6 | Search with no results | Empty-state text in the nav, in every presentation. |
| 7 | Toggle left | Flips the Files flag. Placement follows the matrix. |
| 8 | Toggle right | Flips the right flag. A tab cycle (Ctrl+Page Up/Down) also opens it. |
| 9 | Right drawer open, user clicks the dimmed preview or presses Esc | Drawer closes. **New:** this sets the right flag to closed, same as toggling it. |
| 10 | Window grows from M to L with both panels open | Right drawer becomes a docked card. **New:** Files does not move or reset. |
| 11 | Window shrinks from L to M with both panels open | Right card becomes a drawer. **New:** neither flag changes, and Files keeps its docked width. |
| 12 | Window shrinks from M to S | Files moves from the side to above the preview. Selection, filter text, scroll position, and expanded folders carry over. |
| 13 | Window shrinks into XS with Files open | Nav becomes the collapsed bar. The expanded or collapsed state is remembered per session. |
| 14 | Drag a docked resize handle | As today, continuous, snapping on release. Handle is absent when the panel is not docked. |
| 15 | Window resizes during a drag | The drag stays within the 420 px preview budget. A drag in progress at a tier change ends. |
| 16 | Error banner | Sits above the body at full width in every tier. |
| 17 | Linux menu open | Floating menu over everything. Width clamps to the viewport. |
| 18 | Dialog (About) | Centered, `min(420, width - 32)` wide. |
| 19 | Long names | Single line with ellipsis, re-fit on resize. Applies to all three presentations. |
| 20 | Window narrower than 360 px | Out of scope; recommend a 360 px minimum window width. |

## 10. Transitions and stability

- `tier = f(width)` with a uniform 16 px hold when growing back across any boundary. This is the only hysteresis.
- Stored widths (Files, right) survive every tier change. Only the effective docked width is clamped, to protect the 420 px preview, and it returns when the window widens.
- Drawers and sheets are placement, so closing one by Esc or by clicking away sets the flag. A drawer that disappears because of a tier change is *not* closed; it docks.
- No placement change may move focus, scroll position, or the selected file.

## 11. Deprecations

- `mini_nav` and `theme::mini_nav_panel`: the file-chip strip. Replaced by the Stacked and Bar presentations of the one nav control.
- The `Compact`, `Medium`, `Wide` meaning of `Breakpoint`: replaced by `Tier { Xs, S, M, L }` and a `Placement` per panel.
- `TWO_GUTTERS_FROM`, `TWO_GUTTERS_HOLD`, and the `two_gutters` field in `Viewport`: replaced by the uniform 16 px hold.
- "Most recently activated gutter wins" and "closing the visible gutter closes the other": removed.
- `OVERLAY_BELOW` for Files: Files no longer overlays. Only the right gutter uses a drawer.
- `MENU_REPLACE_BELOW` (490) and `TOOLBAR_TWO_ROW_BELOW` (900): merged into the tier table.

## 12. Open questions

1. **M with both open.** This draft docks Files and drawers the right gutter. The alternative is to drawer the right gutter in M *always*, which is simpler to explain but wastes the free slot when Files is closed. Which one?
2. **Nav resize in S.** Is a draggable height grip worth the complexity, or should the stacked nav have a fixed height with an expand control like XS?
3. **Tier boundaries.** 560, 720, and 1120 come from today's code. Do you want a different set, for example 600, 900, 1280?
4. **XS expanded nav.** Should it push the preview down (as drawn) or overlay it like the right sheet?
5. **Right gutter in S.** Drawer over the preview (as drawn), or stacked below the nav like Files?
6. **Minimum window width.** Set 360 px as a real minimum in the window settings?
7. **Reading width.** In L with both panels closed, should the preview cap its text column (for example 80 characters) and center?

## 13. Next steps

1. Settle section 12.
2. Turn sections 3, 6, 7, and 9 into unit tests: tier from width with hold, placement matrix, scenario transitions. These need no UI.
3. Replace `Breakpoint`, `Viewport`, and the gutter budget with `Tier` and `Placement` in `src/layout/`.
4. Add the `Presentation` parameter to the Files view; delete `mini_nav`.
5. Update `DESIGN.md` and `ARCHITECTURE.md`, then verify by hand at 1400, 1120, 1100, 900, 720, 700, 560, 540, and 400 px on macOS and Linux.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: read docs/prototype/RESPONSIVE_LAYOUT.md and resolve its open questions (section 12) before implementation
- [ ] #2 Layout tier/placement logic (tier from width with hysteresis, placement matrix) is unit-testable with no UI
<!-- AC:END -->
