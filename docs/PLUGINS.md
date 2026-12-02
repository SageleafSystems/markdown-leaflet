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
}
```

`PluginMetadata` is the plugin's identity (`id`, `name`, `version`) and the file extensions it
claims. `Send + Sync` because the registry is shared across the async tasks `Document::open`
runs on (the same object-safety style already used by `platform::opener::Opener`).

`parse` is the only responsibility modeled today. Task #69 scopes `.xit` support to read-only
rendering, so interactions (declaring clickable elements) and source-preserving edits
(translating an interaction into a text change) are **not** trait methods yet — a method
nobody implements is dead weight, and guessing their shape now would likely guess wrong. When a
future plugin needs them, extend this trait rather than inventing a second one; the obvious
shape (sketched, not implemented):

```rust
// Sketch only — not part of the trait today.
fn interactive_elements(&self, doc: &ParsedDocument) -> Vec<InteractiveElement>;
fn apply_interaction(&self, source: &str, interaction: &Interaction) -> Result<String, EditError>;
```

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

`app::view::document::render_plugin_document(elements, appearance, zoom)` is the one place
`PluginElement`/`SemanticStyle` become `iced` widgets. It is intentionally simpler than
`render_markdown`: no find-in-document or text-selection integration yet (deferred — see
"Known limitations" below), since task #69 scopes `.xit` to read-only rendering. A `Status`
run also gets a short non-color glyph (○ ◐ ✓ ✗ ?) so the five states stay distinguishable
without relying on color alone.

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
- **Interactions and source-preserving edits**: `.xit` rendering is read-only. The footer's
  `SaveStatus` and `domain::document::save`/atomic-rename infrastructure already generalize past
  the Markdown checkbox feature that introduced them, specifically so a future interactive
  plugin can reuse them instead of inventing another save path — but nothing in `plugin::xit`
  calls them yet.
- **Find-in-document and text selection** do not reach `render_plugin_document` yet; `.xit`
  documents render but are not searchable or selectable the way Markdown is. Extending
  `render_plugin_document` to accept the same `FindState`/`Selection`/`Drag` parameters
  `render_markdown` does, and giving each line a stable element id the way Markdown items get
  `document-find-{item_index}`, would close this gap without changing the plugin trait.
- **Folder stats** (`domain::folder::FolderStats`) count plugin-claimed files toward
  `total_files` but not toward a dedicated bucket the way `markdown_files`/`text_files` do;
  `DocumentKind::of` (the pure, registry-free classifier `folder.rs` uses) has no `Plugin`
  variant it can return. Add one, and thread the registry into folder stats, if per-format
  counts become worth showing.
- Task filtering, sorting, search, due-date reminders, and cross-document task aggregation are
  not implemented and are not planned as part of this architecture.
