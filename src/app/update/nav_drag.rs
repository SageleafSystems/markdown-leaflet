// SPDX-License-Identifier: GPL-3.0-or-later
//! The press-to-drag state machine for nav drag-and-drop (STORY-074.02), and wiring a drop to
//! `domain::create`'s move/copy operations, with an undo toast (STORY-074.03).

use crate::app::{ErrorNotice, Message, Mode, NavDrag, NavPress, NotificationKind, State};
use crate::domain::create;
use crate::domain::folder::expand_file_ancestors;
use iced::Task;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long a folder must stand as the drag's hover target before it expands on its own
/// (STORY-075), so the user can drill into a subfolder mid-drag without aborting the gesture.
pub(crate) const HOVER_EXPAND_DELAY: Duration = Duration::from_millis(1500);

/// Whether a hover that began at `since` has stood long enough, as of `now`, to expand.
fn hover_expired(since: Instant, now: Instant) -> bool {
    now.saturating_duration_since(since) >= HOVER_EXPAND_DELAY
}

impl State {
    pub(crate) fn update_nav_drag(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::NavPressStarted(source, origin) => {
                if self.nav.press.is_none() && self.nav.drag.is_none() {
                    self.nav.press = Some(NavPress { source, origin });
                }
                Task::none()
            }
            Message::NavDragStarted => {
                if let Some(press) = self.nav.press.take() {
                    self.nav.drag = Some(NavDrag {
                        source: press.source,
                        hover: None,
                        hover_since: None,
                    });
                }
                Task::none()
            }
            Message::NavDragHover(target) => {
                if let Some(drag) = &mut self.nav.drag
                    && drag.hover != target
                {
                    drag.hover_since = target.is_some().then(Instant::now);
                    drag.hover = target;
                }
                Task::none()
            }
            Message::NavHoverExpandTick => {
                if let Some(drag) = &mut self.nav.drag
                    && let (Some(since), Some(target)) = (drag.hover_since, drag.hover.clone())
                    && hover_expired(since, Instant::now())
                {
                    drag.hover_since = None;
                    self.nav.expanded.insert(target);
                }
                Task::none()
            }
            Message::NavDropped {
                source,
                destination,
                copy,
            } => {
                self.nav.press = None;
                self.nav.drag = None;
                self.apply_drop(&source, &destination, copy)
            }
            Message::NavDragCancelled => {
                self.nav.press = None;
                self.nav.drag = None;
                Task::none()
            }
            Message::NavUndoMove {
                moved_to,
                original_parent,
            } => {
                self.dismiss_undo_toast();
                match self.relocate(&moved_to, &original_parent) {
                    Ok((_, task)) => task,
                    Err(error) => {
                        self.error = Some(ErrorNotice::new(
                            error,
                            Some(Message::NavUndoMove {
                                moved_to,
                                original_parent,
                            }),
                        ));
                        Task::none()
                    }
                }
            }
            Message::NavUndoCopy { created } => {
                self.dismiss_undo_toast();
                match self.opener.trash(&created) {
                    Ok(()) => self.forget_path(&created),
                    Err(error) => {
                        self.error = Some(ErrorNotice::new(
                            format!(
                                "Couldn't remove “{}”: {error}",
                                super::tasks::filename(&created)
                            ),
                            Some(Message::NavUndoCopy { created }),
                        ));
                        Task::none()
                    }
                }
            }
            _ => unreachable!("nav-drag messages are routed by State::update"),
        }
    }

    /// Moves or copies `source` into `destination` (a folder, or the workspace root) and offers
    /// to undo the one operation. On failure, nothing on disk or in the nav changes, and the
    /// failure is surfaced the same way a failed delete is (`State::error`).
    fn apply_drop(&mut self, source: &Path, destination: &Path, copy: bool) -> Task<Message> {
        if copy {
            match create::copy_item(source, destination) {
                Ok(new_path) => {
                    self.absorb_copy(source, &new_path);
                    self.nav.cursor = Some(new_path.clone());
                    self.push_undo_toast(
                        format!("Copied “{}”.", super::tasks::filename(&new_path)),
                        Message::NavUndoCopy { created: new_path },
                    );
                    Task::none()
                }
                Err(error) => {
                    self.error = Some(ErrorNotice::new(error, None));
                    Task::none()
                }
            }
        } else {
            let original_parent = source.parent().map(Path::to_path_buf);
            match self.relocate(source, destination) {
                Ok((new_path, task)) => {
                    if let Some(original_parent) = original_parent {
                        self.push_undo_toast(
                            format!("Moved “{}”.", super::tasks::filename(&new_path)),
                            Message::NavUndoMove {
                                moved_to: new_path,
                                original_parent,
                            },
                        );
                    }
                    task
                }
                Err(error) => {
                    self.error = Some(ErrorNotice::new(error, None));
                    Task::none()
                }
            }
        }
    }

    /// Moves `source` into `destination_folder`, rebasing the nav exactly as a same-parent
    /// rename does (`State::apply_rename`), and expands the destination's ancestor chain so the
    /// result is visible at once. Used both for a drop and to undo one — either way is just
    /// another move.
    fn relocate(
        &mut self,
        source: &Path,
        destination_folder: &Path,
    ) -> Result<(PathBuf, Task<Message>), String> {
        let new_path =
            create::move_item(source, destination_folder).map_err(|error| error.to_string())?;
        let task = self.apply_rename(source, new_path.clone());
        if let Some(root) = self.root().map(Path::to_path_buf) {
            expand_file_ancestors(&root, &new_path, &mut self.nav.expanded);
        }
        Ok((new_path, task))
    }

    /// After copying `source` to `new_path` (the original is untouched): rebases every
    /// already-known file under `source` onto the same position under `new_path` and adds those
    /// as new entries, then expands `new_path`'s ancestor chain so it is visible at once.
    fn absorb_copy(&mut self, source: &Path, new_path: &Path) {
        if let Mode::Folder { files, .. } = &mut self.mode {
            let copied: Vec<PathBuf> = files
                .iter()
                .filter_map(|file| create::rebase(file, source, new_path))
                .collect();
            for file in copied {
                if !files.contains(&file) {
                    files.push(file);
                }
            }
        }
        if let Some(root) = self.root().map(Path::to_path_buf) {
            expand_file_ancestors(&root, new_path, &mut self.nav.expanded);
        }
    }

    /// Queues a toast offering to undo the move or copy just made, retiring whatever one was
    /// already showing: only the single most recent operation is ever undoable, no stack.
    fn push_undo_toast(&mut self, title: impl Into<String>, undo: Message) {
        self.dismiss_undo_toast();
        self.notify(NotificationKind::Success, title, vec![("Undo", undo)]);
        self.nav.undo_toast = self
            .notifications
            .last()
            .map(|notification| notification.id);
    }

    fn dismiss_undo_toast(&mut self) {
        if let Some(id) = self.nav.undo_toast.take() {
            self.notifications
                .retain(|notification| notification.id != id);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::{Message, State};

    #[test]
    fn a_press_is_recorded_and_a_second_one_is_ignored_while_it_stands() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::new(1.0, 1.0),
        ));
        assert_eq!(
            state.nav.press.as_ref().map(|p| p.source.clone()),
            Some("/notes/a.md".into())
        );

        let _ = state.update(Message::NavPressStarted(
            "/notes/b.md".into(),
            iced::Point::new(2.0, 2.0),
        ));
        assert_eq!(
            state.nav.press.as_ref().map(|p| p.source.clone()),
            Some("/notes/a.md".into()),
            "a press already underway is not replaced by another row's"
        );
    }

    #[test]
    fn crossing_the_threshold_promotes_the_press_into_a_drag() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        assert!(state.nav.press.is_none());
        assert_eq!(
            state.nav.drag.as_ref().map(|d| d.source.clone()),
            Some("/notes/a.md".into())
        );
        assert_eq!(state.nav.drag.as_ref().and_then(|d| d.hover.clone()), None);
    }

    #[test]
    fn hovering_a_legal_target_records_it_as_the_drag_s_destination() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDragHover(Some("/notes/sub".into())));
        assert_eq!(
            state.nav.drag.as_ref().and_then(|d| d.hover.clone()),
            Some("/notes/sub".into())
        );
    }

    #[test]
    fn hovering_an_invalid_target_clears_a_previous_hover() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDragHover(Some("/notes/sub".into())));
        let _ = state.update(Message::NavDragHover(None));
        assert_eq!(state.nav.drag.as_ref().and_then(|d| d.hover.clone()), None);
    }

    #[test]
    fn hover_expired_is_false_before_the_delay_and_true_at_or_past_it() {
        let since = std::time::Instant::now();
        assert!(!super::hover_expired(
            since,
            since + super::HOVER_EXPAND_DELAY - std::time::Duration::from_millis(1)
        ));
        assert!(super::hover_expired(
            since,
            since + super::HOVER_EXPAND_DELAY
        ));
        assert!(super::hover_expired(
            since,
            since + super::HOVER_EXPAND_DELAY + std::time::Duration::from_secs(1)
        ));
    }

    /// An `Instant` far enough in the past that a hover starting there has already expired.
    fn expired_hover_since() -> std::time::Instant {
        std::time::Instant::now()
            .checked_sub(super::HOVER_EXPAND_DELAY + std::time::Duration::from_millis(1))
            .expect("the test process has run longer than the expand delay")
    }

    #[test]
    fn a_folder_hovered_for_less_than_the_delay_does_not_expand_yet() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDragHover(Some("/notes/sub".into())));

        let _ = state.update(Message::NavHoverExpandTick);

        assert!(
            !state
                .nav
                .expanded
                .contains(std::path::Path::new("/notes/sub"))
        );
    }

    #[test]
    fn a_folder_hovered_past_the_delay_expands_on_the_next_tick() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDragHover(Some("/notes/sub".into())));
        state.nav.drag.as_mut().unwrap().hover_since = Some(expired_hover_since());

        let _ = state.update(Message::NavHoverExpandTick);

        assert!(
            state
                .nav
                .expanded
                .contains(std::path::Path::new("/notes/sub"))
        );
        assert!(
            state.nav.drag.as_ref().unwrap().hover_since.is_none(),
            "the timer stops once it has fired, rather than re-triggering every later tick"
        );
    }

    #[test]
    fn hovering_a_different_target_resets_the_timer_so_it_does_not_carry_over() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDragHover(Some("/notes/sub".into())));
        // `/notes/sub` has already stood long enough to expand...
        state.nav.drag.as_mut().unwrap().hover_since = Some(expired_hover_since());

        // ...but the pointer moves to a different folder before the tick runs.
        let _ = state.update(Message::NavDragHover(Some("/notes/other".into())));
        let _ = state.update(Message::NavHoverExpandTick);

        assert!(
            !state
                .nav
                .expanded
                .contains(std::path::Path::new("/notes/other"))
        );
        assert!(
            !state
                .nav
                .expanded
                .contains(std::path::Path::new("/notes/sub"))
        );
    }

    #[test]
    fn the_hover_clearing_cancels_a_pending_expand() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDragHover(Some("/notes/sub".into())));
        state.nav.drag.as_mut().unwrap().hover_since = Some(expired_hover_since());

        let _ = state.update(Message::NavDragHover(None));
        let _ = state.update(Message::NavHoverExpandTick);

        assert!(
            !state
                .nav
                .expanded
                .contains(std::path::Path::new("/notes/sub"))
        );
    }

    #[test]
    fn dropping_or_cancelling_clears_the_press_and_the_drag() {
        let mut state = State::blank();
        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragStarted);
        let _ = state.update(Message::NavDropped {
            source: "/notes/a.md".into(),
            destination: "/notes/sub".into(),
            copy: false,
        });
        assert!(state.nav.press.is_none());
        assert!(state.nav.drag.is_none());

        let _ = state.update(Message::NavPressStarted(
            "/notes/a.md".into(),
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::NavDragCancelled);
        assert!(state.nav.press.is_none());
        assert!(state.nav.drag.is_none());
    }
}

#[cfg(test)]
mod drop_tests {
    use crate::app::{Message, Mode, NotificationKind, State};
    use crate::domain::document::Document;

    /// A folder-mode state rooted at a fresh scratch folder, with nothing in it yet.
    fn folder_state(name: &str) -> (State, crate::testutil::ScratchDir) {
        let root = crate::testutil::scratch_dir(&format!("nav-drop-{name}"));
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: root.to_path_buf(),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        (state, root)
    }

    #[test]
    fn a_cross_folder_move_rebases_the_open_document_inside_the_moved_folder() {
        let (mut state, root) = folder_state("move-open-doc");
        let docs = root.join("docs");
        let sub = docs.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        let a = sub.join("a.md");
        std::fs::write(&a, "# a").unwrap();
        let other = root.join("other");
        std::fs::create_dir(&other).unwrap();

        let Mode::Folder {
            files, selected, ..
        } = &mut state.mode
        else {
            unreachable!("folder mode")
        };
        *files = vec![a.clone()];
        *selected = Document::open(a.clone()).ok();
        assert!(selected.is_some(), "the fixture document must open cleanly");

        let _ = state.update(Message::NavDropped {
            source: docs.clone(),
            destination: other.clone(),
            copy: false,
        });

        let moved = other.join("docs").join("sub").join("a.md");
        assert!(moved.is_file());
        assert!(!a.exists());
        let Mode::Folder { files, .. } = &state.mode else {
            unreachable!("folder mode")
        };
        assert_eq!(files, &vec![moved.clone()]);
        assert_eq!(
            state.nav.cursor,
            Some(moved),
            "the open document's path rebases, re-selecting it at its new location"
        );
        assert!(
            state.nav.expanded.contains(&other),
            "the destination folder is expanded so the moved `docs` row is visible under it"
        );
    }

    #[test]
    fn copy_modifier_drop_duplicates_a_folder_with_nested_files_and_leaves_the_original() {
        let (mut state, root) = folder_state("copy-folder");
        let docs = root.join("docs");
        let sub = docs.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        let a = docs.join("a.md");
        let b = sub.join("b.md");
        std::fs::write(&a, "# a").unwrap();
        std::fs::write(&b, "# b").unwrap();
        let other = root.join("other");
        std::fs::create_dir(&other).unwrap();

        let Mode::Folder { files, .. } = &mut state.mode else {
            unreachable!("folder mode")
        };
        *files = vec![a.clone(), b.clone()];

        let _ = state.update(Message::NavDropped {
            source: docs.clone(),
            destination: other.clone(),
            copy: true,
        });

        let copied_docs = other.join("docs");
        assert!(copied_docs.join("a.md").is_file());
        assert!(copied_docs.join("sub").join("b.md").is_file());
        // The original is untouched.
        assert!(a.is_file());
        assert!(b.is_file());
        let Mode::Folder { files, .. } = &state.mode else {
            unreachable!("folder mode")
        };
        assert!(files.contains(&a));
        assert!(files.contains(&b));
        assert!(files.contains(&copied_docs.join("a.md")));
        assert!(files.contains(&copied_docs.join("sub").join("b.md")));
        assert_eq!(state.nav.cursor, Some(copied_docs));
    }

    #[test]
    fn a_rejected_self_drop_leaves_the_filesystem_and_nav_state_untouched() {
        let (mut state, root) = folder_state("reject-self");
        let docs = root.join("docs");
        let sub = docs.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        let a = docs.join("a.md");
        std::fs::write(&a, "# a").unwrap();

        let Mode::Folder { files, .. } = &mut state.mode else {
            unreachable!("folder mode")
        };
        *files = vec![a.clone()];
        state.nav.cursor = Some(a.clone());

        // Dropping a folder into its own descendant: never offered by the UI
        // (`is_valid_drop_target`), but the handler itself must still refuse it.
        let _ = state.update(Message::NavDropped {
            source: docs.clone(),
            destination: sub.clone(),
            copy: false,
        });

        assert!(a.is_file());
        assert!(state.error.is_some());
        assert!(state.notifications.is_empty());
        let Mode::Folder { files, .. } = &state.mode else {
            unreachable!("folder mode")
        };
        assert_eq!(files, &vec![a.clone()]);
        assert_eq!(state.nav.cursor, Some(a));
    }

    #[test]
    fn undoing_a_move_moves_the_item_back_and_retires_the_toast() {
        let (mut state, root) = folder_state("undo-move");
        let a = root.join("a.md");
        std::fs::write(&a, "# a").unwrap();
        let other = root.join("other");
        std::fs::create_dir(&other).unwrap();

        let Mode::Folder { files, .. } = &mut state.mode else {
            unreachable!("folder mode")
        };
        *files = vec![a.clone()];

        let _ = state.update(Message::NavDropped {
            source: a.clone(),
            destination: other.clone(),
            copy: false,
        });
        let moved = other.join("a.md");
        assert!(moved.is_file());
        assert_eq!(state.notifications.len(), 1);
        assert_eq!(state.notifications[0].kind, NotificationKind::Success);
        let undo = state.notifications[0].actions[0].1.clone();

        let _ = state.update(undo);

        assert!(a.is_file(), "undo moves it back to its original path");
        assert!(!moved.exists());
        assert!(
            state.notifications.is_empty(),
            "undoing retires its own toast"
        );
        let Mode::Folder { files, .. } = &state.mode else {
            unreachable!("folder mode")
        };
        assert_eq!(files, &vec![a]);
    }

    #[test]
    fn undoing_a_copy_removes_the_created_copy_and_retires_the_toast() {
        let (mut state, root) = folder_state("undo-copy");
        state.opener = Box::new(crate::testutil::RecordingOpener::deleting());
        let a = root.join("a.md");
        std::fs::write(&a, "# a").unwrap();
        let other = root.join("other");
        std::fs::create_dir(&other).unwrap();

        let Mode::Folder { files, .. } = &mut state.mode else {
            unreachable!("folder mode")
        };
        *files = vec![a.clone()];

        let _ = state.update(Message::NavDropped {
            source: a.clone(),
            destination: other.clone(),
            copy: true,
        });
        let copy = other.join("a.md");
        assert!(copy.is_file());
        let undo = state.notifications[0].actions[0].1.clone();

        let _ = state.update(undo);

        assert!(!copy.exists(), "undo trashes the created copy");
        assert!(a.is_file(), "the original is never touched");
        assert!(state.notifications.is_empty());
        let Mode::Folder { files, .. } = &state.mode else {
            unreachable!("folder mode")
        };
        assert_eq!(files, &vec![a]);
    }

    #[test]
    fn a_second_move_retires_the_first_undo_toast() {
        let (mut state, root) = folder_state("undo-retire");
        let a = root.join("a.md");
        let b = root.join("b.md");
        std::fs::write(&a, "# a").unwrap();
        std::fs::write(&b, "# b").unwrap();
        let other = root.join("other");
        std::fs::create_dir(&other).unwrap();

        let Mode::Folder { files, .. } = &mut state.mode else {
            unreachable!("folder mode")
        };
        *files = vec![a.clone(), b.clone()];

        let _ = state.update(Message::NavDropped {
            source: a,
            destination: other.clone(),
            copy: false,
        });
        assert_eq!(state.notifications.len(), 1);
        let first_toast_id = state.notifications[0].id;

        let _ = state.update(Message::NavDropped {
            source: b,
            destination: other,
            copy: false,
        });
        assert_eq!(
            state.notifications.len(),
            1,
            "the first operation's toast is retired, not stacked"
        );
        assert_ne!(
            state.notifications[0].id, first_toast_id,
            "the one toast left is the second move's, not the first's"
        );
    }

    #[test]
    fn a_rescan_shortly_after_a_move_does_not_revert_or_duplicate_the_change() {
        let (mut state, root) = folder_state("rescan-after-move");
        let a = root.join("a.md");
        std::fs::write(&a, "# a").unwrap();
        let other = root.join("other");
        std::fs::create_dir(&other).unwrap();

        let Mode::Folder { files, .. } = &mut state.mode else {
            unreachable!("folder mode")
        };
        *files = vec![a.clone()];

        let _ = state.update(Message::NavDropped {
            source: a,
            destination: other.clone(),
            copy: false,
        });
        let moved = other.join("a.md");

        // A scan that started before the move lands just after it, reporting disk truth.
        let _ = state.update(Message::FolderScanned(
            root.to_path_buf(),
            vec![moved.clone()],
            std::time::Duration::ZERO,
        ));

        let Mode::Folder { files, .. } = &state.mode else {
            unreachable!("folder mode")
        };
        assert_eq!(files, &vec![moved]);
    }
}
