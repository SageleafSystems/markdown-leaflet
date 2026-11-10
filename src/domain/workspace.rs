// SPDX-License-Identifier: GPL-3.0-or-later
//! Opening a file or folder into a browsable workspace, without any UI.

use super::document::{Document, DocumentError};
use super::recent;
use super::walk::{ScanRules, collect_markdown_files};
use std::path::{Path, PathBuf};

/// A scanned folder and, when one could be restored, the open document.
pub struct Workspace {
    pub root: PathBuf,
    pub files: Vec<PathBuf>,
    pub selected: Option<Document>,
    /// Why a requested selection could not be restored.
    pub issue: Option<SelectionIssue>,
}

#[derive(Debug, thiserror::Error)]
pub enum SelectionIssue {
    /// The file is no longer in the folder.
    #[error(
        "Previously selected file is unavailable: {}. Choose another file from the sidebar.",
        .0.display()
    )]
    Unavailable(PathBuf),
    #[error(transparent)]
    Unreadable(DocumentError),
}

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error("Folder is unavailable: {}", .0.display())]
    FolderUnavailable(PathBuf),
    #[error(transparent)]
    Unreadable(#[from] DocumentError),
}

impl Workspace {
    /// A scanned folder with nothing selected.
    pub fn new(root: PathBuf, files: Vec<PathBuf>) -> Self {
        Self {
            root,
            files,
            selected: None,
            issue: None,
        }
    }

    /// Opens `path` inside its parent folder. The file is listed even when
    /// the scan rules would exclude it.
    pub fn open_file(path: PathBuf, rules: &ScanRules) -> Result<Self, OpenError> {
        let path = recent::absolute(&path);
        let doc = Document::open(path.clone())?;
        let root = doc
            .path
            .parent()
            .map(Path::to_path_buf)
            .ok_or(OpenError::FolderUnavailable(path))?;
        let files = include_selected(collect_markdown_files(&root, rules), Some(&doc.path));
        Ok(Self {
            root,
            files,
            selected: Some(doc),
            issue: None,
        })
    }

    /// Scans `root` and tries to restore `selected` within it.
    pub fn open_folder(
        root: PathBuf,
        selected: Option<PathBuf>,
        rules: &ScanRules,
    ) -> Result<Self, OpenError> {
        if !root.is_dir() {
            return Err(OpenError::FolderUnavailable(root));
        }
        let root = recent::absolute(&root);
        let files = collect_markdown_files(&root, rules);
        let (selected, issue) = match selected {
            Some(path) if files.contains(&path) => match Document::open(path.clone()) {
                Ok(doc) => (Some(doc), None),
                Err(error) => (None, Some(SelectionIssue::Unreadable(error))),
            },
            Some(path) => (None, Some(SelectionIssue::Unavailable(path))),
            None => (None, None),
        };
        Ok(Self {
            root,
            files,
            selected,
            issue,
        })
    }
}

/// Keeps a still-existing selected file in a fresh scan so rules that
/// exclude it do not make it vanish from the list.
pub fn include_selected(mut scanned: Vec<PathBuf>, selected: Option<&Path>) -> Vec<PathBuf> {
    if let Some(path) = selected
        && path.exists()
        && !scanned.iter().any(|file| file == path)
    {
        scanned.push(path.to_path_buf());
        scanned.sort();
    }
    scanned
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(label: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("mpr-workspace-test-{label}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("node_modules")).unwrap();
        std::fs::write(root.join("a.md"), "# a").unwrap();
        std::fs::write(root.join("node_modules/ignored.md"), "# ignored").unwrap();
        // Paths are canonicalized on open (/var is /private/var on macOS).
        std::fs::canonicalize(root).unwrap()
    }

    #[test]
    fn open_file_lists_a_file_the_scan_rules_exclude() {
        let root = fixture("excluded-file");
        let path = root.join("node_modules/ignored.md");
        let ws = Workspace::open_file(path.clone(), &ScanRules::default()).unwrap();
        assert_eq!(ws.root, root.join("node_modules"));
        assert_eq!(ws.files, vec![path.clone()]);
        assert_eq!(ws.selected.unwrap().path, path);
    }

    #[test]
    fn open_file_reports_an_unreadable_file() {
        let root = fixture("missing-file");
        let result = Workspace::open_file(root.join("nope.md"), &ScanRules::default());
        assert!(matches!(result, Err(OpenError::Unreadable(_))));
    }

    #[test]
    fn open_folder_requires_a_directory() {
        let root = fixture("not-a-dir");
        let result = Workspace::open_folder(root.join("a.md"), None, &ScanRules::default());
        assert!(matches!(result, Err(OpenError::FolderUnavailable(_))));
    }

    #[test]
    fn open_folder_restores_or_explains_the_selection() {
        let root = fixture("restore");
        let rules = ScanRules::default();
        let ws = Workspace::open_folder(root.clone(), Some(root.join("a.md")), &rules).unwrap();
        assert_eq!(ws.files, vec![root.join("a.md")]);
        assert!(ws.selected.is_some() && ws.issue.is_none());

        let gone = root.join("gone.md");
        let ws = Workspace::open_folder(root.clone(), Some(gone.clone()), &rules).unwrap();
        assert!(ws.selected.is_none());
        assert!(matches!(ws.issue, Some(SelectionIssue::Unavailable(path)) if path == gone));
    }

    #[test]
    fn include_selected_keeps_an_existing_file_and_drops_a_missing_one() {
        let root = fixture("include");
        let hidden = root.join("node_modules/ignored.md");
        let kept = include_selected(vec![root.join("a.md")], Some(&hidden));
        assert_eq!(kept, vec![root.join("a.md"), hidden]);
        let gone = root.join("gone.md");
        let unchanged = include_selected(vec![root.join("a.md")], Some(&gone));
        assert_eq!(unchanged, vec![root.join("a.md")]);
    }
}
