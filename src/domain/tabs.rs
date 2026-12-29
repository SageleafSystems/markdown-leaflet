// SPDX-License-Identifier: GPL-3.0-or-later
//! Which folders are open as tabs, in what order, and which is active — without any UI or I/O.
//! Everything else a tab carries (its tree, document, scroll position…) is parked and restored
//! around this (STORY-018.02); this type only tracks the roots themselves (doc-008, doc-009).

use super::focus;
use std::path::{Path, PathBuf};

/// The open folder tabs, in window order, with the active one (if any). Empty with no folders
/// open; `active` is `Some` exactly when `tabs` is non-empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TabSet {
    tabs: Vec<PathBuf>,
    active: Option<usize>,
}

/// What `add` or `replace_active` did: made a new tab, or focused one that already existed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focused {
    Added(usize),
    AlreadyOpen(usize),
}

/// A tab's label: its folder name, plus the parent folder's name when another open tab's folder
/// shares it (doc-008's disambiguation hint).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabLabel {
    pub name: String,
    pub parent: Option<String>,
}

impl TabSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    #[allow(dead_code)] // Exercised by tests only so far; no production caller needs it yet.
    pub fn roots(&self) -> &[PathBuf] {
        &self.tabs
    }

    pub fn active_index(&self) -> Option<usize> {
        self.active
    }

    #[allow(dead_code)] // Exercised by tests only so far; no production caller needs it yet.
    pub fn active_root(&self) -> Option<&Path> {
        self.active.map(|index| self.tabs[index].as_path())
    }

    /// The tab whose root is `path`, or whose root is an ancestor of it; the deepest root wins
    /// when more than one matches (nested roots are unusual, but never ambiguous here).
    pub fn find(&self, path: &Path) -> Option<usize> {
        self.tabs
            .iter()
            .enumerate()
            .filter(|(_, root)| path.starts_with(root.as_path()))
            .max_by_key(|(_, root)| root.as_os_str().len())
            .map(|(index, _)| index)
    }

    /// The tab whose root is exactly `root` — distinct from `find`, which also matches a
    /// descendant path: a folder nested inside an open tab's tree still gets its own tab.
    pub fn index_of_root(&self, root: &Path) -> Option<usize> {
        self.tabs.iter().position(|existing| existing == root)
    }

    /// Opens `root` as a new tab and focuses it, unless it is already open, in which case its
    /// existing tab is focused instead (a folder appears only once).
    pub fn add(&mut self, root: PathBuf) -> Focused {
        if let Some(index) = self.index_of_root(&root) {
            self.active = Some(index);
            return Focused::AlreadyOpen(index);
        }
        self.tabs.push(root);
        let index = self.tabs.len() - 1;
        self.active = Some(index);
        Focused::Added(index)
    }

    /// Replaces the active tab's root with `root` — unless `root` already has its own tab, in
    /// which case that tab is focused instead and the active tab is left alone, or there is no
    /// active tab yet, in which case this just adds one.
    pub fn replace_active(&mut self, root: PathBuf) -> Focused {
        let Some(active) = self.active else {
            return self.add(root);
        };
        if let Some(index) = self.index_of_root(&root)
            && index != active
        {
            self.active = Some(index);
            return Focused::AlreadyOpen(index);
        }
        self.tabs[active] = root;
        Focused::Added(active)
    }

    /// Focuses the tab at `index`, if there is one.
    pub fn focus(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active = Some(index);
        }
    }

    /// Closes the tab at `index`. The tab that slides into its place becomes active, or the one
    /// before it if it was last; `None` once nothing is left open.
    pub fn close(&mut self, index: usize) -> Option<usize> {
        if index >= self.tabs.len() {
            return self.active;
        }
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            self.active = None;
            return None;
        }
        let active = self.active.unwrap_or(0);
        let active = match active {
            same if same == index => index.min(self.tabs.len() - 1),
            after if after > index => after - 1,
            before => before,
        };
        self.active = Some(active);
        self.active
    }

    /// Moves to the next tab, wrapping to the first.
    #[allow(dead_code)] // Awaits STORY-018.05's Ctrl+Tab/Ctrl+Shift+Tab keyboard commands.
    pub fn next(&mut self) -> Option<usize> {
        self.active = focus::next(self.active, self.tabs.len());
        self.active
    }

    /// Moves to the previous tab, wrapping to the last.
    #[allow(dead_code)] // Awaits STORY-018.05's Ctrl+Tab/Ctrl+Shift+Tab keyboard commands.
    pub fn previous(&mut self) -> Option<usize> {
        self.active = focus::previous(self.active, self.tabs.len());
        self.active
    }

    /// One label per tab, in order, each with the parent folder's name filled in only when
    /// another tab's folder shares its name.
    pub fn labels(&self) -> Vec<TabLabel> {
        let names: Vec<String> = self.tabs.iter().map(|root| folder_name(root)).collect();
        names
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let shared = names.iter().filter(|other| *other == name).count() > 1;
                let parent = shared
                    .then(|| self.tabs[index].parent())
                    .flatten()
                    .map(folder_name);
                TabLabel {
                    name: name.clone(),
                    parent,
                }
            })
            .collect()
    }
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(path: &str) -> PathBuf {
        PathBuf::from(path)
    }

    #[test]
    fn a_new_set_is_empty_with_nothing_active() {
        let tabs = TabSet::new();
        assert!(tabs.is_empty());
        assert_eq!(tabs.len(), 0);
        assert_eq!(tabs.active_index(), None);
        assert_eq!(tabs.active_root(), None);
    }

    #[test]
    fn add_appends_in_order_and_focuses_the_new_tab() {
        let mut tabs = TabSet::new();
        assert_eq!(tabs.add(path("/a")), Focused::Added(0));
        assert_eq!(tabs.add(path("/b")), Focused::Added(1));
        assert_eq!(tabs.roots(), [path("/a"), path("/b")]);
        assert_eq!(tabs.active_index(), Some(1));
        assert_eq!(tabs.active_root(), Some(path("/b").as_path()));
    }

    #[test]
    fn adding_an_already_open_folder_focuses_it_instead_of_duplicating() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        tabs.add(path("/b"));
        assert_eq!(tabs.add(path("/a")), Focused::AlreadyOpen(0));
        assert_eq!(tabs.len(), 2);
        assert_eq!(tabs.active_index(), Some(0));
    }

    #[test]
    fn adding_a_folder_nested_inside_an_open_tab_still_gets_its_own_tab() {
        let mut tabs = TabSet::new();
        tabs.add(path("/home/sam/code"));
        assert_eq!(
            tabs.add(path("/home/sam/code/subproject")),
            Focused::Added(1)
        );
        assert_eq!(
            tabs.roots(),
            [path("/home/sam/code"), path("/home/sam/code/subproject")]
        );
    }

    #[test]
    fn focus_switches_the_active_tab_and_ignores_an_out_of_range_index() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        tabs.add(path("/b"));
        tabs.focus(0);
        assert_eq!(tabs.active_index(), Some(0));
        tabs.focus(99);
        assert_eq!(tabs.active_index(), Some(0));
    }

    #[test]
    fn replace_active_changes_the_active_tabs_root_in_place() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        tabs.add(path("/b"));
        tabs.focus(0);
        assert_eq!(tabs.replace_active(path("/c")), Focused::Added(0));
        assert_eq!(tabs.roots(), [path("/c"), path("/b")]);
        assert_eq!(tabs.active_index(), Some(0));
    }

    #[test]
    fn replace_active_with_no_active_tab_adds_one() {
        let mut tabs = TabSet::new();
        assert_eq!(tabs.replace_active(path("/a")), Focused::Added(0));
        assert_eq!(tabs.roots(), [path("/a")]);
        assert_eq!(tabs.active_index(), Some(0));
    }

    #[test]
    fn replacing_active_with_a_folder_open_elsewhere_focuses_that_tab_and_leaves_active_alone() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        tabs.add(path("/b"));
        tabs.focus(0);
        assert_eq!(tabs.replace_active(path("/b")), Focused::AlreadyOpen(1));
        assert_eq!(tabs.roots(), [path("/a"), path("/b")]);
        assert_eq!(tabs.active_index(), Some(1));
    }

    #[test]
    fn replacing_active_with_its_own_root_is_a_no_op_add() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        assert_eq!(tabs.replace_active(path("/a")), Focused::Added(0));
        assert_eq!(tabs.roots(), [path("/a")]);
        assert_eq!(tabs.active_index(), Some(0));
    }

    #[test]
    fn closing_a_middle_tab_activates_the_one_that_slides_into_its_place() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        tabs.add(path("/b"));
        tabs.add(path("/c"));
        tabs.focus(1);
        assert_eq!(tabs.close(1), Some(1));
        assert_eq!(tabs.roots(), [path("/a"), path("/c")]);
        assert_eq!(tabs.active_root(), Some(path("/c").as_path()));
    }

    #[test]
    fn closing_the_last_tab_activates_the_one_before_it() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        tabs.add(path("/b"));
        tabs.add(path("/c"));
        tabs.focus(2);
        assert_eq!(tabs.close(2), Some(1));
        assert_eq!(tabs.roots(), [path("/a"), path("/b")]);
    }

    #[test]
    fn closing_an_inactive_tab_shifts_the_active_index_without_changing_the_active_root() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        tabs.add(path("/b"));
        tabs.add(path("/c"));
        tabs.focus(2);
        assert_eq!(tabs.close(0), Some(1));
        assert_eq!(tabs.active_root(), Some(path("/c").as_path()));
    }

    #[test]
    fn closing_the_only_tab_leaves_none_open() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        assert_eq!(tabs.close(0), None);
        assert!(tabs.is_empty());
        assert_eq!(tabs.active_index(), None);
    }

    #[test]
    fn closing_an_out_of_range_index_changes_nothing() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        assert_eq!(tabs.close(5), Some(0));
        assert_eq!(tabs.len(), 1);
    }

    #[test]
    fn next_and_previous_wrap_around() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a"));
        tabs.add(path("/b"));
        tabs.add(path("/c"));
        tabs.focus(0);
        assert_eq!(tabs.next(), Some(1));
        assert_eq!(tabs.next(), Some(2));
        assert_eq!(tabs.next(), Some(0));
        assert_eq!(tabs.previous(), Some(2));
    }

    #[test]
    fn next_and_previous_on_an_empty_set_find_nothing_to_focus() {
        let mut tabs = TabSet::new();
        assert_eq!(tabs.next(), None);
        assert_eq!(tabs.previous(), None);
    }

    #[test]
    fn find_matches_the_root_itself_and_a_path_inside_it_but_not_outside() {
        let mut tabs = TabSet::new();
        tabs.add(path("/home/sam/notes"));
        tabs.add(path("/home/sam/work"));
        assert_eq!(tabs.find(&path("/home/sam/notes")), Some(0));
        assert_eq!(tabs.find(&path("/home/sam/notes/a.md")), Some(0));
        assert_eq!(tabs.find(&path("/home/sam/work/b.md")), Some(1));
        assert_eq!(tabs.find(&path("/home/sam/elsewhere/c.md")), None);
    }

    #[test]
    fn find_picks_the_deepest_matching_root_when_tabs_are_nested() {
        let mut tabs = TabSet::new();
        tabs.add(path("/home/sam"));
        tabs.add(path("/home/sam/notes"));
        assert_eq!(tabs.find(&path("/home/sam/notes/a.md")), Some(1));
        assert_eq!(tabs.find(&path("/home/sam/other.md")), Some(0));
    }

    #[test]
    fn labels_use_the_folder_name_alone_when_no_two_tabs_share_one() {
        let mut tabs = TabSet::new();
        tabs.add(path("/home/sam/notes"));
        tabs.add(path("/home/sam/work"));
        assert_eq!(
            tabs.labels(),
            vec![
                TabLabel {
                    name: "notes".into(),
                    parent: None
                },
                TabLabel {
                    name: "work".into(),
                    parent: None
                },
            ]
        );
    }

    #[test]
    fn labels_add_the_parent_name_when_two_folders_share_a_name() {
        let mut tabs = TabSet::new();
        tabs.add(path("/home/sam/org/notes"));
        tabs.add(path("/home/sam/team/notes"));
        tabs.add(path("/home/sam/other"));
        assert_eq!(
            tabs.labels(),
            vec![
                TabLabel {
                    name: "notes".into(),
                    parent: Some("org".into())
                },
                TabLabel {
                    name: "notes".into(),
                    parent: Some("team".into())
                },
                TabLabel {
                    name: "other".into(),
                    parent: None
                },
            ]
        );
    }

    #[test]
    fn labels_handle_three_tabs_sharing_one_name() {
        let mut tabs = TabSet::new();
        tabs.add(path("/a/notes"));
        tabs.add(path("/b/notes"));
        tabs.add(path("/c/notes"));
        let labels = tabs.labels();
        assert_eq!(
            labels
                .iter()
                .map(|l| l.parent.as_deref())
                .collect::<Vec<_>>(),
            [Some("a"), Some("b"), Some("c")]
        );
    }
}
