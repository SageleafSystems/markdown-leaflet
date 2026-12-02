// SPDX-License-Identifier: GPL-3.0-or-later
use crate::plugin::DocumentPlugin;
use crate::plugin::xit::XitPlugin;
use std::path::Path;
use std::sync::{Arc, OnceLock};

/// Looked-up plugins, keyed by the extensions their `PluginMetadata` declares. Built once at
/// startup (`PluginRegistry::with_builtins`) and consulted by `domain::document::Document::open`
/// before falling back to the existing Markdown/Text handling (task #69 §1 "Fall back to the
/// application's existing behavior for unsupported formats").
#[derive(Clone, Default)]
pub struct PluginRegistry {
    plugins: Vec<Arc<dyn DocumentPlugin>>,
}

impl PluginRegistry {
    /// An empty registry — no file resolves to a plugin, so every document falls back to the
    /// existing Markdown/Text behavior. Used by call sites and tests that don't want `.xit`
    /// handling.
    pub fn empty() -> Self {
        Self::default()
    }

    /// The registry the application actually runs with: every built-in plugin registered.
    /// Dynamic/third-party loading is out of scope for this architecture (task #69 §8); adding
    /// another built-in plugin means adding one more `register` call here.
    pub fn with_builtins() -> Self {
        let mut registry = Self::empty();
        registry.register(Arc::new(XitPlugin));
        registry
    }

    pub fn register(&mut self, plugin: Arc<dyn DocumentPlugin>) {
        self.plugins.push(plugin);
    }

    /// The plugin that claims `path`'s extension, if any. The first registered plugin wins when
    /// more than one claims the same extension (no built-in plugin does today).
    pub fn resolve(&self, path: &Path) -> Option<Arc<dyn DocumentPlugin>> {
        let ext = path.extension()?.to_str()?;
        self.plugins
            .iter()
            .find(|plugin| has_extension(plugin.metadata().extensions, ext))
            .cloned()
    }
}

/// The registry `domain::document::Document::open` resolves plugins through. A `OnceLock`
/// rather than a field threaded through every caller: every built-in registration is a
/// compile-time constant, so there is nothing to configure per run, and the many existing
/// `Document::open(path)` call sites (tests included) stay unchanged. `Document::open_with`
/// accepts an explicit registry for anything that does want a different one.
static DEFAULT: OnceLock<PluginRegistry> = OnceLock::new();

pub fn default_registry() -> &'static PluginRegistry {
    DEFAULT.get_or_init(PluginRegistry::with_builtins)
}

fn has_extension(known: &[&str], ext: &str) -> bool {
    known.iter().any(|k| k.eq_ignore_ascii_case(ext))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn an_empty_registry_resolves_nothing() {
        assert!(
            PluginRegistry::empty()
                .resolve(&PathBuf::from("a.xit"))
                .is_none()
        );
    }

    #[test]
    fn the_builtin_registry_resolves_xit_case_insensitively() {
        let registry = PluginRegistry::with_builtins();
        assert!(registry.resolve(&PathBuf::from("todo.xit")).is_some());
        assert!(registry.resolve(&PathBuf::from("todo.XIT")).is_some());
        assert!(registry.resolve(&PathBuf::from("todo.md")).is_none());
        assert!(registry.resolve(&PathBuf::from("todo")).is_none());
    }
}
