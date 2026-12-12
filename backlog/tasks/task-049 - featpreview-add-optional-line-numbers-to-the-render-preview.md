---
id: TASK-049
title: 'feat(preview): add optional line numbers to the render preview'
status: To Do
assignee: []
created_date: '2026-12-12T08:24:08Z'
updated_date: '2026-12-12T08:26:31Z'
labels: []
dependencies:
  - TASK-048
ordinal: 56000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Readers often want a stable way to reference a spot in a rendered doc (discussing it, reporting an issue, navigating a long file), and the rendered Preview has no line anchor today. TASK-048 spec'd this out; its findings are captured here in full (the spec doc was removed — this task is now the record of them).

## Current state

"The render preview" covers two different widgets, starting from very different places:

- **Normal mode, `DocumentView::Preview`** — `app::view::document::render_markdown`. Walks `iced::widget::markdown::Item`s (one per block: heading, paragraph, list, code block, table, quote, rule, image) and lays each out as its own `Column` child. There is no per-visual-line anything here today; the finest unit is a block.
- **Edit mode** — `app::view::folder_panes::source_editor`, a plain `iced::widget::text_editor` over the raw Markdown text with syntax highlighting. `text_editor::Content` exposes `line_count()` and `lines()`, but the widget has no built-in gutter, and iced 0.14 gives no public hook into its internal scroll offset or per-visual-line layout (wrapped lines included) to paint one in sync.
- **`DocumentView::Source`** (the raw-text *view* mode, not Edit mode) already has line numbers: `ui::source_view::render_source` prints a right-aligned number before every source line, for Markdown files only — plain-text files opt out (issue #79). It is always on, not a toggle. That existing gutter is the reference point for "what a line-number gutter looks like here," but changing it is out of scope — this task is about the other two surfaces.

## Numbering unit: source line, not rendered line

The rendered Preview does not have "lines" the way a text editor does — a `List` item is one block with several bullets, a `Table` is one block with several rows, a wrapped `Paragraph` is one block that may take several screen lines depending on window width and zoom. Three ways to assign a number to a block, in increasing implementation cost:

1. **Block-start source line** (recommended): each block gets the 1-based line number of its first line in the raw source. A multi-line paragraph, list, or table shows one number, at its top. This reuses the same byte-offset bookkeeping `render_markdown` already does for `paragraph::top_level_paragraph_sources` — the source text behind each paragraph is already sliced out; getting its starting line is a matter of counting newlines up to that byte offset, once per block, while walking `items` (the loop already visits each block once).
2. **Per-table-row / per-list-item numbers**: a list of 5 items spanning source lines 10–14 shows 5 numbers, not 1. More faithful to "line numbers" but requires walking into `markdown::Item::List`/`Table` internals (whose row/item text iced's `markdown` widget does not expose publicly outside `iced_widget` — the same wall TASK-023's printing work hit for tables). Likely infeasible without a fork or a custom block renderer.
3. **Every wrapped visual line**: would need the preview's own text-layout pass (font metrics, column width, zoom) to know where iced wrapped each paragraph — expensive, and the number would shift every time the window resizes or zoom changes, which reads as noisy for a feature whose whole point is a stable reference point.

Option 1 is the only one implementable without fighting `iced::widget::markdown`'s private internals, and it already answers the main use case — referencing roughly where something is when discussing a doc or navigating a long file.

## Edit-mode feasibility

Mirroring `source_view::render_source`'s approach (a `row![number, text]` per source line) is not available here, because Edit mode's own editing surface is `iced::widget::text_editor`, which lays out and wraps the buffer itself — there's no per-line `Element` to prepend a number onto. Two paths:

- **(a) Accept visual-line drift**: paint a gutter column beside the editor sized by `Content::line_count()` and a fixed line height, same as most code editors without soft-wrap-aware gutters. This is wrong the moment a line wraps (the editor still soft-wraps by default), so numbers would drift out of alignment with the text they label — likely worse than no gutter.
- **(b) Replace or extend the editor**: turn off soft wrap if `text_editor` supports it (needs checking against 0.14's settings — not confirmed), or move Edit mode onto the same hand-rolled per-line approach `source_view` already uses (one `SelectableText` row per line, numbered, with the `text_editor`'s editing affordances layered on some other way). This is a materially bigger change — effectively replacing the edit surface — and risks regressing everything Edit mode already does well (native caret/selection handling, undo via `EditSession`, the formatting toolbar's `Action`-based insertions).

Given (a)'s correctness problem and (b)'s scope, **Edit-mode numbering is deferred out of this task** — see Scope below. It is a documented follow-up, not covered here.

## The toggle

Mirrors `config::PreviewConfig::minimap` (the existing boolean preview setting, with its own `save_minimap`/`update_minimap` TOML round-trip and a `minimap_defaults_off_and_the_toggle_keeps_other_settings` test):

- New `PreviewConfig::line_numbers: bool`.
- **Default: off.** Same rationale as the minimap default — an opt-in visual addition, not a behavior change, shouldn't surprise an existing user on upgrade.
- **Scope: a global preference**, not per-document — nothing about a single document makes line numbers more or less useful than another, and a per-document flag would need new frontmatter/metadata with no other precedent in this app (frontmatter today only carries title/doc metadata, not view preferences).
- **Where it lives**: a toolbar/menu toggle next to the existing minimap toggle (check `app::view::toolbar.rs`/`menu.rs` for the minimap's own entry and place this beside it), not buried in a settings-file edit only.

## Interaction with existing features

- **Print/PDF export** (`domain::print`, TASK-023/decision-1): the printed PDF is generated by walking the same `markdown::Item` tree, independent of the on-screen gutter. No change needed — printed output should not carry on-screen UI chrome (consistent with decision-1's "document body only"). Guard this explicitly with a test so nothing accidentally wires the gutter into the print path.
- **Minimap** (`ui::minimap`): already reserves space at the preview's right edge (`reserve_right` in `TextSetting`) and is keyed off block positions, not source lines — no interaction. A left-edge line-number gutter and the right-edge minimap don't compete for the same space.
- **Sync-scroll**: there is no editor/preview split-pane sync-scroll in this app today (Edit mode replaces the preview pane outright, it doesn't sit beside it) — not applicable.
- **Find-in-document / selection**: both already key off `BlockId`/`item_index`, not line numbers; the gutter is read-only decoration beside existing leaves and shouldn't participate in `Selection` or `FindState` at all (same as `source_view`'s numbers, which are drawn outside the `SelectableText` leaf and are not selectable).
- **Zoom** (issue #76): the gutter's text should scale with `TextSetting::zoom` the same way `source_view`'s numbers already scale with its own `zoom`, so it doesn't become mis-sized relative to the body text at non-default zoom.

## Scope

**In scope:**
- An optional line-number gutter in the rendered Preview (`DocumentView::Preview`), one number per block-start source line.
- The `PreviewConfig::line_numbers` toggle (default off, global, persisted) and its toolbar/menu control.

**Explicitly out of scope (follow-ups if wanted):**
- Edit mode numbering (see "Edit-mode feasibility" — deferred pending a decision on accepting visual-line drift or replacing the editor).
- Numbering every wrapped visual line, or every list item/table row, in the Preview.
- Changing `Source` view's existing always-on gutter.
- Click-to-jump or any other interaction on the gutter beyond display.
- Plain-text (`DocumentKind::Text`) documents — numbers follow the same Markdown-only rule issue #79 set for `Source` view, for the same reason (plain text has no "blocks" to anchor to, and showing raw line numbers there would invite confusion with Source view's own gutter).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A new PreviewConfig::line_numbers boolean setting exists, defaults to off, and round-trips through the TOML config the same way PreviewConfig::minimap does (save/update functions, a test mirroring minimap_defaults_off_and_the_toggle_keeps_other_settings)
- [ ] #2 A toolbar/menu toggle beside the existing minimap toggle turns line numbers on and off for the current session and persists the choice
- [ ] #3 With the setting on, DocumentView::Preview (render_markdown) shows a right-aligned number beside each top-level block (heading, paragraph, list, code block, table, quote, rule), equal to that block's 1-based starting line number in the raw source
- [ ] #4 A multi-line block (a wrapped paragraph, a multi-item list, a multi-row table) shows exactly one number, at its first line, not one per wrapped visual line or per sub-item/row
- [ ] #5 The gutter scales with the existing zoom setting the same way ui::source_view's own line numbers already do
- [ ] #6 The gutter is not selectable and does not participate in Selection, FindState, or the minimap's block positions
- [ ] #7 Plain-text documents (DocumentKind::Text) never show preview line numbers, consistent with issue #79's rule for Source view
- [ ] #8 Printing to PDF (domain::print) is unaffected: the exported PDF never includes the gutter
- [ ] #9 Edit mode is unchanged by this task; it is not in scope here
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add `PreviewConfig::line_numbers: bool` (default false) in `src/config/mod.rs`, with `save_line_numbers`/`update_line_numbers` mirroring `save_minimap`/`update_minimap`'s TOML round-trip, plus a test mirroring `minimap_defaults_off_and_the_toggle_keeps_other_settings`.
2. Add a toolbar/menu toggle beside the existing minimap toggle (`app::view::toolbar.rs`/`menu.rs`) wired to a new `Message` that flips the setting and persists it.
3. In `app::view::document::render_markdown`, compute each block's starting source line (1-based) while walking `items`: count newlines in `raw` up to the byte offset already available via `paragraph::top_level_paragraph_sources`/the existing per-item loop, once per block (not per wrapped visual line).
4. When `self.config.preview.line_numbers` is on and the document is Markdown (not `DocumentKind::Text`, matching issue #79's rule), prepend a right-aligned, non-selectable number beside each top-level block, scaled by `TextSetting::zoom` the same way `ui::source_view`'s numbers scale.
5. Confirm the gutter does not participate in `Selection`/`FindState`/the minimap's block positions, and does not appear in `domain::print`'s PDF output (add a test asserting the printed PDF is unaffected by the setting).
6. Tests: config round-trip, block-to-source-line mapping (including a multi-line paragraph/list/table each showing one number at their first line), zoom scaling, plain-text documents never showing numbers, print output unaffected.

Edit-mode numbering is deferred (see description's "Edit-mode feasibility") — not part of this plan.
<!-- SECTION:PLAN:END -->
