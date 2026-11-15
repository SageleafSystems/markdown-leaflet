// SPDX-License-Identifier: GPL-3.0-or-later
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Directory names skipped by default when walking a folder — the usual
/// dependency/cache/build junk nobody wants scanned for Markdown. A user
/// can un-skip any of these via `include` in the config file.
const DEFAULT_IGNORED_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    ".hg",
    ".svn",
    "target",
    "dist",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".cache",
    "__pycache__",
    ".venv",
    "venv",
    "vendor",
    ".idea",
    ".vscode",
    "coverage",
    ".pytest_cache",
    ".mypy_cache",
    ".tox",
    ".gradle",
    ".terraform",
];

/// Which directories a folder scan skips.
#[derive(Debug, Clone, Default)]
pub struct ScanRules {
    /// Directory names to NOT ignore, overriding the default ignore list.
    include: Vec<String>,
}

impl ScanRules {
    pub fn new(include: Vec<String>) -> Self {
        Self { include }
    }

    pub fn ignores(&self, dir_name: &str) -> bool {
        DEFAULT_IGNORED_DIRS.contains(&dir_name) && !self.include.iter().any(|i| i == dir_name)
    }
}

pub const MARKDOWN_EXTENSIONS: &[&str] = &["md", "markdown", "mdown", "mdx"];

/// Deepest folder level the scan descends to. Real note trees are far shallower; the cap keeps a
/// pathological or hostile tree from exhausting the stack.
const MAX_DEPTH: usize = 64;

pub fn collect_markdown_files(root: &Path, rules: &ScanRules) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut visited = HashSet::new();
    collect_markdown_files_into(root, rules, 0, &mut visited, &mut files);
    files.sort();
    files
}

/// Walks `dir`, following symlinked folders but never entering the same real folder twice, so a
/// symlink loop (`a/b -> ..`) ends instead of recursing until the stack overflows.
fn collect_markdown_files_into(
    dir: &Path,
    rules: &ScanRules,
    depth: usize,
    visited: &mut HashSet<PathBuf>,
    out: &mut Vec<PathBuf>,
) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(real) = std::fs::canonicalize(dir) else {
        return;
    };
    if !visited.insert(real) {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if rules.ignores(name) {
                continue;
            }
            collect_markdown_files_into(&path, rules, depth + 1, visited, out);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| MARKDOWN_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a throwaway fixture with one markdown file at the root, one
    /// nested under a non-ignored dir, and one under `node_modules/` —
    /// enough to exercise the default ignore list either way. Each test
    /// gets its own directory (keyed by `label`) so parallel runs don't
    /// collide.
    fn fixture(label: &str) -> PathBuf {
        let root = crate::testutil::scratch_dir(&format!("walk-{label}"));
        std::fs::create_dir_all(root.join("docs")).unwrap();
        std::fs::create_dir_all(root.join("node_modules")).unwrap();
        std::fs::write(root.join("root.md"), "# root").unwrap();
        std::fs::write(root.join("docs/guide.md"), "# guide").unwrap();
        std::fs::write(root.join("node_modules/readme.md"), "# readme").unwrap();
        root
    }

    #[test]
    fn ignores_node_modules_by_default() {
        let root = fixture("default-ignore");
        let rules = ScanRules::default();
        let files = collect_markdown_files(&root, &rules);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"guide.md".to_string()));
        assert!(names.contains(&"root.md".to_string()));
        assert!(!names.contains(&"readme.md".to_string()));
    }

    #[test]
    fn config_include_overrides_default_ignore() {
        let root = fixture("include-override");
        let rules = ScanRules::new(vec!["node_modules".to_string()]);
        let files = collect_markdown_files(&root, &rules);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"readme.md".to_string()));
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_loop_ends_instead_of_recursing_forever() {
        let root = fixture("symlink-loop");
        std::os::unix::fs::symlink("..", root.join("docs/up")).unwrap();
        let files = collect_markdown_files(&root, &ScanRules::default());
        let names: Vec<_> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"root.md".to_string()));
        assert!(names.contains(&"guide.md".to_string()));
        assert!(files.len() < 10, "loop was followed: {files:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_very_deep_tree_is_cut_off_at_the_depth_cap() {
        let root = fixture("deep");
        let mut dir = root.clone();
        for _ in 0..(MAX_DEPTH + 5) {
            dir = dir.join("d");
        }
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("deep.md"), "# deep").unwrap();
        let files = collect_markdown_files(&root, &ScanRules::default());
        assert!(files.iter().all(|p| p.file_name().unwrap() != "deep.md"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
