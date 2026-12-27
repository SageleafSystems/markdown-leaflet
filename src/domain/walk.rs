// SPDX-License-Identifier: GPL-3.0-or-later
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Common dependency/cache/build directory names (issue #125). `Config::exclude` starts as this
/// list, same as a user who added them all from the dialog's quick-add chips, but after that
/// it's a plain, user-editable list — removing one here leaves it off for good, not re-applied
/// as a hidden default — and the same names are offered again as chips for whatever's missing.
pub const COMMON_EXCLUDE_PRESETS: &[&str] = &[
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
    /// Extra file and directory names to ignore (issue #125). Nothing is ignored by default.
    exclude: Vec<String>,
    /// Whether plain-text (`.txt`) files are listed alongside Markdown (issue #79).
    include_text: bool,
    /// Whether image files are listed alongside Markdown (STORY-054).
    include_images: bool,
}

impl ScanRules {
    /// These rules, additionally skipping any file or directory named in `exclude`.
    #[must_use]
    pub fn with_exclude(mut self, exclude: Vec<String>) -> Self {
        self.exclude = exclude;
        self
    }

    /// These rules, listing `.txt` files too when `show` is true.
    #[must_use]
    pub fn with_text(mut self, show: bool) -> Self {
        self.include_text = show;
        self
    }

    /// These rules, listing image files too when `show` is true (STORY-054).
    #[must_use]
    pub fn with_images(mut self, show: bool) -> Self {
        self.include_images = show;
        self
    }

    /// Whether a scan lists `path`: a Markdown file always, a plain-text file only when the
    /// rules include text, an image file only when the rules include images, a file a
    /// registered `plugin::DocumentPlugin` claims always (task #69 — unlike `.txt`, a plugin
    /// format is not an opt-in display mode), and never one named in `exclude`.
    pub fn lists(&self, path: &Path) -> bool {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if self.exclude.iter().any(|e| e == name) {
            return false;
        }
        is_markdown_path(path)
            || (self.include_text && is_text_path(path))
            || (self.include_images && is_image_path(path))
            || crate::plugin::default_registry().resolve(path).is_some()
    }

    pub fn ignores(&self, dir_name: &str) -> bool {
        self.exclude.iter().any(|e| e == dir_name)
    }
}

/// Whether a scan under `rules` would show `path` (`root`-relative, existing on disk or not):
/// every folder between `root` and `path` passes `ignores`, and the leaf itself passes `lists`
/// (STORY-077's folder-rollup gate, AC12). Takes a path that may no longer exist -- a file git
/// reports as deleted still has a kind the rules would have listed, even though the real scan
/// that built the nav's current file list never saw it.
pub fn is_listed(root: &Path, path: &Path, rules: &ScanRules) -> bool {
    let Ok(relative) = path.strip_prefix(root) else {
        return false;
    };
    for component in relative.components() {
        let name = component.as_os_str().to_string_lossy();
        if rules.ignores(&name) {
            return false;
        }
    }
    rules.lists(path)
}

pub const MARKDOWN_EXTENSIONS: &[&str] = &["md", "markdown", "mdown", "mdx"];

/// Plain-text extensions listed when the "Show Text Files" setting is on (issue #79).
pub const TEXT_EXTENSIONS: &[&str] = &["txt"];

fn has_extension(path: &Path, known: &[&str]) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| known.iter().any(|k| k.eq_ignore_ascii_case(ext)))
}

/// Whether `path` has a Markdown extension (case-insensitive).
pub fn is_markdown_path(path: &Path) -> bool {
    has_extension(path, MARKDOWN_EXTENSIONS)
}

/// Whether `path` has a plain-text extension (case-insensitive).
pub fn is_text_path(path: &Path) -> bool {
    has_extension(path, TEXT_EXTENSIONS)
}

/// Whether `path` has an extension the preview can draw (STORY-054) — the same list
/// `domain::images::is_supported` uses for images embedded in a document, so the nav's "Show
/// Images" toggle and the preview's own image support never drift apart.
pub fn is_image_path(path: &Path) -> bool {
    crate::domain::images::is_supported(path)
}

/// Deepest folder level the scan descends to. Real note trees are far shallower; the cap keeps a
/// pathological or hostile tree from exhausting the stack.
const MAX_DEPTH: usize = 64;

/// How long to wait before the next folder rescan, given how long the last one took. A scan of a
/// small tree is instant and keeps `base`; a huge tree backs off to ten times its scan time (so
/// scanning uses about a tenth of one core at most), never less than `base` or more than a minute.
pub fn poll_interval(
    last_scan: std::time::Duration,
    base: std::time::Duration,
) -> std::time::Duration {
    const CEILING: std::time::Duration = std::time::Duration::from_secs(60);
    last_scan.saturating_mul(10).clamp(base, CEILING.max(base))
}

/// The result of scanning a folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scan {
    /// Markdown files found, sorted.
    pub files: Vec<PathBuf>,
    /// Folders that exist but could not be listed (for example, no permission). Their contents
    /// are missing from `files`.
    pub unreadable: Vec<PathBuf>,
}

pub fn collect_markdown_files(root: &Path, rules: &ScanRules) -> Vec<PathBuf> {
    scan_markdown_files(root, rules).files
}

/// Like [`collect_markdown_files`], but also reports the folders it could not read, so the app
/// can say that part of the tree is missing instead of silently showing less.
pub fn scan_markdown_files(root: &Path, rules: &ScanRules) -> Scan {
    let mut scan = Scan::default();
    let mut visited = HashSet::new();
    collect_markdown_files_into(root, rules, 0, &mut visited, &mut scan);
    scan.files.sort();
    scan.unreadable.sort();
    scan
}

/// Walks `dir`, following symlinked folders but never entering the same real folder twice, so a
/// symlink loop (`a/b -> ..`) ends instead of recursing until the stack overflows.
fn collect_markdown_files_into(
    dir: &Path,
    rules: &ScanRules,
    depth: usize,
    visited: &mut HashSet<PathBuf>,
    scan: &mut Scan,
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
        tracing::debug!(context = "watcher", path = %dir.display(), "folder is unreadable");
        scan.unreadable.push(dir.to_path_buf());
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if rules.ignores(name) {
                continue;
            }
            collect_markdown_files_into(&path, rules, depth + 1, visited, scan);
        } else if rules.lists(&path) {
            scan.files.push(path);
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
    fn fixture(label: &str) -> crate::testutil::ScratchDir {
        let root = crate::testutil::scratch_dir(&format!("walk-{label}"));
        std::fs::create_dir_all(root.join("docs")).unwrap();
        std::fs::create_dir_all(root.join("node_modules")).unwrap();
        std::fs::write(root.join("root.md"), "# root").unwrap();
        std::fs::write(root.join("docs/guide.md"), "# guide").unwrap();
        std::fs::write(root.join("node_modules/readme.md"), "# readme").unwrap();
        root
    }

    #[test]
    fn is_listed_accepts_a_markdown_file_whose_path_does_not_exist_on_disk() {
        let root = Path::new("/notes");
        let rules = ScanRules::default();
        // A deleted file still has a kind the rules would have listed (STORY-077's folder
        // rollup for a path with no row to read it from).
        assert!(is_listed(root, &root.join("a/gone.md"), &rules));
    }

    #[test]
    fn is_listed_rejects_a_type_the_rules_do_not_list() {
        let root = Path::new("/notes");
        let rules = ScanRules::default();
        assert!(!is_listed(root, &root.join("a/source.rs"), &rules));
        assert!(!is_listed(root, &root.join("a/notes.txt"), &rules));
        assert!(is_listed(
            root,
            &root.join("a/notes.txt"),
            &rules.with_text(true)
        ));
    }

    #[test]
    fn is_listed_rejects_a_path_under_an_excluded_ancestor_folder() {
        let root = Path::new("/notes");
        let rules = ScanRules::default().with_exclude(vec!["vendor".to_string()]);
        assert!(!is_listed(
            root,
            &root.join("vendor/deep/readme.md"),
            &rules
        ));
        assert!(is_listed(root, &root.join("other/readme.md"), &rules));
    }

    #[test]
    fn is_listed_rejects_a_path_outside_root() {
        let rules = ScanRules::default();
        assert!(!is_listed(
            Path::new("/notes"),
            Path::new("/elsewhere/a.md"),
            &rules
        ));
    }

    #[test]
    fn a_xit_file_is_listed_even_without_show_text_files() {
        let root = crate::testutil::scratch_dir("walk-xit");
        std::fs::write(root.join("tasks.xit"), "[ ] a\n").unwrap();
        let rules = ScanRules::default();
        assert!(rules.lists(&root.join("tasks.xit")));
    }

    #[test]
    fn node_modules_is_listed_by_default_not_hidden() {
        // Some people want their node_modules or .git folder scanned too (issue #125): nothing
        // is excluded unless the user asks for it.
        let root = fixture("default-ignore");
        let rules = ScanRules::default();
        let files = collect_markdown_files(&root, &rules);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"guide.md".to_string()));
        assert!(names.contains(&"root.md".to_string()));
        assert!(names.contains(&"readme.md".to_string()));
    }

    #[test]
    fn explicitly_excluding_node_modules_hides_it() {
        let root = fixture("explicit-exclude");
        let rules = ScanRules::default().with_exclude(vec!["node_modules".to_string()]);
        let files = collect_markdown_files(&root, &rules);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"guide.md".to_string()));
        assert!(!names.contains(&"readme.md".to_string()));
    }

    #[test]
    fn config_exclude_skips_a_named_folder() {
        let root = fixture("exclude-dir");
        std::fs::create_dir_all(root.join(".claude")).unwrap();
        std::fs::write(root.join(".claude/notes.md"), "# notes").unwrap();
        let rules = ScanRules::default().with_exclude(vec![".claude".to_string()]);
        let files = collect_markdown_files(&root, &rules);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(!names.contains(&"notes.md".to_string()));
        assert!(names.contains(&"root.md".to_string()));
    }

    #[test]
    fn config_exclude_skips_a_single_file_by_name() {
        let root = fixture("exclude-file");
        let rules = ScanRules::default().with_exclude(vec!["root.md".to_string()]);
        let files = collect_markdown_files(&root, &rules);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(!names.contains(&"root.md".to_string()));
        assert!(names.contains(&"guide.md".to_string()));
    }

    #[test]
    fn the_rescan_interval_backs_off_for_slow_trees_and_never_below_the_base() {
        use std::time::Duration;
        let base = Duration::from_secs(3);
        let ms = Duration::from_millis;
        assert_eq!(poll_interval(Duration::ZERO, base), base);
        assert_eq!(poll_interval(ms(20), base), base);
        assert_eq!(poll_interval(ms(300), base), base);
        assert_eq!(
            poll_interval(Duration::from_secs(1), base),
            Duration::from_secs(10)
        );
        assert_eq!(
            poll_interval(Duration::from_secs(30), base),
            Duration::from_secs(60)
        );
        assert_eq!(poll_interval(Duration::MAX, base), Duration::from_secs(60));
        // A base above the ceiling is respected.
        let long = Duration::from_secs(120);
        assert_eq!(poll_interval(Duration::from_secs(1), long), long);
    }

    #[test]
    fn a_symlink_loop_ends_instead_of_recursing_forever() {
        let root = fixture("symlink-loop");
        crate::testutil::symlink_dir("..", root.join("docs/up"));
        let files = collect_markdown_files(&root, &ScanRules::default());
        let names: Vec<_> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"root.md".to_string()));
        assert!(names.contains(&"guide.md".to_string()));
        assert!(files.len() < 10, "loop was followed: {files:?}");
    }

    #[test]
    fn a_very_deep_tree_is_cut_off_at_the_depth_cap() {
        let root = fixture("deep");
        let mut dir = root.to_path_buf();
        for _ in 0..(MAX_DEPTH + 5) {
            dir = dir.join("d");
        }
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("deep.md"), "# deep").unwrap();
        let files = collect_markdown_files(&root, &ScanRules::default());
        assert!(files.iter().all(|p| p.file_name().unwrap() != "deep.md"));
    }

    /// Locks `dir` so it cannot be listed. `None` if the permission change has no effect (for
    /// example when running as root), in which case the caller skips its assertions.
    #[cfg(unix)]
    fn lock(dir: &Path) -> Option<()> {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o000)).unwrap();
        std::fs::read_dir(dir).is_err().then_some(())
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_folder_is_reported_instead_of_silently_skipped() {
        let root = fixture("unreadable");
        let locked = root.join("docs");
        if lock(&locked).is_none() {
            return;
        }
        let scan = scan_markdown_files(&root, &ScanRules::default());
        assert_eq!(scan.unreadable, vec![locked]);
        let names: Vec<_> = scan
            .files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            ["readme.md", "root.md"],
            "the locked folder's guide.md is missing"
        );
        // The plain listing is unchanged for callers that do not report it.
        assert_eq!(
            collect_markdown_files(&root, &ScanRules::default()),
            scan.files
        );
    }

    #[test]
    fn a_fully_readable_tree_reports_nothing_unreadable() {
        let root = fixture("readable");
        let scan = scan_markdown_files(&root, &ScanRules::default());
        assert!(scan.unreadable.is_empty() && scan.files.len() == 3);
    }

    #[test]
    fn text_files_are_listed_only_when_the_rules_include_them() {
        let root = fixture("text-files");
        std::fs::write(root.join("notes.txt"), "plain").unwrap();
        std::fs::write(root.join("docs/LOUD.TXT"), "plain").unwrap();
        std::fs::write(root.join("data.csv"), "a,b").unwrap();
        let names = |rules: &ScanRules| -> Vec<String> {
            collect_markdown_files(&root, rules)
                .iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        };
        let off = names(&ScanRules::default());
        assert!(off.contains(&"root.md".to_string()));
        assert!(!off.contains(&"notes.txt".to_string()));
        let on = names(&ScanRules::default().with_text(true));
        assert!(on.contains(&"notes.txt".to_string()));
        assert!(on.contains(&"LOUD.TXT".to_string()));
        assert!(!on.contains(&"data.csv".to_string()));
    }

    #[test]
    fn image_files_are_listed_only_when_the_rules_include_them() {
        let root = fixture("image-files");
        std::fs::write(root.join("photo.png"), b"not a real png, extension only").unwrap();
        std::fs::write(root.join("docs/ICON.SVG"), b"<svg/>").unwrap();
        std::fs::write(root.join("data.csv"), "a,b").unwrap();
        let names = |rules: &ScanRules| -> Vec<String> {
            collect_markdown_files(&root, rules)
                .iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        };
        let off = names(&ScanRules::default());
        assert!(off.contains(&"root.md".to_string()));
        assert!(!off.contains(&"photo.png".to_string()));
        let on = names(&ScanRules::default().with_images(true));
        assert!(on.contains(&"photo.png".to_string()));
        assert!(on.contains(&"ICON.SVG".to_string()));
        assert!(!on.contains(&"data.csv".to_string()));
    }

    /// Reads `tests/fixtures/include-exclude`, a fixed tree with one file at the root
    /// (`root.md`), one under a plain folder (`docs/guide.md`), one under a folder ignored by
    /// default (`node_modules/readme.md`), one under a second default-ignored folder used to
    /// check `include`/`exclude` compose independently (`vendor/readme.md`), one under a folder
    /// that default rules do NOT know about and so need `exclude` for (`.claude/notes.md`), and
    /// a lone file at the root a user might also want to exclude by name (`secret.md`).
    fn include_exclude_fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/include-exclude")
    }

    fn names(root: &Path, rules: &ScanRules) -> Vec<String> {
        let mut names: Vec<String> = collect_markdown_files(root, rules)
            .iter()
            .map(|p| {
                p.strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace(std::path::MAIN_SEPARATOR, "/")
            })
            .collect();
        names.sort();
        names
    }

    #[test]
    fn default_rules_list_everything_including_node_modules_and_vendor() {
        let root = include_exclude_fixture();
        let listed = names(&root, &ScanRules::default());
        assert_eq!(
            listed,
            [
                ".claude/notes.md",
                "docs/guide.md",
                "node_modules/readme.md",
                "root.md",
                "secret.md",
                "vendor/readme.md",
            ]
        );
    }

    #[test]
    fn exclude_hides_a_named_folder() {
        let root = include_exclude_fixture();
        let rules = ScanRules::default().with_exclude(vec![".claude".to_string()]);
        let listed = names(&root, &rules);
        assert!(!listed.iter().any(|n| n.starts_with(".claude/")));
    }

    #[test]
    fn exclude_hides_a_single_named_file_everywhere_it_appears() {
        let root = include_exclude_fixture();
        let rules = ScanRules::default().with_exclude(vec!["secret.md".to_string()]);
        let listed = names(&root, &rules);
        assert!(!listed.contains(&"secret.md".to_string()));
        assert!(listed.contains(&"root.md".to_string()));
    }

    #[test]
    fn excluding_one_preset_name_leaves_the_rest_listed() {
        let root = include_exclude_fixture();
        let rules = ScanRules::default().with_exclude(vec!["vendor".to_string()]);
        let listed = names(&root, &rules);
        assert!(listed.contains(&"node_modules/readme.md".to_string()));
        assert!(!listed.iter().any(|n| n.starts_with("vendor/")));
    }

    #[test]
    fn the_text_fixture_folder_lists_by_setting() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/text");
        let names = |rules: &ScanRules| names(&root, rules);
        assert_eq!(names(&ScanRules::default()), ["notes.md"]);
        let on = names(&ScanRules::default().with_text(true));
        for expected in [
            "SHOUTING.TXT",
            "empty.txt",
            "only-text/readme.txt",
            "plain.txt",
        ] {
            assert!(
                on.iter().any(|n| n == expected),
                "{expected} missing: {on:?}"
            );
        }
    }
}
