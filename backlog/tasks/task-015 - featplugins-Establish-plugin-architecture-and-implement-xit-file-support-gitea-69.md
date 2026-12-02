---
id: TASK-015
title: >-
  feat(plugins): Establish plugin architecture and implement [x]it! file support
  (gitea #69)
status: In Progress
assignee: []
created_date: '2026-12-02T12:31:52Z'
updated_date: '2026-12-02T16:57:26Z'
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
<!-- AC:END -->
