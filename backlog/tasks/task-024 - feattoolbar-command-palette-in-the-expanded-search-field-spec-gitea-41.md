---
id: TASK-024
title: 'feat(toolbar): command palette in the expanded search field (spec) (gitea #41)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:59Z'
updated_date: '2026-12-02T16:57:27Z'
labels:
  - Kind/Feature
dependencies: []
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#41.

Follow-up to #14. The toolbar search field now expands, animated, when focused: it grows over the room to its left while the open document's name (shown opposite it) shrinks to a third of its width. That expanded field is the seed for a **command palette**. This is a brief draft spec for review; nothing here is built.

## Goal
One keyboard-first entry point for finding files and running commands, so most actions need no mouse and no menu hunting.

## Entry and dismissal
- Focus: click the field, or a keybinding (the existing focus-search command; propose `⌘K` / `Ctrl+K` as the palette's own chord, kept in `domain::keymap` like every shortcut).
- Dismiss: `Esc` clears the query first, then blurs and collapses the field. Clicking elsewhere blurs it. Running a result closes it.
- Focus already drives the expansion (`Message::SearchFocused`), so the palette is "the expanded state plus a results panel".

## Modes, chosen by the first character
| Prefix | Mode | Searches |
| --- | --- | --- |
| none | Files (today's behavior) | file names in the open folder; narrows the nav list as now |
| `/` | Commands | every `keymap::Command` and menu action, by name, with its chord shown |
| `#` | Headings | the open document's outline; Enter scrolls to it |
| `>` | reserved | later: actions on the current file (rename, reveal, copy path) |
| `?` | Help | lists the prefixes above |

Slash commands take arguments after the name, e.g. `/theme dark`, `/font serif`, `/open ~/notes`. A command declares its argument kind (none, choice list, path) so the palette can complete it.

## Results panel
- A dropdown panel directly beneath the field, in the existing menu style (`surface`, 8px radius, 1px `border`, the sanctioned shadow), as wide as the expanded field, rows from `view/menu_list.rs`.
- Row: icon, name, muted detail (path, or description), right-aligned chord. Selected row uses the accent fill like the nav.
- `↑`/`↓` move, `Enter` runs, `Tab` completes the highlighted name or argument, `⌘1…9` runs the Nth. Empty query in a prefix mode shows that mode's full list.
- Opens with the same ~180ms motion language as the rest of the chrome (see DESIGN.md → Motion); no per-row animation.

## Architecture
- `domain/palette.rs` (pure, no `iced`): `Entry { id, title, detail, command, args }`, a registry built from `keymap::defaults()` plus menu actions (so a new command appears in the palette, menus, tooltips, and Help from one table), and `rank(query, entries) -> Vec<Match>`: subsequence/fuzzy match, prefix and word-start bonuses, recency boost. Fully unit-testable.
- `State::palette: Option<PaletteState { query, mode, selected }>`; `Message::Palette*` handled in `app/update/palette.rs`; view in `app/view/palette.rs`. Running an entry re-dispatches its `Message` through `State::update`, as `ContextMenuPick` does.
- Keyboard: a new `Scope::Palette` in `keymap`, innermost, so arrows and Enter resolve there while it is open.
- The toolbar's `TitleSearch` slot, `FocusWatch`, and `search_expand` already exist; the palette replaces the search field's role as the thing that expands.

## Phasing
1. Panel + Files mode: results listed under the field (today's nav filtering stays); arrow/Enter navigation.
2. Commands mode (`/`): registry from the keymap, fuzzy ranking, chords shown.
3. Headings mode (`#`) and argument completion for slash commands.
4. Recency/frecency, user-defined aliases in the TOML config.

## Open questions
1. Should Files mode keep filtering the nav list in place, or show results only in the panel?
2. Palette chord: reuse the focus-search key, or a separate `⌘K`/`⌘⇧P`?
3. Compact windows (below 900px) have no title slot; the panel could open full-width under the second toolbar row.
4. Scope of slash commands in v1: only existing menu actions, or also new ones (`/goto <line>`, `/export`)?
5. Accessibility: announce selection changes; make sure focus never leaves the field while the panel is open.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: resolve the spec's open questions (palette chord, Files-mode filtering behavior, compact-window layout, v1 slash-command scope, accessibility) before implementation
- [ ] #2 Phase 1 (panel + Files mode with arrow/Enter navigation) is a reasonable first increment per the spec's phasing
<!-- AC:END -->
