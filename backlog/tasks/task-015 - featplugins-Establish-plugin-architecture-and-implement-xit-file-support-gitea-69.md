---
id: TASK-015
title: >-
  feat(plugins): Establish plugin architecture and implement [x]it! file support
  (gitea #69)
status: In Progress
assignee:
  - '@sean'
created_date: '2026-12-02T12:31:52Z'
updated_date: '2026-12-02T17:58:42Z'
labels: []
dependencies: []
type: feature
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#69.

This is a good opportunity to establish a plugin architecture without overengineering it. I'd design the system around **file-format extensions**, with `.xit` as the first reference implementation.

I reviewed the official [\[x\]it! website](https://xit.jotaen.net) and [syntax guide](https://xit.jotaen.net/syntax-guide). The format is a particularly good candidate because it supports task statuses, priorities, tags, due dates, multiline descriptions, and task groups.&#x20;

I'd make two architectural decisions:

1. **Plugins should not own the application UI.** They should provide parsed content, semantic styling, and optional interactions that the host application renders.
2. **The first plugin should be built into the Rust application**, using the same interface future plugins will use. Dynamic loading and third-party plugins can come later.

That gives you a real extension boundary without prematurely committing to WASM, dynamic libraries, scripting runtimes, or an unstable external plugin API.

## feat(plugins): Establish plugin architecture and implement [x]it! file support

### Objective

Investigate, design, and implement an extensible plugin architecture for the Rust Markdown application.

The architecture should allow the application to support additional file formats and document-specific capabilities without tightly coupling their parsing, rendering, and interaction logic to the core application.

The first plugin will provide syntax-aware, colorized rendering of `.xit` files using the [x]it! plain-text task format.

**References**

- Website: [https://xit.jotaen.net/](https://xit.jotaen.net/)
- Syntax guide: [https://xit.jotaen.net/syntax-guide](https://xit.jotaen.net/syntax-guide)
- Specification: [https://github.com/jotaen/xit/blob/main/Specification.md](https://github.com/jotaen/xit/blob/main/Specification.md)

### 1. Plugin architecture

Design a lightweight, Rust-native plugin system with clearly defined extension points.

**Core requirements**

- Define a common plugin interface using Rust traits.
- Support plugin registration and discovery through a central registry.
- Allow plugins to declare supported file extensions and format identifiers.
- Select the appropriate plugin when opening a supported file.
- Fall back to the application's existing behavior for unsupported formats.
- Keep plugin-specific parsing and rendering logic separate from the application core.
- Allow plugins to expose capabilities without requiring every plugin to implement every feature.
- Provide a mechanism for plugin initialization and error reporting.
- Ensure plugin failures do not silently corrupt document state.

**Initial extension points**

- File format identification
- Document parsing
- Semantic syntax highlighting
- Rendered document presentation
- Optional document interactions
- Source-preserving document edits

The initial implementation should use statically registered, built-in plugins.

Design the interfaces with future extensibility in mind, but do not implement dynamic plugin loading yet.

### 2. Plugin API design

Investigate and define Rust traits or equivalent interfaces for the following responsibilities.

**Plugin metadata**

- Unique plugin identifier
- Display name
- Version
- Supported file extensions
- Supported capabilities

**Document parsing**

- Accept source text and document context.
- Return structured document elements.
- Preserve source ranges for rendered elements.
- Report parse diagnostics without unnecessarily preventing document rendering.

**Rendering**

- Convert parsed elements into a host-defined rendering representation.
- Expose semantic styling information rather than hardcoded UI colors.
- Respect the application's current theme.
- Avoid requiring plugins to access or manipulate the application's UI directly.

**Interactions**

- Optionally declare interactive elements.
- Translate supported user interactions into source-edit operations.
- Delegate file persistence to the host application.
- Use the existing footer status system for save feedback.

**Lifecycle**

- Register plugins during application startup.
- Resolve plugins when documents are opened.
- Release document-specific resources when documents are closed.
- Support reparsing when source content changes.

Document the proposed API and its ownership, error-handling, and lifecycle conventions.

### 3. Initial plugin: [x]it! support

Implement a built-in plugin that recognizes `.xit` files and provides syntax-aware, colorized rendering.

The implementation should follow the official [x]it! specification rather than introducing custom syntax.

**Task statuses**

Recognize and visually distinguish all five supported statuses:

| Syntax | Meaning     |
| ------ | ----------- |
| `[ ]`  | Open        |
| `[@]`  | Ongoing     |
| `[x]`  | Checked     |
| `[~]`  | Obsolete    |
| `[?]`  | In question |

Use distinct semantic styling for each state. Do not rely exclusively on color to communicate status.

**Priority highlighting**

- Recognize priority markers such as `!`, `!!`, and `!!!`.
- Support valid dot padding.
- Apply styling that communicates relative priority.
- Preserve the original priority notation.

**Tags**

- Recognize tags such as `#work`, `#project`, and `#context=home`.
- Support valid quoted tag values.
- Distinguish tag names and values visually where appropriate.
- Preserve original text and casing.

**Due dates**

- Recognize the official `->` due-date notation.
- Support day, week, month, quarter, and year date formats defined by the specification.
- Apply semantic styling to recognized due dates.
- Do not implement reminders or scheduling behavior.

**Groups and descriptions**

- Recognize task groups separated by blank lines.
- Render group titles with distinct typography.
- Support multiline task descriptions and their prescribed indentation.
- Preserve the visual relationship between a task and its continuation lines.
- Handle UTF-8 content correctly.

**Invalid syntax**

- Preserve and display unrecognized or invalid text.
- Avoid silently interpreting invalid syntax as valid task structures.
- Report diagnostics where useful without blocking the entire document.

### 4. Visual presentation

The `.xit` plugin should provide a readable, polished presentation consistent with the application's existing design language.

- Use theme-aware semantic colors.
- Distinguish task status, priority, tags, due dates, and group headings.
- Maintain readable contrast in light and dark themes.
- Keep layout compact and suitable for task-oriented documents.
- Preserve line breaks and meaningful whitespace.
- Avoid introducing unnecessary cards, panels, or decorative UI.
- Ensure colorized content remains understandable for users with color-vision differences.

The initial version should focus on high-quality rendering rather than creating a full task-management interface.

### 5. File handling and persistence

- Recognize `.xit` files through the plugin registry.
- Open and render them without converting them to Markdown.
- Preserve the original source file and encoding.
- Never rewrite source content merely to render it.
- Route any future source edits through the application's shared document-write infrastructure.
- Respect read-only files and external file modifications.
- Reuse the existing footer status mechanism for file operations.

### 6. Implementation plan

**Phase 1: Architecture investigation**

- Review the existing document loading, parsing, and rendering pipeline.
- Identify extension points that can be extracted without major refactoring.
- Evaluate Rust trait design, object safety, ownership, and error boundaries.
- Define the minimum viable plugin API.
- Document architectural decisions and deferred capabilities.

**Phase 2: Plugin infrastructure**

- Implement the plugin interfaces.
- Create the plugin registry.
- Integrate file-format resolution into document loading.
- Provide a host-owned rendering interface.
- Preserve existing Markdown behavior.
- Add tests for registration, resolution, and fallback behavior.

**Phase 3: [x]it! plugin**

- Implement specification-aware parsing.
- Map parsed elements to semantic rendering tokens.
- Add theme-aware syntax highlighting.
- Support all documented statuses, priorities, tags, dates, and groups.
- Add representative `.xit` fixtures.
- Verify correct handling of malformed and multiline content.

**Phase 4: Integration and documentation**

- Integrate `.xit` rendering into the existing document viewer.
- Verify switching between Markdown and `.xit` documents.
- Document how to implement and register another built-in plugin.
- Record architectural limitations and future extension opportunities.
- Add automated tests and perform a visual review.

### 7. Acceptance criteria

**Plugin infrastructure**

- Plugin architecture documented with responsibilities and extension points.
- Rust-native plugin interfaces implemented.
- Central plugin registry implemented.
- Plugins can declare supported file extensions.
- Application resolves the appropriate plugin when opening a file.
- Existing Markdown rendering remains unaffected.
- Plugin errors are handled gracefully.
- Architecture supports future capabilities without requiring major changes to the core.

**[x]it! plugin**

- `.xit` files are recognized and opened.
- All five task statuses are correctly parsed and styled.
- Priority markers are recognized and highlighted.
- Tags and tag values are highlighted.
- Supported due-date formats are recognized.
- Group headings and multiline descriptions render correctly.
- Invalid syntax does not crash the renderer.
- UTF-8 content is preserved.
- Light and dark themes are supported.
- Rendering does not modify the source file.
- Representative fixtures and automated tests are included.

**Documentation**

- Plugin architecture specification committed to the repository.
- Example plugin implementation documented.
- Plugin registration instructions provided.
- Future plugin-loading options and tradeoffs documented.

### 8. Out of scope

- Dynamic library loading
- WASM plugin execution
- Third-party plugin installation
- Plugin marketplace or package management
- Runtime plugin enable/disable UI
- Arbitrary plugin access to application internals
- Custom plugin-owned UI widgets
- Full `.xit` document editing
- Interactive `.xit` task-status changes
- Task filtering, sorting, or search
- Due-date notifications and reminders
- Cross-document task aggregation

These capabilities may be considered after the initial architecture and reference plugin have been validated.

### 9. Deliverables

1. Plugin architecture specification in Markdown.
2. Rust plugin interfaces and registry.
3. Built-in `.xit` plugin with syntax-aware rendering.
4. Parser and rendering tests with representative fixtures.
5. Developer documentation for adding future plugins.
6. Updated Gitea issue description reflecting the final architecture, implementation decisions, and remaining work.

### Definition of done

The application can open and display `.xit` documents with accurate, theme-aware syntax highlighting through the new plugin architecture, while preserving existing Markdown functionality.

The plugin interface is documented, tested, and demonstrated by the `.xit` implementation.

The Gitea issue is updated with the implemented architecture, any deviations from this specification, and references to the relevant commits or pull request.

## **Recommended architecture**

I'd aim for this separation:

**Application Core**

Document loading · File persistence · Footer status · Themes

**Plugin Registry + Document Format API**

Resolution · Parsing · Semantic tokens · Capabilities

**Markdown**

Existing renderer, optionally adapted

**[x]it!**

First plugin

**Host Renderer**

Consistent styling · Accessibility · Presentation

One important nuance: I wouldn't require the existing Markdown renderer to become a plugin in this ticket. It can continue working as it does today, provided the architecture leaves a clean path to migrate it later.

And I'd deliberately keep interactive `.xit` status changes out of this initial issue. Once the Markdown checkbox persistence work is complete, that infrastructure can be reused for `.xit` interactions without duplicating file-write logic.

I have prepared the replacement issue description above, but haven't updated the Gitea issue itself. Share the issue URL and I can check whether the connected tools support updating its description.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A plugin architecture exists for file-format extensions
- [ ] #2 [x]it! file format is supported as the first plugin
- [ ] #3 Interactive .xit status edits: left-click cycles status, right-click menu sets a specific status, both persisted via the existing save infrastructure
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
# TASK-015: Plugin architecture + [x]it! support

## Context

TASK-015 (gitea #69) asks for a lightweight, Rust-native plugin architecture so the app can
support file formats beyond Markdown/plain text without coupling their parsing/rendering into
the core, plus a first built-in plugin for `.xit` task files (see spec links in the task body).
Plugins must not own UI — they parse and expose semantic tokens; the host renders. The first
plugin is statically registered, not dynamically loaded. Interactive edits are out of scope;
this is read-only, theme-aware rendering only.

Today, format dispatch is a closed `DocumentKind` enum (`Markdown`/`Text`) chosen in
`domain/document.rs` via `domain::walk::is_text_path`/extension lists in `ScanRules`. Markdown
parsing goes through `iced::widget::markdown::parse` → `Vec<markdown::Item>`, rendered in
`app/view/document.rs::render_markdown` via `markdown::view_with` + the app's `FindViewer`
(a custom `markdown::Viewer`). Theming is centralized in `ui/theme.rs::Colors`/`Appearance`.
Syntax highlighting plumbing lives in `ui/syntax.rs` over `iced::highlighter`. Save/status
infra (`SaveStatus` in `app/state.rs`, `Document::save` in `domain/document.rs`) is already
explicitly generalized in a comment to support this task's future needs, though unused by
read-only `.xit` rendering.

## Approach

### 1. New `src/plugin/` module — plugin architecture

- `plugin/mod.rs` — public trait + registry, re-exported for use by `domain`/`app`.
- `plugin/metadata.rs` — `PluginMetadata { id: &'static str, name: &'static str, version: &'static str, extensions: &'static [&'static str] }`.
- `plugin/document.rs` — host-facing parsed-output types:
  - `PluginElement` — an enum of host-renderable semantic nodes (text run with `SemanticStyle`,
    group heading, line break, diagnostic marker), each carrying a source byte range
    (`std::ops::Range<usize>`) for round-tripping, per the "preserve source ranges" requirement.
  - `SemanticStyle` — format-agnostic style intent (`Status(StatusKind)`, `Priority(u8)`,
    `TagName`, `TagValue`, `DueDate`, `GroupHeading`, `Muted`, `Invalid`), resolved to actual
    colors only in the host via `ui::theme::colors`, never hardcoded by the plugin.
  - `ParsedDocument { elements: Vec<PluginElement>, diagnostics: Vec<Diagnostic> }`.
  - `Diagnostic { range: Range<usize>, message: String, severity: Severity }` — never blocks
    rendering (per "report diagnostics without unnecessarily preventing document rendering").
- `plugin/trait_def.rs` (or inline in `mod.rs`) — the core trait:
  ```rust
  pub trait DocumentPlugin: Send + Sync {
      fn metadata(&self) -> &PluginMetadata;
      fn parse(&self, source: &str) -> ParsedDocument; // never panics; errors become diagnostics
  }
  ```
  Kept minimal/object-safe (models on the existing `Opener` trait pattern in
  `platform/opener.rs`). Capabilities are just "parse" for now; future capability flags
  (interactions, source-edits) are deferred per task scope — note this in the architecture doc
  rather than stubbing unused trait methods.
- `plugin/registry.rs` — `PluginRegistry { plugins: Vec<Arc<dyn DocumentPlugin>> }` with
  `register(&mut self, plugin: Arc<dyn DocumentPlugin>)` and
  `resolve(&self, path: &Path) -> Option<Arc<dyn DocumentPlugin>>` matching by extension
  (case-insensitive, mirrors `domain::walk::has_extension`). Built once at startup
  (`PluginRegistry::with_builtins()` registering the `.xit` plugin) and stored on `State`
  (or a `OnceLock`/static if simpler — follow whatever avoids threading it through every
  update fn; check `State` construction in `app/mod.rs::boot`).

### 2. Wire into document loading — `domain/document.rs`

- Extend `DocumentKind` with a `Plugin(PluginMetadata id)` variant or add a sibling
  `PluginDocument` branch — avoid a big refactor: keep `Document::open` as the single entry
  point, add an early check "does the registry resolve a plugin for this extension?" before
  falling into the existing Markdown/Text branches, matching the required fallback behavior.
- Add `Document::open_with_registry(path, registry: &PluginRegistry)` (or thread the registry
  through the existing `open`) returning a new `Document` variant that holds
  `ParsedDocument` + raw source, instead of `Vec<markdown::Item>`.
- Extend `ScanRules`/`MARKDOWN_EXTENSIONS`-style lists in `domain/walk.rs` with a
  `plugin_extensions` source so `.xit` files show up in folder scans (reuse
  `has_extension`).

### 3. Host rendering — `app/view/document.rs` + `ui/`

- Add `render_plugin_document(elements: &[PluginElement], appearance: Appearance) -> Element<Message>`
  next to `render_markdown`, dispatched from the top-level view when `Document` holds a
  plugin-parsed variant.
- Resolve `SemanticStyle` → `iced::Color`/`text::Style` via a small match against
  `theme::colors(appearance)` (accent for priority, warning/danger as appropriate, text_muted
  for `Muted`, a distinct non-color cue — e.g. a status glyph/prefix — alongside color for
  colorblind accessibility, per the "do not rely exclusively on color" requirement).
- Reuse `ui::syntax`'s pattern of theme-driven styling but do not reuse syntect — `.xit` tokens
  are produced by the plugin parser directly, not by a generic grammar.

### 4. `.xit` plugin implementation — `src/plugin/xit/`

- `plugin/xit/mod.rs` — `XitPlugin` implementing `DocumentPlugin`; `metadata()` returns
  `extensions: &["xit"]`.
- `plugin/xit/parser.rs` — hand-written line-oriented parser per the spec (no new crate
  dependency needed; format is simple enough for a direct parser, consistent with the
  "specification-aware parsing" requirement and the codebase's existing preference for direct
  implementations over heavy deps). Produces `ParsedDocument`:
  - Task lines: status bracket (`[ ]`/`[@]`/`[x]`/`[~]`/`[?]`), priority (`!`/`!!`/`!!!` with
    dot padding), inline tags (`#name`, `#name=value`, quoted values), due dates (`-> ...`
    day/week/month/quarter/year forms per spec), multiline indented continuation.
  - Blank-line-separated groups → `GroupHeading` elements.
  - Anything not matching becomes preserved-but-unstyled text plus a `Diagnostic`.
  - UTF-8 handled naturally via `&str`/`char_indices`; byte ranges kept correct.
- `plugin/xit/tests.rs` or inline `mod tests` (match repo convention) covering: all 5 statuses,
  priority variants, tag/quoted-value parsing, each due-date granularity, groups, multiline
  descriptions, malformed/invalid lines, UTF-8 content.
- `tests/fixtures/xit/` — representative fixtures (basic.xit, all-statuses.xit, priorities.xit,
  tags.xit, due-dates.xit, groups-multiline.xit, malformed.xit, unicode.xit), mirroring
  `tests/fixtures/<feature>/` convention.

### 5. Documentation deliverables

- `docs/PLUGINS.md` (new) — architecture spec: trait definitions, ownership/error-handling/
  lifecycle conventions, how `.xit` demonstrates them, how to add a future plugin, and which
  capabilities (dynamic loading, interactions, source edits) are deferred and why.
- Update `docs/ARCHITECTURE.md`'s module table with a `plugin/` row and a "Where to change
  behavior" note for "support a new file format."
- Per deliverable #6, the Gitea issue description update is a manual follow-up for the user,
  not something to automate here (no Gitea MCP/tool access confirmed) — flag this in the final
  summary rather than attempting it.

### Explicitly out of scope (per task §8)

Dynamic/WASM loading, third-party plugins, plugin marketplace/enable-UI, plugin access to app
internals, custom plugin-owned widgets, `.xit` editing/interactive status changes, filtering/
sorting/search, due-date reminders, cross-document aggregation. Markdown is *not* migrated to
be a plugin in this task — only kept compatible with a future migration.

## Verification

- `cargo test` — new unit tests for `plugin::xit::parser` (status/priority/tags/dates/groups/
  malformed/UTF-8) and `plugin::registry` (resolve/fallback), plus any existing
  `domain::document`/`domain::walk` tests updated for the new dispatch branch.
- `cargo build` / `cargo clippy` clean.
- Manual run: `cargo run`, open a `.xit` fixture file from the folder view, confirm it renders
  (not as raw text, not converted to Markdown), toggle light/dark theme and confirm contrast/
  status distinction holds, confirm an existing `.md` file still renders unchanged (regression
  check on Markdown path), confirm opening a malformed `.xit` file doesn't crash and shows
  diagnostics/preserved text.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented plugin/ module (DocumentPlugin trait, PluginRegistry, ParsedDocument/PluginElement/SemanticStyle types) and the first built-in .xit plugin (hand-written parser per Specification v1.1, statuses/priority/tags/due-dates/groups/multiline, invalid input preserved+flagged). Wired into Document::open (registry resolves before falling back to Markdown/Text), ScanRules::lists (folder scans list .xit files), and app::view::document::render_plugin_document (theme-driven semantic styling, no color-only cues). Added tests/fixtures/xit/ and inline unit tests (17 parser/registry tests + 3 integration tests), all passing; 580 total tests pass, cargo clippy clean, cargo fmt applied. Wrote docs/PLUGINS.md and updated docs/ARCHITECTURE.md. Deferred per task scope and documented in PLUGINS.md: dynamic loading, interactions/source-edits, find-in-document and selection support for plugin documents, per-format folder stats bucket.

Scope expanded at user's request beyond the original spec: .xit now renders in the bundled monospace font (not the proportional body font), and interactive status edits ARE included (left-click cycles through all 5 statuses; right-click opens a menu to set one directly), reusing the existing checkbox save/footer-status infrastructure. DocumentPlugin gained cycle_status/set_status (default None). 591 tests pass, clippy clean, fmt applied. docs/PLUGINS.md updated accordingly.
<!-- SECTION:NOTES:END -->
