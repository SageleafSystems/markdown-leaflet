// SPDX-License-Identifier: GPL-3.0-or-later
//! Moving a file to the Trash, after the user confirms.

use crate::app::{Dialog, ErrorNotice, FindState, Message, Mode, State};
use crate::domain::create;
use iced::Task;
use std::path::Path;

impl State {
    pub(crate) fn update_delete(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::DeleteItem(path) => {
                self.menus.context = None;
                if let Some(reason) = create::folder_blocker(&path) {
                    self.error = Some(ErrorNotice::new(reason, None));
                    return Task::none();
                }
                self.nav.pending_delete = Some(path);
                self.menus.dialog = Some(Dialog::ConfirmDelete);
                Task::none()
            }
            Message::CancelDelete => {
                self.nav.pending_delete = None;
                self.menus.dialog = None;
                Task::none()
            }
            Message::ConfirmDelete => {
                self.menus.dialog = None;
                let Some(path) = self.nav.pending_delete.take() else {
                    return Task::none();
                };
                // The folder may have changed since the dialog opened.
                if let Some(reason) = create::folder_blocker(&path) {
                    self.error = Some(ErrorNotice::new(reason, None));
                    return Task::none();
                }
                match self.opener.trash(&path) {
                    Ok(()) => self.forget_path(&path),
                    Err(error) => {
                        self.error = Some(ErrorNotice::new(
                            format!("Couldn't move {} to the Trash: {error}", path.display()),
                            Some(Message::DeleteItem(path)),
                        ));
                        Task::none()
                    }
                }
            }
            _ => unreachable!("delete messages are routed by State::update"),
        }
    }

    /// Drops a deleted file, or a folder and everything in it, from the list, and from the
    /// preview if the open document was inside it.
    fn forget_path(&mut self, path: &Path) -> Task<Message> {
        if let Mode::Folder {
            files, selected, ..
        } = &mut self.mode
        {
            files.retain(|file| !file.starts_with(path));
            if selected
                .as_ref()
                .is_some_and(|doc| doc.path.starts_with(path))
            {
                *selected = None;
                self.find = FindState::default();
                self.selection = None;
                self.selecting = false;
                self.leaves.clear();
            }
        }
        if self
            .nav
            .cursor
            .as_deref()
            .is_some_and(|c| c.starts_with(path))
        {
            self.nav.cursor = None;
            self.nav.invalidate_pending();
        }
        self.nav.expanded.retain(|folder| !folder.starts_with(path));
        self.load_images()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::opener::Opener;
    use std::path::PathBuf;

    /// Deletes for real instead of using the Trash, which a test must not touch.
    struct Removes;

    impl Opener for Removes {
        fn open_link(&self, _: &str) -> std::io::Result<()> {
            Ok(())
        }
        fn open_with(&self, _: &Path, _: &str) -> std::io::Result<()> {
            Ok(())
        }
        fn reveal(&self, _: &Path) -> std::io::Result<()> {
            Ok(())
        }
        fn trash(&self, path: &Path) -> std::io::Result<()> {
            if path.is_dir() {
                std::fs::remove_dir_all(path)
            } else {
                std::fs::remove_file(path)
            }
        }
        fn open_new_window(&self, _: &Path) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn state_with(name: &str) -> (State, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("mdp-delete-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("a.md");
        std::fs::write(&file, "# a").unwrap();
        let mut state = State::blank();
        state.opener = Box::new(Removes);
        state.mode = Mode::Folder {
            root: root.clone(),
            files: vec![file.clone()],
            query: String::new(),
            selected: None,
        };
        (state, root, file)
    }

    #[test]
    fn delete_asks_first_and_cancel_keeps_the_file() {
        let (mut state, root, file) = state_with("cancel");
        let _ = state.update(Message::DeleteItem(file.clone()));
        assert!(matches!(state.menus.dialog, Some(Dialog::ConfirmDelete)));
        assert!(file.exists());
        let _ = state.update(Message::CancelDelete);
        assert!(state.menus.dialog.is_none() && state.nav.pending_delete.is_none());
        assert!(file.exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn confirming_removes_the_file_from_disk_list_and_cursor() {
        let (mut state, root, file) = state_with("confirm");
        state.nav.cursor = Some(file.clone());
        let _ = state.update(Message::DeleteItem(file.clone()));
        let _ = state.update(Message::ConfirmDelete);
        assert!(!file.exists());
        assert!(state.menus.dialog.is_none());
        assert!(state.nav.cursor.is_none());
        let Mode::Folder { files, .. } = &state.mode else {
            panic!("folder mode");
        };
        assert!(files.is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_failed_delete_shows_the_error_with_a_retry() {
        let (mut state, root, file) = state_with("fail");
        let _ = state.update(Message::DeleteItem(file.clone()));
        std::fs::remove_file(&file).unwrap();
        let _ = state.update(Message::ConfirmDelete);
        assert!(state.error.is_some());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn deleting_a_folder_of_markdown_drops_everything_under_it() {
        let (mut state, root, file) = state_with("folder");
        let docs = root.join("docs");
        std::fs::create_dir(&docs).unwrap();
        let inner = docs.join("x.md");
        std::fs::write(&inner, "x").unwrap();
        if let Mode::Folder { files, .. } = &mut state.mode {
            files.push(inner.clone());
        }
        state.nav.cursor = Some(inner);
        state.nav.expanded.insert(docs.clone());
        let _ = state.update(Message::DeleteItem(docs.clone()));
        let _ = state.update(Message::ConfirmDelete);
        assert!(!docs.exists() && file.exists());
        let Mode::Folder { files, .. } = &state.mode else {
            panic!("folder mode");
        };
        assert_eq!(files, &vec![file]);
        assert!(state.nav.cursor.is_none() && state.nav.expanded.is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_folder_with_other_files_cannot_be_deleted() {
        let (mut state, root, _file) = state_with("blocked");
        let docs = root.join("docs");
        std::fs::create_dir(&docs).unwrap();
        std::fs::write(docs.join("pic.png"), "").unwrap();
        let _ = state.update(Message::DeleteItem(docs.clone()));
        assert!(state.menus.dialog.is_none() && state.error.is_some());
        assert!(docs.join("pic.png").exists());
        std::fs::remove_dir_all(root).unwrap();
    }
}
