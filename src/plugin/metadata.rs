// SPDX-License-Identifier: GPL-3.0-or-later

/// Identity a `DocumentPlugin` advertises to the registry: who it is and which file extensions
/// it claims. Kept as plain `&'static str`s since every built-in plugin's metadata is a
/// compile-time constant (see `plugin::xit::METADATA`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PluginMetadata {
    /// Stable identifier, e.g. `"xit"`. Never shown to the user; used for lookups and logs.
    pub id: &'static str,
    /// Human-readable name, e.g. `"[x]it! tasks"`.
    pub name: &'static str,
    /// The plugin's own version, independent of the application's (`CARGO_PKG_VERSION`).
    pub version: &'static str,
    /// File extensions this plugin handles, without the leading dot, lower-case (matched
    /// case-insensitively by the registry — see `registry::has_extension`).
    pub extensions: &'static [&'static str],
}
