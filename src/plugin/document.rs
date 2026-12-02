// SPDX-License-Identifier: GPL-3.0-or-later
use std::ops::Range;

/// A format-agnostic styling intent for a run of text. The host (`app::view::document`) maps
/// each variant to an actual color via `ui::theme::colors`, so a plugin never hardcodes a color
/// or depends on which theme is active (task #69 §2 "expose semantic styling information rather
/// than hardcoded UI colors").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticStyle {
    /// Plain body text: a task's description, a continuation line, or anything with no more
    /// specific meaning.
    Body,
    /// One of a format's task states (e.g. \[x\]it!'s five statuses).
    Status(StatusKind),
    /// A priority marker, 1 (lowest) to 3 (highest) for \[x\]it!'s `!`/`!!`/`!!!`, but left as a
    /// plain magnitude so another format's own priority scale can reuse it.
    Priority(u8),
    /// A tag's name, e.g. `work` in `#work`.
    TagName,
    /// A tag's value, e.g. `home` in `#context=home`.
    TagValue,
    /// A recognized due date.
    DueDate,
    /// A group/section heading.
    GroupHeading,
    /// De-emphasized text, e.g. punctuation that carries no meaning of its own.
    Muted,
    /// Text the plugin could not make sense of; preserved verbatim and flagged, never dropped
    /// (task #69 §3 "Preserve and display unrecognized or invalid text").
    Invalid,
}

/// The task states a status-tracking format may distinguish. Every status also carries a short
/// non-color glyph in the host's rendering (task #69 §3 "Do not rely exclusively on color"), so
/// this is kept as a closed enum rather than an open string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Open,
    Ongoing,
    Checked,
    Obsolete,
    InQuestion,
}

/// One host-renderable node of a parsed document. Carries the byte range in the plugin's input
/// `source` it came from (task #69 §2 "Preserve source ranges for rendered elements"), so a
/// future source-preserving edit can map back from a rendered element to the exact text to
/// replace, without the plugin re-deriving offsets itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginElement {
    /// A run of text with one semantic style, drawn inline with whatever came before it.
    Run {
        text: String,
        style: SemanticStyle,
        range: Range<usize>,
    },
    /// Starts a new visual line (a task, a continuation line, a blank separator).
    LineBreak,
    /// A blank-line-separated group's heading (task #69 §3 "Recognize task groups separated by
    /// blank lines").
    GroupHeading { text: String, range: Range<usize> },
}

/// Severity of a `Diagnostic`. Purely informational — no severity blocks rendering (task #69 §2
/// "Report parse diagnostics without unnecessarily preventing document rendering"). Kept to one
/// variant for now since no built-in plugin needs more than "this is worth flagging"; add a
/// variant here, not a new type, if a future plugin needs to distinguish severities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Warning,
}

/// A note about a span of source the plugin could not fully interpret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub range: Range<usize>,
    pub message: String,
    pub severity: Severity,
}

/// What `DocumentPlugin::parse` returns: the elements the host renders, plus any diagnostics.
/// Parsing a plugin document never fails outright (there is no `Result`) — anything the parser
/// does not recognize becomes an `Invalid`-styled `Run` plus a `Diagnostic`, so one bad line
/// never prevents the rest of the document from rendering.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedDocument {
    pub elements: Vec<PluginElement>,
    pub diagnostics: Vec<Diagnostic>,
}
