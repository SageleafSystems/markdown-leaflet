// SPDX-License-Identifier: GPL-3.0-or-later
//! Folder browsing rules shared by the sidebar and keyboard navigation.

use crate::domain::document::DocumentKind;
use crate::domain::find::find_ascii_case_insensitive;
use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Whether the search bar's query matches a file by its name, its text, or either (task #33).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SearchScope {
    /// Fuzzy-match the file name and path, as `matching_files` always did.
    #[default]
    Titles,
    /// Substring-match the file's text, read from disk.
    Content,
    /// Either: a title fuzzy-match, a content match, or both.
    Both,
}

impl SearchScope {
    /// Cycles Titles -> Content -> Both -> Titles.
    #[must_use]
    pub(crate) fn toggled(self) -> Self {
        match self {
            Self::Titles => Self::Content,
            Self::Content => Self::Both,
            Self::Both => Self::Titles,
        }
    }

    /// Whether this scope needs the background content scan (`Content` and `Both` do).
    pub(crate) fn needs_content_scan(self) -> bool {
        matches!(self, Self::Content | Self::Both)
    }
}

/// Which of `files` contain `query`, read from disk (task #33). Run off the UI thread: reading
/// every file on every keystroke would stall it on a large folder, which is why the caller
/// debounces and discards a stale scan by generation rather than calling this from a view.
pub(crate) fn scan_content_matches(files: &[PathBuf], query: &str) -> Vec<PathBuf> {
    if query.trim().is_empty() {
        return files.to_vec();
    }
    let mut matches: Vec<PathBuf> = files
        .iter()
        .filter(|path| {
            std::fs::read_to_string(path)
                .is_ok_and(|text| find_ascii_case_insensitive(&text, query).is_some())
        })
        .cloned()
        .collect();
    matches.sort();
    matches
}

/// How the Files nav lists documents (issue #123).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum NavLayout {
    /// Folders that expand, files nested under them.
    #[default]
    Tree,
    /// Every file as one flat list, each row naming its folder, like search results.
    List,
}

impl NavLayout {
    /// Whether rows are a flat list rather than the tree: always in `List`, and in either layout
    /// while a search filters, since matches are ranked rather than nested.
    pub(crate) fn is_flat(self, query: &str) -> bool {
        self == Self::List || !query.trim().is_empty()
    }
}

#[derive(Default)]
pub(crate) struct FolderNode {
    pub(crate) folders: BTreeMap<String, FolderNode>,
    pub(crate) files: Vec<PathBuf>,
}

/// Counts shown for a folder that is the nav's cursor but has no file open (issue #103): how
/// much is inside it, so a blank preview is not the only feedback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct FolderStats {
    pub(crate) direct_folders: usize,
    pub(crate) direct_files: usize,
    pub(crate) total_files: usize,
    pub(crate) markdown_files: usize,
    pub(crate) text_files: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NavEntry {
    Folder(PathBuf),
    File(PathBuf),
}

impl NavEntry {
    pub(crate) fn path(&self) -> &Path {
        match self {
            Self::Folder(path) | Self::File(path) => path,
        }
    }
}

/// Sort rank for a folder name: folders that start with a non-letter (a symbol like `-`/`_`/`!`
/// or a digit, as in `00`, `01`) list above the rest, by convention (issue #101).
fn name_rank(name: &str) -> (u8, String) {
    let leads_with_letter = name.chars().next().is_some_and(char::is_alphabetic);
    (u8::from(leads_with_letter), name.to_lowercase())
}

impl FolderNode {
    /// Child folders in display order: symbol- or digit-led names first, then alphabetical.
    pub(crate) fn sorted_folders(&self) -> Vec<(&String, &FolderNode)> {
        let mut folders: Vec<_> = self.folders.iter().collect();
        folders.sort_by_key(|(name, _)| name_rank(name));
        folders
    }

    pub(crate) fn from_files(root: &Path, files: &[PathBuf]) -> Self {
        let mut tree = Self::default();
        for file in files {
            let Ok(relative) = file.strip_prefix(root) else {
                continue;
            };
            let mut node = &mut tree;
            if let Some(parent) = relative.parent() {
                for part in parent.components() {
                    node = node
                        .folders
                        .entry(part.as_os_str().to_string_lossy().into_owned())
                        .or_default();
                }
            }
            node.files.push(file.clone());
        }
        tree
    }

    pub(crate) fn visible_entries(
        &self,
        root: &Path,
        expanded: &BTreeSet<PathBuf>,
        output: &mut Vec<NavEntry>,
    ) {
        for (name, child) in self.sorted_folders() {
            let path = root.join(name);
            output.push(NavEntry::Folder(path.clone()));
            if expanded.contains(&path) {
                child.visible_entries(&path, expanded, output);
            }
        }
        output.extend(self.files.iter().cloned().map(NavEntry::File));
    }

    /// The node at `path` relative to `root`, or `None` if `path` isn't a folder under this tree.
    pub(crate) fn find(&self, root: &Path, path: &Path) -> Option<&FolderNode> {
        let relative = path.strip_prefix(root).ok()?;
        let mut node = self;
        for part in relative.components() {
            node = node
                .folders
                .get(&part.as_os_str().to_string_lossy().into_owned())?;
        }
        Some(node)
    }

    /// Markdown/text file and subfolder counts for this folder, direct and recursive.
    pub(crate) fn stats(&self) -> FolderStats {
        let mut stats = FolderStats {
            direct_folders: self.folders.len(),
            direct_files: self.files.len(),
            ..FolderStats::default()
        };
        for file in &self.files {
            stats.total_files += 1;
            match DocumentKind::of(file) {
                DocumentKind::Markdown => stats.markdown_files += 1,
                DocumentKind::Text => stats.text_files += 1,
                // `DocumentKind::of` never returns `Plugin` (no registry to consult) — see its
                // doc comment.
                DocumentKind::Plugin => {}
            }
        }
        for child in self.folders.values() {
            let child_stats = child.stats();
            stats.total_files += child_stats.total_files;
            stats.markdown_files += child_stats.markdown_files;
            stats.text_files += child_stats.text_files;
        }
        stats
    }
}

/// `path` as the open folder shows it: relative to `root`, or unchanged when it is not under it
/// (an external document).
pub(crate) fn relative_to(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

pub(crate) fn parent_key(root: &Path, path: &Path) -> PathBuf {
    path.parent()
        .and_then(|parent| parent.strip_prefix(root).ok())
        .unwrap_or(Path::new(""))
        .to_path_buf()
}

pub(crate) fn expand_file_ancestors(root: &Path, file: &Path, expanded: &mut BTreeSet<PathBuf>) {
    let mut folder = file.parent();
    while let Some(path) = folder.filter(|path| *path != root) {
        expanded.insert(path.to_path_buf());
        folder = path.parent();
    }
}

pub(crate) fn matching_files<'a>(
    root: &Path,
    files: &'a [PathBuf],
    query: &str,
) -> Vec<&'a PathBuf> {
    if query.trim().is_empty() {
        return files.iter().collect();
    }
    let matcher = SkimMatcherV2::default();
    let mut scored: Vec<(i64, &PathBuf)> = files
        .iter()
        .filter_map(|path| {
            let name = path.file_name()?.to_string_lossy();
            let relative = path.strip_prefix(root).ok()?.to_string_lossy();
            matcher
                .fuzzy_match(&name, query)
                .or_else(|| matcher.fuzzy_match(&relative, query))
                .map(|score| (score, path))
        })
        .collect();
    scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    scored.into_iter().map(|(_, path)| path).collect()
}

/// Returns the next visible row; arrow keys stop at either end.
pub(crate) fn selection_target<'a>(
    entries: &'a [NavEntry],
    selected: Option<&Path>,
    direction: isize,
) -> Option<&'a NavEntry> {
    if entries.is_empty() {
        return None;
    }
    let current = selected.and_then(|path| {
        entries
            .iter()
            .position(|candidate| candidate.path() == path)
    });
    let next = match (current, direction) {
        (Some(index), n) if n > 0 => (index + 1).min(entries.len() - 1),
        (Some(index), _) => index.saturating_sub(1),
        (None, n) if n < 0 => entries.len() - 1,
        (None, _) => 0,
    };
    Some(&entries[next])
}

/// Whether `path`'s row is highlighted: the keyboard cursor wins when set,
/// otherwise the open document's row is.
pub(crate) fn is_highlighted(cursor: Option<&Path>, open: Option<&Path>, path: &Path) -> bool {
    cursor.map_or_else(|| open == Some(path), |cursor| cursor == path)
}

#[cfg(test)]
mod tests {
    use super::{
        FolderNode, FolderStats, NavEntry, SearchScope, expand_file_ancestors, is_highlighted,
        matching_files, scan_content_matches, selection_target,
    };
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    #[test]
    fn search_scope_cycles_titles_content_both_and_back() {
        assert_eq!(SearchScope::Titles.toggled(), SearchScope::Content);
        assert_eq!(SearchScope::Content.toggled(), SearchScope::Both);
        assert_eq!(SearchScope::Both.toggled(), SearchScope::Titles);
        assert_eq!(SearchScope::default(), SearchScope::Titles);
    }

    #[test]
    fn only_content_and_both_need_the_background_scan() {
        assert!(!SearchScope::Titles.needs_content_scan());
        assert!(SearchScope::Content.needs_content_scan());
        assert!(SearchScope::Both.needs_content_scan());
    }

    #[test]
    fn content_search_matches_files_by_text_not_name() {
        let root = crate::testutil::scratch_dir("folder-content-search");
        let needle = root.join("needle.md");
        let haystack = root.join("haystack.md");
        std::fs::write(&needle, "# Title\nthe secret word is zephyr here").unwrap();
        std::fs::write(&haystack, "# zephyr\nnothing interesting").unwrap();
        let files = vec![needle.clone(), haystack.clone()];
        let matches = scan_content_matches(&files, "zephyr");
        assert_eq!(matches, {
            let mut expected = vec![needle, haystack];
            expected.sort();
            expected
        });
        assert!(scan_content_matches(&files, "nope").is_empty());
    }

    #[test]
    fn content_search_is_case_insensitive_and_an_empty_query_matches_every_file() {
        let root = crate::testutil::scratch_dir("folder-content-search-empty");
        let file = root.join("doc.md");
        std::fs::write(&file, "ZEPHYR").unwrap();
        let files = vec![file.clone()];
        assert_eq!(scan_content_matches(&files, "zephyr"), vec![file.clone()]);
        assert_eq!(scan_content_matches(&files, ""), vec![file]);
    }

    #[test]
    fn the_nav_is_flat_in_list_layout_or_while_searching() {
        use super::NavLayout::{List, Tree};
        assert!(!Tree.is_flat(""));
        assert!(!Tree.is_flat("   "));
        assert!(Tree.is_flat("notes"));
        assert!(List.is_flat(""));
        assert!(List.is_flat("notes"));
    }

    #[test]
    fn relative_to_strips_the_root_and_keeps_outside_paths_whole() {
        let root = Path::new("/notes");
        assert_eq!(
            super::relative_to(root, Path::new("/notes/a/b.md")),
            Path::new("a").join("b.md").display().to_string()
        );
        assert_eq!(
            super::relative_to(root, Path::new("/elsewhere/c.md")),
            Path::new("/elsewhere/c.md").display().to_string()
        );
    }

    #[test]
    fn folder_tree_starts_closed_and_reveals_nested_files_in_display_order() {
        let root = Path::new("/notes");
        let files = [
            "/notes/readme.md",
            "/notes/a/one.md",
            "/notes/a/b/two.md",
            "/notes/z/three.md",
        ]
        .map(PathBuf::from);
        let tree = FolderNode::from_files(root, &files);
        assert_eq!(
            tree.sorted_folders()
                .into_iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            ["a", "z"]
        );

        let mut expanded = BTreeSet::new();
        let mut visible = Vec::new();
        tree.visible_entries(root, &expanded, &mut visible);
        assert_eq!(
            visible,
            [
                NavEntry::Folder("/notes/a".into()),
                NavEntry::Folder("/notes/z".into()),
                NavEntry::File("/notes/readme.md".into())
            ]
        );

        expand_file_ancestors(root, Path::new("/notes/a/b/two.md"), &mut expanded);
        visible.clear();
        tree.visible_entries(root, &expanded, &mut visible);
        assert_eq!(
            visible,
            [
                NavEntry::Folder("/notes/a".into()),
                NavEntry::Folder("/notes/a/b".into()),
                NavEntry::File("/notes/a/b/two.md".into()),
                NavEntry::File("/notes/a/one.md".into()),
                NavEntry::Folder("/notes/z".into()),
                NavEntry::File("/notes/readme.md".into()),
            ]
        );
    }

    #[test]
    fn folders_starting_with_a_symbol_or_digit_sort_above_alphabetical_ones() {
        let root = Path::new("/notes");
        let files = [
            "/notes/zebra/a.md",
            "/notes/apple/a.md",
            "/notes/-dash/a.md",
            "/notes/_under/a.md",
            "/notes/01-second/a.md",
            "/notes/00-first/a.md",
        ]
        .map(PathBuf::from);
        let tree = FolderNode::from_files(root, &files);
        assert_eq!(
            tree.sorted_folders()
                .into_iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            ["-dash", "00-first", "01-second", "_under", "apple", "zebra"]
        );
    }

    #[test]
    fn stats_count_a_folders_files_directly_and_recursively() {
        let root = Path::new("/notes");
        let files =
            ["/notes/a/one.md", "/notes/a/notes.txt", "/notes/a/b/two.md"].map(PathBuf::from);
        let tree = FolderNode::from_files(root, &files);
        let a = tree.find(root, Path::new("/notes/a")).unwrap();
        assert_eq!(
            a.stats(),
            FolderStats {
                direct_folders: 1,
                direct_files: 2,
                total_files: 3,
                markdown_files: 2,
                text_files: 1,
            }
        );
        assert!(tree.find(root, Path::new("/notes/missing")).is_none());
    }

    #[test]
    fn the_sorting_fixture_folder_lists_symbols_and_digits_before_letters() {
        use crate::domain::walk::{ScanRules, collect_markdown_files};

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sorting");
        let files = collect_markdown_files(&root, &ScanRules::default());
        let tree = FolderNode::from_files(&root, &files);
        assert_eq!(
            tree.sorted_folders()
                .into_iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            [
                "!bang",
                "-dash",
                "00-first",
                "01-second",
                "_under",
                "apple",
                "zebra"
            ]
        );
    }

    #[test]
    fn keyboard_selection_follows_filtered_results_and_stops_at_ends() {
        let root = Path::new("/notes");
        let files =
            ["/notes/other.md", "/notes/a/guide.md", "/notes/b/guide.md"].map(PathBuf::from);
        let matches: Vec<NavEntry> = matching_files(root, &files, "guide")
            .into_iter()
            .cloned()
            .map(NavEntry::File)
            .collect();
        assert_eq!(matches.len(), 2);
        assert_eq!(selection_target(&matches, None, 1), Some(&matches[0]));
        assert_eq!(selection_target(&matches, None, -1), Some(&matches[1]));
        assert_eq!(
            selection_target(&matches, Some(matches[1].path()), 1),
            Some(&matches[1])
        );
        assert_eq!(
            selection_target(&matches, Some(matches[0].path()), -1),
            Some(&matches[0])
        );
    }

    #[test]
    fn the_cursor_overrides_the_open_document_highlight() {
        let a = Path::new("/n/a.md");
        let b = Path::new("/n/b.md");
        assert!(is_highlighted(None, Some(a), a));
        assert!(!is_highlighted(None, Some(a), b));
        assert!(is_highlighted(Some(b), Some(a), b));
        assert!(!is_highlighted(Some(b), Some(a), a));
    }
}
