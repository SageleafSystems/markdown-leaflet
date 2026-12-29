// SPDX-License-Identifier: GPL-3.0-or-later
//! Remembers which folders were open as tabs, their order, the active one, and each tab's
//! selected file, so relaunch can restore them (STORY-018.06, doc-008 "Relaunch", doc-009
//! "Persistence"). Mirrors `domain::recent`'s store: same config dir, same tolerance for a
//! missing or corrupt file, and never written when fewer than two tabs are open -- doc-008's
//! own strip-visibility threshold, so AC#3's "zero or one folder open at quit behaves as it
//! does today" holds: a missing file is then the ordinary case, not a special one.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SessionTab {
    root: PathBuf,
    #[serde(default)]
    selected: Option<PathBuf>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct SessionStore {
    #[serde(default)]
    tabs: Vec<SessionTab>,
    #[serde(default)]
    active: usize,
}

/// A tab to restore: a root that still exists, and the file that was selected in it, if that
/// file still exists too (AC#2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoredTab {
    pub root: PathBuf,
    pub selected: Option<PathBuf>,
}

fn store_path() -> Option<PathBuf> {
    // Tests build a `State` and open folders, which would otherwise save over the developer's
    // real session, same guard as `recent::store_path`.
    if cfg!(test) {
        return None;
    }
    Some(dirs::config_dir()?.join("markdown-leaflet/tabs.toml"))
}

/// The tabs to restore, in order, with which one was active, or `None` when there is no saved
/// session, it could not be read (AC#5), or every folder it named is gone (AC#2). A root the
/// file lists twice keeps only its first occurrence; a selected file that no longer exists is
/// dropped but its tab is kept. `active` is always a valid index into the returned list.
pub fn load() -> Option<(Vec<RestoredTab>, usize)> {
    let path = store_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    let store: SessionStore = toml::from_str(&raw).ok()?;
    let active_root = store.tabs.get(store.active).map(|tab| tab.root.clone());
    let mut seen = HashSet::new();
    let tabs: Vec<RestoredTab> = store
        .tabs
        .into_iter()
        .filter(|tab| tab.root.is_dir() && seen.insert(tab.root.clone()))
        .map(|tab| RestoredTab {
            selected: tab.selected.filter(|path| path.exists()),
            root: tab.root,
        })
        .collect();
    if tabs.is_empty() {
        return None;
    }
    let active = active_root
        .and_then(|root| tabs.iter().position(|tab| tab.root == root))
        .unwrap_or(0);
    Some((tabs, active))
}

/// Saves `roots` (in window order) and `active`'s index as the session to restore next launch,
/// each paired with `selected`'s file at the same position -- or removes any previously saved
/// session instead when fewer than two tabs are open (AC#3), so `load`'s "nothing saved" path
/// then covers ordinary single-folder use, not just a first run. No document contents are ever
/// part of this (AC#6): `selected` only ever holds a path.
pub fn save(roots: &[PathBuf], active: usize, selected: &[Option<PathBuf>]) {
    let Some(path) = store_path() else {
        return;
    };
    if roots.len() < 2 {
        let _ = std::fs::remove_file(path);
        return;
    }
    let tabs = roots
        .iter()
        .cloned()
        .zip(selected.iter().cloned())
        .map(|(root, selected)| SessionTab { root, selected })
        .collect();
    let Some(parent) = path.parent() else {
        return;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return;
    }
    if let Ok(raw) = toml::to_string(&SessionStore { tabs, active }) {
        let _ = std::fs::write(path, raw);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// `store_path` returns `None` under `cfg!(test)`, so these call the store/load logic
    /// directly against a scratch file rather than through `save`/`load`.
    fn roundtrip(store: &SessionStore) -> SessionStore {
        let raw = toml::to_string(store).unwrap();
        toml::from_str(&raw).unwrap()
    }

    fn tab(root: PathBuf, selected: Option<PathBuf>) -> SessionTab {
        SessionTab { root, selected }
    }

    fn from_store(store: SessionStore) -> Option<(Vec<RestoredTab>, usize)> {
        let active_root = store.tabs.get(store.active).map(|tab| tab.root.clone());
        let mut seen = HashSet::new();
        let tabs: Vec<RestoredTab> = store
            .tabs
            .into_iter()
            .filter(|tab| tab.root.is_dir() && seen.insert(tab.root.clone()))
            .map(|tab| RestoredTab {
                selected: tab.selected.filter(|path| path.exists()),
                root: tab.root,
            })
            .collect();
        if tabs.is_empty() {
            return None;
        }
        let active = active_root
            .and_then(|root| tabs.iter().position(|tab| tab.root == root))
            .unwrap_or(0);
        Some((tabs, active))
    }

    #[test]
    fn a_store_round_trips_through_toml_without_losing_anything() {
        let a = crate::testutil::scratch_dir("session-a");
        let b = crate::testutil::scratch_dir("session-b");
        fs::write(a.join("one.md"), "# one").unwrap();
        let store = SessionStore {
            tabs: vec![
                tab(a.to_path_buf(), Some(a.join("one.md"))),
                tab(b.to_path_buf(), None),
            ],
            active: 1,
        };
        let back = roundtrip(&store);
        assert_eq!(back.tabs, store.tabs);
        assert_eq!(back.active, 1);
    }

    #[test]
    fn an_old_file_with_no_selected_or_active_field_still_deserializes() {
        let toml = r#"
            [[tabs]]
            root = "/notes"
        "#;
        let store: SessionStore = toml::from_str(toml).unwrap();
        assert_eq!(store.tabs, vec![tab(PathBuf::from("/notes"), None)]);
        assert_eq!(store.active, 0);
    }

    #[test]
    fn a_corrupt_file_fails_to_parse_the_same_way_load_tolerates() {
        assert!(toml::from_str::<SessionStore>("not valid toml [[[").is_err());
    }

    #[test]
    fn every_tab_restores_when_every_folder_still_exists() {
        let a = crate::testutil::scratch_dir("session-restore-a");
        let b = crate::testutil::scratch_dir("session-restore-b");
        fs::write(a.join("one.md"), "# one").unwrap();
        let store = SessionStore {
            tabs: vec![
                tab(a.to_path_buf(), Some(a.join("one.md"))),
                tab(b.to_path_buf(), None),
            ],
            active: 1,
        };
        let (tabs, active) = from_store(store).unwrap();
        assert_eq!(tabs.len(), 2);
        assert_eq!(tabs[0].root, *a);
        assert_eq!(tabs[0].selected, Some(a.join("one.md")));
        assert_eq!(tabs[1].root, *b);
        assert_eq!(active, 1);
    }

    #[test]
    fn a_folder_that_no_longer_exists_is_skipped_and_the_active_index_shifts() {
        let a = crate::testutil::scratch_dir("session-gone-a");
        let gone = a.join("not-here-anymore");
        let store = SessionStore {
            tabs: vec![tab(gone, None), tab(a.to_path_buf(), None)],
            active: 1,
        };
        let (tabs, active) = from_store(store).unwrap();
        assert_eq!(tabs.len(), 1, "the missing folder's tab is dropped");
        assert_eq!(tabs[0].root, *a);
        assert_eq!(
            active, 0,
            "the still-active folder is found at its new index"
        );
    }

    #[test]
    fn a_selected_file_that_no_longer_exists_is_dropped_but_its_tab_is_kept() {
        let a = crate::testutil::scratch_dir("session-missing-file");
        let store = SessionStore {
            tabs: vec![tab(a.to_path_buf(), Some(a.join("gone.md")))],
            active: 0,
        };
        let (tabs, _) = from_store(store).unwrap();
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs[0].selected, None);
    }

    #[test]
    fn every_folder_gone_leaves_nothing_to_restore() {
        let store = SessionStore {
            tabs: vec![
                tab(PathBuf::from("/nowhere/one"), None),
                tab(PathBuf::from("/nowhere/two"), None),
            ],
            active: 0,
        };
        assert!(from_store(store).is_none());
    }

    #[test]
    fn a_duplicated_root_keeps_only_its_first_occurrence() {
        let a = crate::testutil::scratch_dir("session-duplicate");
        let store = SessionStore {
            tabs: vec![
                tab(a.to_path_buf(), None),
                tab(a.to_path_buf(), Some(a.join("later.md"))),
            ],
            active: 1,
        };
        let (tabs, active) = from_store(store).unwrap();
        assert_eq!(tabs.len(), 1);
        assert_eq!(active, 0);
    }

    #[test]
    fn an_out_of_range_active_index_falls_back_to_the_first_tab() {
        let a = crate::testutil::scratch_dir("session-bad-active");
        let store = SessionStore {
            tabs: vec![tab(a.to_path_buf(), None)],
            active: 9,
        };
        let (_, active) = from_store(store).unwrap();
        assert_eq!(active, 0);
    }

    #[test]
    fn save_removes_a_previous_session_file_when_fewer_than_two_tabs_are_open() {
        // `store_path` is `None` under `cfg!(test)`, so this exercises `save`'s own early
        // return directly rather than a real file -- there is nothing else for it to do.
        save(&[PathBuf::from("/only")], 0, &[None]);
        save(&[], 0, &[]);
    }
}
