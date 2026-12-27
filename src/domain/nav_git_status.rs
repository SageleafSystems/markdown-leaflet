// SPDX-License-Identifier: GPL-3.0-or-later
//! Per-file git status for the file nav gutter (STORY-077): a pure map from each changed path's
//! *nav* path (what `folder_file_row` renders) to the state its gutter and ancestor folders
//! show, built once from `GitWorkspaceStatus` rather than re-derived per row per frame (S7).

use crate::domain::git::{ChangeKind, ChangeState, GitWorkspaceStatus};
use crate::domain::walk::{ScanRules, is_listed};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A file row's gutter state: which slot(s) light up, and with which icon. Cannot express
/// "nothing changed" (S10) -- a path absent from [`NavGitStatus`]'s map is clean or ignored, and
/// the caller never builds this variant for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GutterStatus {
    Staged(ChangeKind),
    Unstaged(ChangeKind),
    Both {
        staged: ChangeKind,
        unstaged: ChangeKind,
    },
    Conflicted,
}

impl GutterStatus {
    /// Whether this status lights the left (staged, green) slot.
    pub fn is_staged(self) -> bool {
        matches!(self, Self::Staged(_) | Self::Both { .. })
    }

    /// Whether this status lights the right (unstaged, red) slot -- unstaged, untracked, or
    /// conflicted all read as "red" (the spec's folder-dot rule).
    pub fn is_unstaged(self) -> bool {
        matches!(
            self,
            Self::Unstaged(_) | Self::Both { .. } | Self::Conflicted
        )
    }
}

/// Whether a folder (at any depth) contains staged and/or unstaged changes, for its gutter dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FolderRollup {
    pub staged: bool,
    pub unstaged: bool,
}

impl FolderRollup {
    /// `None` when nothing changed below (no dot to draw).
    pub fn is_empty(self) -> bool {
        !self.staged && !self.unstaged
    }
}

/// The open workspace's per-file and per-folder git gutter state, keyed by nav path (the
/// absolute path under the workspace root that `folder_file_row`/`folder_tree_rows` already
/// pass around).
#[derive(Debug, Clone, Default)]
pub struct NavGitStatus {
    files: BTreeMap<PathBuf, GutterStatus>,
    folders: BTreeMap<PathBuf, FolderRollup>,
}

impl NavGitStatus {
    /// Builds the map from `status`'s already-fetched changed files: no I/O, called once per
    /// nav paint rather than per row.
    pub fn build(status: &GitWorkspaceStatus, rules: &ScanRules) -> Self {
        let mut files = BTreeMap::new();
        for file in &status.changed_files {
            if let Some(nav_path) =
                nav_path(&status.workspace_path, &status.workspace_prefix, &file.path)
            {
                merge_file(&mut files, nav_path, file.state, file.kind);
            }
        }
        let mut folders: BTreeMap<PathBuf, FolderRollup> = BTreeMap::new();
        for (path, gutter) in &files {
            if !is_listed(&status.workspace_path, path, rules) {
                continue;
            }
            let mut ancestor = path.parent();
            while let Some(dir) = ancestor.filter(|dir| *dir != status.workspace_path) {
                let entry = folders.entry(dir.to_path_buf()).or_default();
                entry.staged |= gutter.is_staged();
                entry.unstaged |= gutter.is_unstaged();
                ancestor = dir.parent();
            }
        }
        Self { files, folders }
    }

    /// `path`'s own gutter state, or `None` for a clean or ignored file.
    pub fn file(&self, path: &Path) -> Option<GutterStatus> {
        self.files.get(path).copied()
    }

    /// `path`'s rollup (whatever is staged/unstaged anywhere below it), or `None` with nothing
    /// to show.
    pub fn folder(&self, path: &Path) -> Option<FolderRollup> {
        self.folders.get(path).copied().filter(|r| !r.is_empty())
    }
}

/// `repo_relative` (as `GitWorkspaceStatus::changed_files` reports it, relative to `repo_root`)
/// to the absolute nav path under `workspace_root`, via the prefix `git rev-parse --show-prefix`
/// already resolved from `workspace_root` -- `None` for a change outside the open workspace (a
/// repo subfolder was opened, and this path lies elsewhere in the repo).
fn nav_path(workspace_root: &Path, prefix: &str, repo_relative: &Path) -> Option<PathBuf> {
    let relative = repo_relative.strip_prefix(prefix).ok()?;
    Some(workspace_root.join(relative))
}

/// Folds one `(state, kind)` entry for `path` into the map, merging a second entry for the same
/// path (a partially staged file, or a staged-delete paired with a same-path untracked re-add)
/// into [`GutterStatus::Both`] rather than overwriting it (S10 -- see the module doc).
#[allow(clippy::expect_used)]
fn merge_file(
    map: &mut BTreeMap<PathBuf, GutterStatus>,
    path: PathBuf,
    state: ChangeState,
    kind: Option<ChangeKind>,
) {
    if state == ChangeState::Conflicted {
        map.insert(path, GutterStatus::Conflicted);
        return;
    }
    // Only ChangeState::Conflicted carries no kind, handled above.
    let kind = kind.expect("a non-conflicted ChangedFile always carries a kind");
    let staged_side = state == ChangeState::Staged;
    let next = match map.remove(&path) {
        Some(GutterStatus::Conflicted) => GutterStatus::Conflicted,
        Some(GutterStatus::Staged(staged)) if !staged_side => GutterStatus::Both {
            staged,
            unstaged: kind,
        },
        Some(GutterStatus::Unstaged(unstaged)) if staged_side => GutterStatus::Both {
            staged: kind,
            unstaged,
        },
        Some(GutterStatus::Both { unstaged, .. }) if staged_side => GutterStatus::Both {
            staged: kind,
            unstaged,
        },
        Some(GutterStatus::Both { staged, .. }) => GutterStatus::Both {
            staged,
            unstaged: kind,
        },
        // No prior entry, or (porcelain invariants aside) a second entry on the same side: the
        // later one wins rather than panicking (S14: this is informational UI, not a boundary
        // worth failing on).
        None | Some(GutterStatus::Staged(_)) | Some(GutterStatus::Unstaged(_)) => {
            if staged_side {
                GutterStatus::Staged(kind)
            } else {
                GutterStatus::Unstaged(kind)
            }
        }
    };
    map.insert(path, next);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::git::{ChangedFile, GitHead};

    fn status(
        workspace_path: &str,
        prefix: &str,
        changed_files: Vec<ChangedFile>,
    ) -> GitWorkspaceStatus {
        GitWorkspaceStatus {
            repo_root: PathBuf::from("/repo"),
            workspace_path: PathBuf::from(workspace_path),
            workspace_prefix: prefix.to_string(),
            branch: GitHead::Branch("main".into()),
            upstream: None,
            ahead: None,
            behind: None,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            conflicted: 0,
            changed_files,
        }
    }

    fn changed(path: &str, state: ChangeState, kind: Option<ChangeKind>) -> ChangedFile {
        ChangedFile {
            path: PathBuf::from(path),
            state,
            kind,
        }
    }

    #[test]
    fn a_staged_and_unstaged_entry_for_the_same_path_merges_to_both() {
        let status = status(
            "/repo",
            "",
            vec![
                changed("a.md", ChangeState::Staged, Some(ChangeKind::Deleted)),
                changed("a.md", ChangeState::Untracked, Some(ChangeKind::Untracked)),
            ],
        );
        let nav = NavGitStatus::build(&status, &ScanRules::default());
        assert_eq!(
            nav.file(Path::new("/repo/a.md")),
            Some(GutterStatus::Both {
                staged: ChangeKind::Deleted,
                unstaged: ChangeKind::Untracked,
            })
        );
    }

    #[test]
    fn a_conflicted_entry_stays_conflicted_however_it_arrives() {
        let status = status(
            "/repo",
            "",
            vec![changed("a.md", ChangeState::Conflicted, None)],
        );
        let nav = NavGitStatus::build(&status, &ScanRules::default());
        assert_eq!(
            nav.file(Path::new("/repo/a.md")),
            Some(GutterStatus::Conflicted)
        );
    }

    #[test]
    fn a_path_outside_the_workspace_prefix_is_not_in_the_nav_map() {
        // The workspace was opened at "sub/", but this change lies elsewhere in the repo.
        let status = status(
            "/repo/sub",
            "sub/",
            vec![changed(
                "other/a.md",
                ChangeState::Unstaged,
                Some(ChangeKind::Modified),
            )],
        );
        let nav = NavGitStatus::build(&status, &ScanRules::default());
        assert_eq!(nav.file(Path::new("/repo/sub/other/a.md")), None);
        assert!(nav.folder(Path::new("/repo/sub/other")).is_none());
    }

    #[test]
    fn a_change_under_the_workspace_prefix_maps_to_its_nav_path() {
        let status = status(
            "/repo/sub",
            "sub/",
            vec![changed(
                "sub/a.md",
                ChangeState::Unstaged,
                Some(ChangeKind::Modified),
            )],
        );
        let nav = NavGitStatus::build(&status, &ScanRules::default());
        assert_eq!(
            nav.file(Path::new("/repo/sub/a.md")),
            Some(GutterStatus::Unstaged(ChangeKind::Modified))
        );
    }

    #[test]
    fn a_folder_rolls_up_a_staged_and_an_unstaged_change_at_different_depths() {
        let status = status(
            "/repo",
            "",
            vec![
                changed(
                    "docs/guide/install.md",
                    ChangeState::Staged,
                    Some(ChangeKind::Added),
                ),
                changed(
                    "docs/readme.md",
                    ChangeState::Unstaged,
                    Some(ChangeKind::Modified),
                ),
            ],
        );
        let nav = NavGitStatus::build(&status, &ScanRules::default());
        assert_eq!(
            nav.folder(Path::new("/repo/docs")),
            Some(FolderRollup {
                staged: true,
                unstaged: true,
            })
        );
        assert_eq!(
            nav.folder(Path::new("/repo/docs/guide")),
            Some(FolderRollup {
                staged: true,
                unstaged: false,
            })
        );
        assert!(
            nav.folder(Path::new("/repo")).is_none(),
            "the root itself has no row"
        );
    }

    #[test]
    fn a_change_to_an_unlisted_type_does_not_mark_its_folder() {
        let status = status(
            "/repo",
            "",
            vec![changed(
                "src/main.rs",
                ChangeState::Unstaged,
                Some(ChangeKind::Modified),
            )],
        );
        let nav = NavGitStatus::build(&status, &ScanRules::default());
        assert!(nav.folder(Path::new("/repo/src")).is_none());
        // The file's own gutter is unaffected by the folder-rollup type filter -- the row is
        // only ever drawn for files the nav lists in the first place.
        assert_eq!(
            nav.file(Path::new("/repo/src/main.rs")),
            Some(GutterStatus::Unstaged(ChangeKind::Modified))
        );
    }

    #[test]
    fn a_change_under_an_excluded_folder_does_not_mark_it() {
        let rules = ScanRules::default().with_exclude(vec!["vendor".to_string()]);
        let status = status(
            "/repo",
            "",
            vec![changed(
                "vendor/readme.md",
                ChangeState::Unstaged,
                Some(ChangeKind::Modified),
            )],
        );
        let nav = NavGitStatus::build(&status, &rules);
        assert!(nav.folder(Path::new("/repo/vendor")).is_none());
    }

    #[test]
    fn a_deleted_files_folder_still_rolls_up_even_though_it_has_no_row() {
        // `removed.md` no longer exists on disk, so a real scan never lists it -- but it was a
        // Markdown file, so its folder still shows the change (STORY-077's spec: "a deleted file
        // of a listed type does count, as long as the folder still has a row").
        let status = status(
            "/repo",
            "",
            vec![changed(
                "notes/removed.md",
                ChangeState::Staged,
                Some(ChangeKind::Deleted),
            )],
        );
        let nav = NavGitStatus::build(&status, &ScanRules::default());
        assert_eq!(
            nav.folder(Path::new("/repo/notes")),
            Some(FolderRollup {
                staged: true,
                unstaged: false,
            })
        );
    }
}
