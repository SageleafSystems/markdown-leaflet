// SPDX-License-Identifier: GPL-3.0-or-later
//! Moving a file to the Trash, after the user confirms.

use crate::app::{
    Dialog, ErrorNotice, FindState, Message, Mode, NotificationKind, QUICK_TOAST_DURATION, State,
};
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
                self.open_dialog(Dialog::ConfirmDelete);
                Task::none()
            }
            Message::CancelDelete => {
                self.nav.pending_delete = None;
                self.close_dialog()
            }
            Message::ConfirmDelete => {
                let restore = self.close_dialog();
                let Some(path) = self.nav.pending_delete.take() else {
                    return restore;
                };
                // The folder may have changed since the dialog opened.
                if let Some(reason) = create::folder_blocker(&path) {
                    self.error = Some(ErrorNotice::new(reason, None));
                    return restore;
                }
                let work = match self.opener.trash(&path) {
                    Ok(()) => {
                        let toast = self.notify_expiring(
                            NotificationKind::Success,
                            format!("Moved “{}” to the Trash.", super::tasks::filename(&path)),
                            QUICK_TOAST_DURATION,
                        );
                        Task::batch([toast, self.forget_path(&path)])
                    }
                    Err(error) => {
                        self.error = Some(ErrorNotice::new(
                            format!("Couldn't move {} to the Trash: {error}", path.display()),
                            Some(Message::DeleteItem(path)),
                        ));
                        Task::none()
                    }
                };
                Task::batch([restore, work])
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
                // Deleting the file being edited is already a deliberate, confirmed action
                // (the delete dialog itself) — no second prompt — but the session must not
                // linger stale, pointing at a document that's now gone (issue #115).
                self.edit = None;
                self.editing = false;
                self.edit_border.snap_to(0.0);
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
    use std::path::PathBuf;

    fn state_with(name: &str) -> (State, crate::testutil::ScratchDir, PathBuf) {
        let root = crate::testutil::scratch_dir(&format!("delete-{name}"));
        let file = root.join("a.md");
        std::fs::write(&file, "# a").unwrap();
        let mut state = State::blank();
        state.opener = Box::new(crate::testutil::RecordingOpener::deleting());
        state.mode = Mode::Folder {
            root: root.to_path_buf(),
            files: vec![file.clone()],
            query: String::new(),
            selected: None,
        };
        (state, root, file)
    }

    #[test]
    fn delete_asks_first_and_cancel_keeps_the_file() {
        let (mut state, _root, file) = state_with("cancel");
        let _ = state.update(Message::DeleteItem(file.clone()));
        assert!(matches!(state.menus.dialog, Some(Dialog::ConfirmDelete)));
        assert!(file.exists());
        let _ = state.update(Message::CancelDelete);
        assert!(state.menus.dialog.is_none() && state.nav.pending_delete.is_none());
        assert!(file.exists());
    }

    #[test]
    fn enter_on_the_confirm_delete_dialog_cancels_by_default() {
        // Enter activates whichever button is highlighted, and Cancel — the non-destructive
        // choice — is the highlight `open_dialog` starts on, so a reflex Enter never trashes
        // anything (issue #115).
        let (mut state, _root, file) = state_with("enter-cancels-by-default");
        let _ = state.update(Message::DeleteItem(file.clone()));
        assert_eq!(
            state.menus.dialog_highlight,
            crate::app::CONFIRM_DELETE_CANCEL
        );
        let _ = state.dialog_default_action();
        assert!(file.exists(), "Cancel is the safe default, not Trash");
        assert!(state.menus.dialog.is_none());
    }

    #[test]
    fn tab_moves_the_highlight_to_trash_and_enter_then_confirms() {
        let (mut state, _root, file) = state_with("tab-then-confirm");
        let _ = state.update(Message::DeleteItem(file.clone()));
        let _ = state.dialog_focus_move(1);
        assert_eq!(
            state.menus.dialog_highlight,
            crate::app::CONFIRM_DELETE_TRASH
        );
        let _ = state.dialog_default_action();
        assert!(!file.exists());
        assert!(state.menus.dialog.is_none());
    }

    #[test]
    fn a_successful_trash_pops_a_toast_naming_the_file() {
        let (mut state, _root, file) = state_with("success-toast");
        let _ = state.update(Message::DeleteItem(file.clone()));
        let _ = state.update(Message::ConfirmDelete);
        assert_eq!(state.notifications.len(), 1);
        assert!(matches!(
            state.notifications[0].kind,
            NotificationKind::Success
        ));
        assert!(state.notifications[0].title_text.text().contains("a.md"));
    }

    #[test]
    fn a_failed_trash_pops_no_toast_only_the_error_banner() {
        let mut state = State::blank();
        state.opener = Box::new(crate::testutil::RecordingOpener::failing());
        let root = crate::testutil::scratch_dir("delete-failure-toast");
        let file = root.join("a.md");
        std::fs::write(&file, "# a").unwrap();
        state.mode = Mode::Folder {
            root: root.to_path_buf(),
            files: vec![file.clone()],
            query: String::new(),
            selected: None,
        };
        let _ = state.update(Message::DeleteItem(file.clone()));
        let _ = state.update(Message::ConfirmDelete);
        assert!(state.notifications.is_empty());
        assert!(state.error.is_some());
    }

    #[test]
    fn confirming_removes_the_file_from_disk_list_and_cursor() {
        let (mut state, _root, file) = state_with("confirm");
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
    }

    #[test]
    fn deleting_the_file_being_edited_clears_the_session_instead_of_leaving_it_stale() {
        let (mut state, _root, file) = state_with("deleting-while-editing");
        state.mode = Mode::Folder {
            root: _root.to_path_buf(),
            files: vec![file.clone()],
            query: String::new(),
            selected: crate::domain::document::Document::open(file.clone()).ok(),
        };
        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::EditorAction(
            iced::widget::text_editor::Action::Edit(iced::widget::text_editor::Edit::Insert('!')),
        ));
        assert!(state.edit.as_ref().unwrap().is_dirty());
        let _ = state.update(Message::DeleteItem(file.clone()));
        let _ = state.update(Message::ConfirmDelete);
        assert!(state.edit.is_none());
        assert!(!state.editing);
    }

    #[test]
    fn a_failed_delete_shows_the_error_with_a_retry() {
        let (mut state, _root, file) = state_with("fail");
        let _ = state.update(Message::DeleteItem(file.clone()));
        std::fs::remove_file(&file).unwrap();
        let _ = state.update(Message::ConfirmDelete);
        assert!(state.error.is_some());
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
    }
}
