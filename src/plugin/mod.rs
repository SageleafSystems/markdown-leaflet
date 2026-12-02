// SPDX-License-Identifier: GPL-3.0-or-later
//! Extension boundary for file formats the application itself does not know about, per task
//! #69 (gitea #69). A plugin never touches application state or widgets directly — it parses
//! source text into host-defined, semantically-styled elements (`ParsedDocument`), and
//! `app::view::document` is the only place that turns those into rendered `iced` elements.
//!
//! Plugins are statically registered (`PluginRegistry::with_builtins`), not dynamically loaded;
//! see `docs/PLUGINS.md` for the architecture this module implements and what is deliberately
//! deferred (dynamic loading, interactions, source-preserving edits).

pub mod document;
pub mod metadata;
pub mod registry;
pub mod xit;

pub use document::{ParsedDocument, PluginElement, SemanticStyle, StatusKind};
pub use metadata::PluginMetadata;
pub use registry::{PluginRegistry, default_registry};

/// What a file-format plugin provides to the host application.
///
/// Kept to a single responsibility — parsing — for this task's scope. Capabilities beyond
/// parsing (declaring interactive elements, translating edits into source changes) are
/// deliberately not modeled as trait methods yet: task #69 scopes `.xit` support to read-only
/// rendering, and a method nobody implements is dead weight. `docs/PLUGINS.md` records how a
/// future plugin that needs them should extend this trait instead of guessing a shape now.
///
/// `Send + Sync` so a `PluginRegistry` can be shared across the async tasks `Document::open`
/// runs on (see `domain::document`), matching the object-safety/ownership style already used by
/// `platform::opener::Opener`.
pub trait DocumentPlugin: Send + Sync {
    /// This plugin's identity and the extensions it claims.
    fn metadata(&self) -> &PluginMetadata;

    /// Parses `source` into host-renderable elements. Never panics and never fails outright:
    /// text the plugin cannot interpret becomes an `Invalid`-styled run plus a `Diagnostic`
    /// rather than aborting the parse (task #69 §2, §3).
    fn parse(&self, source: &str) -> ParsedDocument;
}
