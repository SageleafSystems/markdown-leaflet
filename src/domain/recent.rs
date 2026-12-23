// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Recent entries inside the open workspace shown at once (STORY-069 D2).
pub const HERE_CAP: usize = 8;
/// Recent entries from other workspaces shown at once (STORY-069 D2).
pub const ELSEWHERE_CAP: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecentKind {
    File,
    Folder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentItem {
    pub kind: RecentKind,
    pub path: PathBuf,
    #[serde(default)]
    pub selected: Option<PathBuf>,
    /// The workspace a `File` entry was opened in, so reopening it from another workspace
    /// restores that folder rather than just the file's immediate parent (STORY-069 D1/F3/F4).
    /// Unused for `Folder` entries, whose own `path` already is the workspace. `#[serde(default)]`
    /// so a `recent.toml` written before STORY-069 still loads (D8's fallback then applies).
    #[serde(default)]
    pub root: Option<PathBuf>,
}

impl RecentItem {
    /// A file remembered within the workspace rooted at `root`.
    pub fn file(path: PathBuf, root: PathBuf) -> Self {
        Self {
            kind: RecentKind::File,
            path,
            selected: None,
            root: Some(root),
        }
    }

    /// A folder remembered as its own workspace, with whichever file was last selected in it.
    pub fn folder(path: PathBuf, selected: Option<PathBuf>) -> Self {
        Self {
            kind: RecentKind::Folder,
            path,
            selected,
            root: None,
        }
    }

    /// The workspace this entry reopens into: a `Folder` entry's own path, a `File` entry's
    /// remembered `root`, or — for one saved before STORY-069 added `root` — its parent folder,
    /// matching the behavior before that field existed (D8).
    pub fn workspace_root(&self) -> PathBuf {
        match self.kind {
            RecentKind::Folder => self.path.clone(),
            RecentKind::File => self.root.clone().unwrap_or_else(|| {
                self.path
                    .parent()
                    .map_or_else(|| self.path.clone(), Path::to_path_buf)
            }),
        }
    }

    /// Used only by the macOS native Recent menu (`platform::native_menu`); the in-window Recent
    /// panel (`app::view::recent`) renders its rows directly instead.
    #[cfg(target_os = "macos")]
    pub fn label(&self) -> String {
        let name = self.path.file_name().unwrap_or_default().to_string_lossy();
        let parent = self.path.parent().unwrap_or(Path::new(""));
        let kind = match self.kind {
            RecentKind::File => "File",
            RecentKind::Folder => "Folder",
        };
        format!("{kind}: {name} — {}", parent.display())
    }

    /// Keep recent entries identifiable without letting a long path size every menu.
    pub fn compact_label(&self) -> String {
        let name = self.path.file_name().unwrap_or_default().to_string_lossy();
        let kind = match self.kind {
            RecentKind::File => "File",
            RecentKind::Folder => "Folder",
        };
        let mut short = name.chars().take(13).collect::<String>();
        if name.chars().count() > 13 {
            short.push('…');
        }
        format!("{kind}: {short}")
    }
}

#[derive(Default, Deserialize, Serialize)]
struct RecentStore {
    items: Vec<RecentItem>,
}

fn store_path() -> Option<PathBuf> {
    // Tests build a `State` and open files, which saves the list. They must never read or
    // overwrite the developer's real Recent list.
    if cfg!(test) {
        return None;
    }
    Some(dirs::config_dir()?.join("markdown-leaflet/recent.toml"))
}

pub fn load() -> Vec<RecentItem> {
    let Some(path) = store_path() else {
        return Vec::new();
    };
    std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| toml::from_str::<RecentStore>(&raw).ok())
        .unwrap_or_default()
        .items
        .into_iter()
        .filter(|item| item.path.exists())
        .collect()
}

/// Replaces any existing entry for the same path and moves it to the front. Only entries that
/// share the new item's workspace are capped (at the larger of the two display caps, so one has
/// room whichever group it lands in): a flurry of activity in one workspace must never evict
/// another's history (STORY-069 D2/F2).
pub fn remember(items: &mut Vec<RecentItem>, item: RecentItem) {
    items.retain(|previous| previous.path != item.path);
    let root = item.workspace_root();
    items.insert(0, item);
    let cap = HERE_CAP.max(ELSEWHERE_CAP);
    let mut kept = 0usize;
    items.retain(|entry| {
        if entry.workspace_root() != root {
            return true;
        }
        kept += 1;
        kept <= cap
    });
}

/// True when `path` is inside `root`, excluding `root` itself (STORY-069 D3/D4): the currently
/// open workspace's own entry is already on screen, so it never lists itself.
pub fn is_within(root: &Path, path: &Path) -> bool {
    path != root && path.starts_with(root)
}

/// Splits `items` (newest first) into the current workspace's entries and every other
/// workspace's, each capped so neither can crowd out the other (STORY-069 D2/D3/D4). `None`
/// when there is no open workspace (the Welcome screen), where Recent has no groups.
pub fn group<'a>(
    items: &'a [RecentItem],
    current_root: Option<&Path>,
) -> (Vec<&'a RecentItem>, Vec<&'a RecentItem>) {
    let Some(root) = current_root else {
        return (Vec::new(), Vec::new());
    };
    let mut here = Vec::new();
    let mut elsewhere = Vec::new();
    for item in items {
        if item.path == root {
            // The current root's own entry: already open, so never listed (D3).
            continue;
        }
        if is_within(root, &item.path) {
            if here.len() < HERE_CAP {
                here.push(item);
            }
        } else if elsewhere.len() < ELSEWHERE_CAP {
            elsewhere.push(item);
        }
    }
    (here, elsewhere)
}

/// The on-screen order — the current workspace's group, then every other workspace's — that
/// keyboard Up/Down walks, so it never drifts from what the panel actually shows (STORY-069 F7).
/// On the Welcome screen (`current_root: None`), that's `items` itself, capped like the current
/// workspace's own group.
pub fn grouped_order<'a>(
    items: &'a [RecentItem],
    current_root: Option<&Path>,
) -> Vec<&'a RecentItem> {
    if current_root.is_none() {
        return items.iter().take(HERE_CAP).collect();
    }
    let (here, elsewhere) = group(items, current_root);
    here.into_iter().chain(elsewhere).collect()
}

/// `items` rearranged to match `held`, the order already on screen, so picking a row does not
/// move it (STORY-070). Entries `held` has never seen stay newest first, ahead of the rest.
pub fn in_held_order(items: &[RecentItem], held: &[PathBuf]) -> Vec<RecentItem> {
    let mut ordered = items.to_vec();
    ordered.sort_by_key(|item| {
        held.iter()
            .position(|path| *path == item.path)
            .map_or(0, |index| index + 1)
    });
    ordered
}

pub fn save(items: &[RecentItem]) {
    let Some(path) = store_path() else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return;
    }
    if let Ok(raw) = toml::to_string(&RecentStore {
        items: items.to_vec(),
    }) {
        let _ = std::fs::write(path, raw);
    }
}

pub fn absolute(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(path)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_recent_path_replaces_older_entry_and_keeps_folder_selection() {
        let mut items = vec![RecentItem::folder(PathBuf::from("/notes"), None)];
        remember(
            &mut items,
            RecentItem::folder(
                PathBuf::from("/notes"),
                Some(PathBuf::from("/notes/today.md")),
            ),
        );
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].selected, Some(PathBuf::from("/notes/today.md")));
    }

    #[test]
    fn remembering_in_one_workspace_never_evicts_another() {
        let mut items = Vec::new();
        for n in 0..HERE_CAP {
            remember(
                &mut items,
                RecentItem::file(PathBuf::from(format!("/proj/a/{n}.md")), "/proj/a".into()),
            );
        }
        for n in 0..3 {
            remember(
                &mut items,
                RecentItem::file(PathBuf::from(format!("/proj/b/{n}.md")), "/proj/b".into()),
            );
        }
        let in_a = items
            .iter()
            .filter(|item| item.workspace_root() == Path::new("/proj/a"))
            .count();
        let in_b = items
            .iter()
            .filter(|item| item.workspace_root() == Path::new("/proj/b"))
            .count();
        assert_eq!(in_a, HERE_CAP, "workspace a kept its own full cap");
        assert_eq!(in_b, 3);
    }

    #[test]
    fn a_file_entry_with_no_stored_root_falls_back_to_its_parent() {
        let item = RecentItem {
            kind: RecentKind::File,
            path: PathBuf::from("/notes/today.md"),
            selected: None,
            root: None,
        };
        assert_eq!(item.workspace_root(), PathBuf::from("/notes"));
    }

    #[test]
    fn an_old_recent_toml_without_root_still_deserializes() {
        let toml = r#"
            [[items]]
            kind = "File"
            path = "/notes/today.md"
        "#;
        let store: RecentStore = toml::from_str(toml).unwrap();
        assert_eq!(store.items.len(), 1);
        assert_eq!(store.items[0].root, None);
    }

    #[test]
    fn grouping_separates_the_current_workspace_from_everywhere_else() {
        let items = vec![
            RecentItem::folder(PathBuf::from("/proj"), None),
            RecentItem::file(PathBuf::from("/proj/docs/a.md"), "/proj".into()),
            RecentItem::file(PathBuf::from("/other/b.md"), "/other".into()),
        ];
        let (here, elsewhere) = group(&items, Some(Path::new("/proj")));
        // The current root's own entry is excluded (D3); a nested file counts as here (D4).
        assert_eq!(here, vec![&items[1]]);
        assert_eq!(elsewhere, vec![&items[2]]);
    }

    #[test]
    fn each_group_is_capped_independently() {
        let mut items = Vec::new();
        for n in 0..(HERE_CAP + 2) {
            items.push(RecentItem::file(
                PathBuf::from(format!("/proj/{n}.md")),
                "/proj".into(),
            ));
        }
        for n in 0..(ELSEWHERE_CAP + 2) {
            items.push(RecentItem::file(
                PathBuf::from(format!("/other/{n}.md")),
                "/other".into(),
            ));
        }
        let (here, elsewhere) = group(&items, Some(Path::new("/proj")));
        assert_eq!(here.len(), HERE_CAP);
        assert_eq!(elsewhere.len(), ELSEWHERE_CAP);
    }

    #[test]
    #[cfg(unix)]
    fn grouping_is_symlink_aware_because_paths_are_canonicalized_before_it_runs() {
        let real = crate::testutil::scratch_dir("recent-symlink-real");
        std::fs::write(real.join("a.md"), "# a").unwrap();
        let link_dir = crate::testutil::scratch_dir("recent-symlink-link");
        let link = link_dir.join("via-link");
        std::os::unix::fs::symlink(&*real, &link).unwrap();
        // The file is remembered through the symlinked path, as a user navigating via a symlink
        // would see it — `absolute` (used by `State::remember`/`remember_file_in`) resolves it to
        // the real path before it is ever stored (STORY-069 D4/F6).
        let item = RecentItem::file(absolute(&link.join("a.md")), absolute(&link));
        let real_canonical = std::fs::canonicalize(&*real).unwrap();
        let items = [item];
        let (here, elsewhere) = group(&items, Some(&real_canonical));
        assert_eq!(
            here.len(),
            1,
            "the symlinked file is recognized as inside the real root"
        );
        assert!(elsewhere.is_empty());
    }

    #[test]
    fn with_no_open_workspace_grouped_order_is_the_plain_list_capped() {
        let mut items = Vec::new();
        for n in 0..(HERE_CAP + 2) {
            items.push(RecentItem::folder(PathBuf::from(format!("/w{n}")), None));
        }
        assert_eq!(grouped_order(&items, None).len(), HERE_CAP);
    }
}
