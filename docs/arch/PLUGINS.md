# Plugin architecture

Added for task #69 (gitea #69), which asked for a file-format extension boundary and a first
reference implementation for `.xit` ([x]it!](https://xit.jotaen.net)) task files. This document
is the architecture specification deliverable the task asked for.

## Goals and non-goals

A plugin lets the application support a file format it does not know about natively, without
coupling that format's parsing or rendering into the core. Two decisions shape everything below:

1. **Plugins do not own UI.** A plugin parses source text into host-defined, semantically-styled
   data (`ParsedDocument`). Only the host (`app/view/document.rs`) turns that into `iced`
   widgets. A plugin never sees a theme color, a widget, or an `iced` type.
2. **Plugins are statically registered**, not dynamically loaded. `.xit` support is built into
   this binary, using the same `DocumentPlugin` trait a future plugin would use. Dynamic
   loading, WASM, third-party plugins, and a plugin marketplace/enable-UI are explicitly out of
   scope (task #69 §8) — nothing below should be read as a step toward them.

## The trait

```rust
pub trait DocumentPlugin: Send + Sync {
    fn metadata(&self) -> &PluginMetadata;
    fn parse(&self, source: &str) -> ParsedDocument;

    // Both default to `None`: a plugin opts in by overriding one, not by implementing a
    // separate "interactive" trait.
    fn cycle_status(&self, source: &str, range: Range<usize>) -> Option<(Range<usize>, String)> { None }
    fn set_status(&self, source: &str, range: Range<usize>, status: StatusKind) -> Option<(Range<usize>, String)> { None }
}
```

`PluginMetadata` is the plugin's identity (`id`, `name`, `version`) and the file extensions it
claims. `Send + Sync` because the registry is shared across the async tasks `Document::open`
runs on (the same object-safety style already used by `platform::opener::Opener`).

`parse` is the only responsibility every plugin must implement. `cycle_status`/`set_status` are
the one interaction task #69 ended up in scope for: a left click on a status run cycles it to
the plugin's next status, and a right-click menu sets one directly. Both take the clicked run's
own byte `Range<usize>` (from the `PluginElement::Run` the host clicked) and return the range to
replace in `source` together with its replacement text — the plugin decides what "next" and
"set to X" mean and how the edit is spelled; the host only splices the returned range into
`raw` and reparses. Returning `None` means "nothing to do here" (not a status run, or this
plugin has no notion of status at all), which is also the default, so a plugin that implements
only `parse` needs to override nothing.

A plugin that needs a different kind of interaction (not a status cycle) extends this trait with
another method in the same style, rather than introducing a second trait — `docs/arch/PLUGINS.md`'s
job is to keep that extension point in one place as it grows, not to predict its final shape.

Error handling: `parse` never fails outright (no `Result`). Anything the parser cannot make
sense of becomes an `Invalid`-styled run plus a `Diagnostic` in the same `ParsedDocument`, so one
malformed line never blocks the rest of the document from rendering — this mirrors how a
malformed Markdown frontmatter block degrades today (`domain/frontmatter.rs`) rather than
introducing a new error-handling convention.

## The data a plugin returns

`plugin::document` defines the host-neutral shapes:

- `ParsedDocument { elements: Vec<PluginElement>, diagnostics: Vec<Diagnostic> }`
- `PluginElement`: `Run { text, style: SemanticStyle, range }`, `LineBreak`, or
  `GroupHeading { text, range }`. Every element with text carries the byte `Range<usize>` it
  came from in the plugin's input, so a future source-preserving edit can map a rendered
  element back to the exact span to replace, without re-deriving offsets.
- `SemanticStyle`: a format-agnostic styling *intent* — `Body`, `Status(StatusKind)`,
  `Priority(u8)`, `TagName`, `TagValue`, `DueDate`, `GroupHeading`, `Muted`, `Invalid`. A plugin
  never names a color; the host resolves each variant to a theme color
  (`app::view::document::render_plugin_document`, via `ui::theme::colors`), so switching themes
  or palettes needs no plugin change.

## Registry and resolution

`plugin::PluginRegistry` holds `Arc<dyn DocumentPlugin>`s and resolves a path by matching its
extension (case-insensitive) against each plugin's `PluginMetadata::extensions`.
`PluginRegistry::with_builtins()` is the registry the app actually runs with; adding another
built-in plugin means one more `registry.register(Arc::new(MyPlugin))` call there.

`domain::document::Document::open(path)` consults `plugin::default_registry()` (a
`OnceLock`-backed static holding `with_builtins()`) before falling back to the existing
Markdown/Text handling — so a file no plugin claims renders exactly as it did before this task
(task #69 §1 "Fall back to the application's existing behavior for unsupported formats"). Tests
that want the old behavior regardless of extension use `Document::open_with_registry(path,
&PluginRegistry::empty())` instead of changing the default.

`domain::walk::ScanRules::lists` also consults the default registry, so a plugin-claimed file
(like `.xit`) shows up in folder scans unconditionally — unlike `.txt`, which is only listed when
"Show Text Files" is on, a plugin format is not an opt-in display mode.

## Lifecycle

- **Registration**: at process start, the first call to `plugin::default_registry()` builds the
  static registry once.
- **Resolution**: `Document::open` resolves a plugin per file, at open and at every live-reload
  reparse (`domain::document::Document` carries no extra plugin handle between opens — a fresh
  `parse` call on the new source each time, the same way Markdown reparses on reload).
  Document-specific resources: none are kept today beyond the `ParsedDocument` itself; a future
  plugin that needs per-document state would own it inside its own `DocumentPlugin`
  implementation (e.g. behind a `Mutex` keyed by path), not inside `domain::document::Document`.
- **Release**: nothing to release explicitly — `ParsedDocument` is dropped with the `Document`
  when another file is opened.

## Rendering

`app::view::document::render_plugin_document(elements, appearance, zoom, selection, drag)` is the
one place `PluginElement`/`SemanticStyle` become `iced` widgets, in the bundled monospace face
(`ui::fonts::mono`) — a plain-text task format keeps its columns aligned better in a monospace
face than in the proportional body font Markdown uses. It splits `elements` into lines on
`LineBreak` (`plugin_lines`) and renders each as one row: a `Status` run becomes a single
clickable control — its glyph (○ ◐ ✓ ✗ ?, so the five states stay distinguishable without
relying on color alone) *and* its `[c]` bracket text together, wrapped in
`ui::anchor_area::AnchorArea` twice (once for a left press → `PluginStatusCycled`, once for a
right press → `PluginStatusMenuRequested`) — so a click lands the same way whether it's on the
glyph or anywhere inside the brackets, matching how a checkbox control is clicked elsewhere in
the app. Everything else on the line (priority, tags, due date, description) becomes one
`ui::selectable_text::SelectableText` leaf — the same widget `ui::source_view` wraps raw source
lines in — keyed by a `BlockId{item: <line>, leaf: 0}` (`plugin_leaf_texts` is the matching
leaf-text function `State::refresh_selection` reads back for copy/Select All), so it drags,
double/triple-clicks and copies through `domain::selection`'s existing machinery with no new
selection code; `ui::syntax::slice` paints the selection highlight the same way it already does
for Markdown and Source. The `[c]` bracket text itself is deliberately *not* part of any
selectable span — it is a control, not prose, so it is never part of what gets selected or
copied, only clicked.

Deliberately still simpler than `render_markdown` in one respect: no find-in-document
integration yet (see "Known limitations" below).

## Interactions and persistence

Clicking a status run goes `Message::PluginStatusCycled`/`PluginStatusSet` →
`State::update_tasks` (`app/update/tasks.rs`, which now covers both Markdown checkbox toggles
and plugin status edits under one module, since the save path is identical) →
`domain::document::Document::cycle_plugin_status`/`set_plugin_status`, which resolve the
document's plugin from the registry, call its `cycle_status`/`set_status`, splice the
returned edit into `raw`, and reparse so `Document::plugin` stays in sync — the same "flip it
in memory, then write" shape `Document::toggle_task` already used for Markdown. Saving reuses
`State::spawn_save`/`document_saved` exactly: write-in-flight coalescing, `SaveStatus`, and the
footer feedback are all format-agnostic already, so no new save path was needed. A read-only
file is rejected the same way, before any edit is attempted.

The right-click menu is built by `app::update::context_menu::plugin_status_entries`, one entry
per `StatusKind` with the current one checked, reusing the existing `ContextEntry`/`ContextMenu`
machinery (the same one `OpenFileOrFolderDropdown` and friends use) rather than a new menu type.

## The `.xit` plugin

`plugin::xit` implements `DocumentPlugin` for the [x]it! format
([Specification v1.1](https://github.com/jotaen/xit/blob/main/Specification.md)). `xit::parser`
is a hand-written, line-oriented scanner (no new crate dependency; `chrono`, already a
dependency, validates due dates) covering:

- the five status checkboxes (`[ ]` `[@]` `[x]` `[~]` `[?]`)
- priority markers (`!`/`!!`/`!!!`, with `.` padding on one side only, per spec)
- tags (`#name`, `#name=value`, quoted values, an unterminated quote treated as an absent value
  rather than invalid, per spec)
- due dates (`-> ` followed by a day/week/month/quarter/year pattern, validated against the
  Gregorian calendar)
- blank-line-separated groups with an optional title heading
- four-space-indented multiline continuation lines
- anything else: preserved verbatim as `Invalid`, with a `Diagnostic`, never silently
  reinterpreted as a valid task

`xit::parser::{cycle_status, set_status}` implement the trait's two interaction methods: both
read and write only the three-byte `[c]` checkbox itself (the single source both `checkbox`
parsing and these two functions read the status-character mapping from, so parsing and editing
can't drift apart), never touching the rest of the line. Cycling order is Open → Ongoing →
Checked → Obsolete → In question → Open.

Fixtures live in `tests/fixtures/xit/`; parser tests are inline `#[cfg(test)] mod tests` in
`xit/parser.rs`, matching this repo's existing test convention.

## Adding another built-in plugin

1. Create `src/plugin/<name>/` with a `<Name>Plugin` implementing `DocumentPlugin`, a `parse`
   function (its own submodule if non-trivial, as `xit::parser` does), and inline tests plus
   fixtures under `tests/fixtures/<name>/`.
2. Register it in `plugin::registry::PluginRegistry::with_builtins`.
3. If its rendering needs a `SemanticStyle` variant `.xit` doesn't, add one to
   `plugin::document::SemanticStyle` and map it to a theme color in
   `app::view::document::render_plugin_document`.
4. Nothing else changes: `Document::open`, `ScanRules::lists`, and the Preview/Source dispatch
   in `app/view/folder_panes.rs` all go through the registry already.

## Known limitations / deferred (see task #69 §8)

- **Dynamic loading** (shared libraries, WASM, third-party plugins, a marketplace or
  enable/disable UI): not implemented. Every plugin ships inside this binary.
- **Source-preserving edits beyond a status change** (editing a tag, a due date, or a
  description's text) are not implemented — only `cycle_status`/`set_status` exist on the
  trait. A future edit would follow the same shape: a trait method taking a `Range<usize>` and
  returning a replacement, applied the way `Document::edit_plugin_status` applies these.
- **Find-in-document** does not reach `render_plugin_document` yet; text selection and copy do
  (see "Rendering" above). Threading `FindState` through the same way `render_markdown` and
  `ui::source_view::render_source` do, and giving each line a stable element id the way Markdown
  items get `document-find-{item_index}`, would close this gap without changing the plugin
  trait — `ui::syntax::slice` already accepts a find query and active-match index alongside the
  selection range it's given today.
- **Folder stats** (`domain::folder::FolderStats`) count plugin-claimed files toward
  `total_files` but not toward a dedicated bucket the way `markdown_files`/`text_files` do;
  `DocumentKind::of` (the pure, registry-free classifier `folder.rs` uses) has no `Plugin`
  variant it can return. Add one, and thread the registry into folder stats, if per-format
  counts become worth showing.
- Task filtering, sorting, search, due-date reminders, and cross-document task aggregation are
  not implemented and are not planned as part of this architecture.
