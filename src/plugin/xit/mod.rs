// SPDX-License-Identifier: GPL-3.0-or-later
//! The first built-in `DocumentPlugin`: syntax-aware, read-only rendering of `.xit` task files
//! (the [x]it! plain-text format, <https://xit.jotaen.net>), per task #69 §3.

mod parser;

use crate::plugin::{DocumentPlugin, ParsedDocument, PluginMetadata};

pub const METADATA: PluginMetadata = PluginMetadata {
    id: "xit",
    name: "[x]it! tasks",
    version: env!("CARGO_PKG_VERSION"),
    extensions: &["xit"],
};

pub struct XitPlugin;

impl DocumentPlugin for XitPlugin {
    fn metadata(&self) -> &PluginMetadata {
        &METADATA
    }

    fn parse(&self, source: &str) -> ParsedDocument {
        parser::parse(source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_xit_plugin_declares_its_extension() {
        assert_eq!(XitPlugin.metadata().extensions, &["xit"]);
    }
}
