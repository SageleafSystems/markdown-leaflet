// SPDX-License-Identifier: GPL-3.0-or-later
//! Extension boundary for file formats the application itself does not know about, per task
//! #69 (gitea #69). A plugin never touches application state or widgets directly — it parses
//! source text into host-defined, semantically-styled elements (`ParsedDocument`), and
//! `app::view::document` is the only place that turns those into rendered `iced` elements.
//!
//! Plugins are statically registered (`PluginRegistry::with_builtins`), not dynamically loaded;
//! see `docs/arch/PLUGINS.md` for the architecture this module implements and what is deliberately
//! deferred (dynamic loading, source-preserving edits beyond a status change).

pub mod document;
pub mod metadata;
pub mod registry;
pub mod xit;

pub use document::{ParsedDocument, PluginElement, SemanticStyle, StatusKind};
pub use metadata::PluginMetadata;
pub use registry::{PluginRegistry, default_registry};
use std::ops::Range;

/// What a file-format plugin provides to the host application.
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

    /// Advances the status at `range` (a `PluginElement::Run`'s own range, which must be styled
    /// `SemanticStyle::Status`) to its next value in whatever cycle this format defines, and
    /// returns the byte range to replace in `source` together with its replacement text. `None`
    /// means this plugin has nothing to do here (its default, so a plugin with no statuses, or
    /// no interactive status at all, needs to implement nothing) or `range` did not name a
    /// status this plugin recognizes.
    ///
    /// Kept on the trait, not hidden behind a separate "interactive" trait, so a plugin opts in
    /// by overriding a method rather than by implementing a second trait task #69 never asked
    /// for; the default keeps every existing and future read-only plugin unaffected.
    fn cycle_status(&self, _source: &str, _range: Range<usize>) -> Option<(Range<usize>, String)> {
        None
    }

    /// Like [`cycle_status`](Self::cycle_status), but sets a specific status rather than
    /// advancing to the next one (the host's right-click "set status" menu).
    fn set_status(
        &self,
        _source: &str,
        _range: Range<usize>,
        _status: StatusKind,
    ) -> Option<(Range<usize>, String)> {
        None
    }
}
