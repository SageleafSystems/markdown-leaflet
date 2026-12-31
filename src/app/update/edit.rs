// SPDX-License-Identifier: GPL-3.0-or-later
//! Edit mode (issue #84): entering/leaving the source editor, keystrokes, undo/redo, and the
//! explicit save that persists the buffer. Saving follows `tasks.rs`'s write lifecycle exactly
//! (an in-flight guard, the same `SavedDocument::save` future, a stale-path guard on
//! completion), since the editor replaces the checkbox-clickable preview while active, so there
//! is no concurrent write path to race against.

use super::tasks::filename;
use crate::actions::MenuAction;
use crate::app::message::SavedDocument;
use crate::app::{
    Dialog, Message, Mode, NotificationKind, PendingDiscard, QUICK_TOAST_DURATION, SaveStatus,
    State,
};
use crate::domain::document::{DocumentKind, SaveError};
use crate::domain::edit::EditSession;
use crate::layout::{spacing, typography};
use crate::ui::locate_heading::DOC_SCROLL;
use crate::ui::source_gutter;
use iced::Pixels;
use iced::Task;
use iced::widget::text_editor::Action;
use std::path::PathBuf;
use std::time::{Instant, SystemTime};

impl State {
    pub(crate) fn update_edit(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::StartEdit => self.start_edit(),
            Message::ExitEdit => self.exit_edit(),
            Message::EditorAction(action) => self.editor_action(action),
            Message::SaveEdit => self.save_edit(),
            Message::EditSaved(path, text, saved) => self.edit_saved(path, text, saved),
            Message::UndoEdit => {
                if self.editing
                    && let Some(edit) = &mut self.edit
                {
                    edit.undo();
                    self.recount_find();
                }
                Task::none()
            }
            Message::RedoEdit => {
                if self.editing
                    && let Some(edit) = &mut self.edit
                {
                    edit.redo();
                    self.recount_find();
                }
                Task::none()
            }
            Message::ConfirmDiscardEdit => self.confirm_discard_edit(),
            Message::CancelDiscardEdit => {
                self.nav.pending_discard = None;
                self.close_dialog()
            }
            Message::InsertMarkdown(kind) => {
                if self.editing
                    && let Some(edit) = &mut self.edit
                {
                    edit.insert_markdown(kind, Instant::now());
                    self.recount_find();
                }
                Task::none()
            }
            _ => unreachable!("edit messages are routed by State::update"),
        }
    }

    fn start_edit(&mut self) -> Task<Message> {
        if self.current_document().is_none() {
            return Task::none();
        }
        self.sync_source_session();
        if self.edit.is_none() {
            let Mode::Folder {
                selected: Some(doc),
                ..
            } = &self.mode
            else {
                return Task::none();
            };
            self.edit = Some(EditSession::new(&doc.raw));
        }
        self.editing = true;
        self.refresh_find();
        self.start_edit_border_animation(1.0);
        // The editor only accepts keystrokes while focused (iced drops them otherwise); without
        // this, typing right after pressing Enter would silently go nowhere, and the left nav
        // would still look and act focused.
        iced::widget::operation::focus(crate::app::DOCUMENT_EDITOR)
    }

    /// Leaves a clean editor for Preview/Source, or asks what to do with unsaved changes.
    fn exit_edit(&mut self) -> Task<Message> {
        if !self.editing {
            return Task::none();
        }
        if let Some(guard) = self.guard_dirty_action(PendingDiscard::ExitEdit) {
            return guard;
        }
        self.editing = false;
        self.start_edit_border_animation(0.0);
        if let Some(edit) = &mut self.edit {
            edit.render();
        }
        self.refresh_selection();
        self.refresh_find();
        Task::none()
    }

    fn start_edit_border_animation(&mut self, target: f32) {
        if self.config.animation.enabled {
            self.edit_border.set_target(
                target,
                Instant::now(),
                crate::app::EDIT_BORDER_DURATION,
                crate::gutter::motion::Easing::Out,
            );
        } else {
            self.edit_border.snap_to(target);
        }
    }

    fn editor_action(&mut self, action: Action) -> Task<Message> {
        // The editor keeps widget focus behind a dialog, so drop what it reports.
        let read_only = !self.editing && action.is_edit();
        if !self.showing_editor() || read_only || self.menus.dialog.is_some() {
            return Task::none();
        }
        // `text_editor` reports a press or a drag through here, same as `SelectableText`
        // reports one through `Message::Selection{Started,Extended}` for the preview, but
        // never a release (`iced_widget::text_editor`'s own `Update::Release` publishes
        // nothing): `SelectionArea`, wrapping the editor the same way it wraps the preview's
        // `scrollable`, watches every raw button-release itself and clears this regardless.
        if matches!(action, Action::Click(_) | Action::Drag(_)) {
            self.selecting = true;
        }
        if let Some(edit) = &mut self.edit {
            let changes_text = action.is_edit();
            edit.perform(action, Instant::now());
            if changes_text {
                self.recount_find();
            }
        }
        self.follow_caret()
    }

    /// Scrolls `DOC_SCROLL` so the caret's logical line is visible, if it currently isn't.
    ///
    /// Giving the editor `Shrink` height (STORY-072.06, doc-005) pins cosmic-text's own
    /// scroll-to-cursor permanently at line 0, so this is rebuilt here from the same per-line
    /// heights the gutter measures (`source_gutter::layout`, `State::source_text_measure`),
    /// which both `editor_action` and `find.rs`'s `select_match_in_editor` call through. A
    /// whole wrapped logical line is treated as one unit rather than resolving the caret's own
    /// sub-row: simpler, and exact except for a caret inside a single wrapped line taller than
    /// the viewport, which is rare enough to accept for now.
    pub(super) fn follow_caret(&self) -> Task<Message> {
        let Mode::Folder {
            selected: Some(doc),
            ..
        } = &self.mode
        else {
            return Task::none();
        };
        let Some(edit) = &self.edit else {
            return Task::none();
        };
        let plain = doc.kind == DocumentKind::Text;
        let measure = self.source_text_measure();
        let size = typography::SOURCE_TEXT_SIZE * self.zoom;
        let font = crate::ui::fonts::mono();
        let line_height =
            iced::advanced::text::LineHeight::Relative(typography::source_ratio(size, measure));
        let layout = source_gutter::layout(
            &edit.content,
            measure,
            plain,
            font,
            Pixels(size),
            line_height,
        );
        let line = edit.content.cursor().position.line;
        let geometry = &self.minimap.geometry;
        let target = caret_scroll_target(
            &layout.heights,
            line,
            spacing::units(2.0),
            geometry.offset,
            geometry.viewport_height,
            geometry.max_offset(),
        );
        target.map_or_else(Task::none, |y| {
            iced::widget::operation::scroll_to(
                DOC_SCROLL,
                iced::widget::operation::AbsoluteOffset {
                    x: None,
                    y: Some(y.max(0.0)),
                },
            )
        })
    }

    /// Saves the buffer unless there is nothing to save or a save for this document is already
    /// in flight — coalesced through `nav.write_dirty` exactly like a checkbox toggle.
    fn save_edit(&mut self) -> Task<Message> {
        let Mode::Folder {
            selected: Some(doc),
            ..
        } = &self.mode
        else {
            return Task::none();
        };
        let Some(edit) = &self.edit else {
            return Task::none();
        };
        if !edit.is_dirty() {
            return Task::none();
        }
        if self.nav.write_in_flight {
            self.nav.write_dirty = true;
            return Task::none();
        }
        let (path, text, mtime) = (doc.path.clone(), edit.text(), doc.mtime());
        self.spawn_edit_save(path, text, mtime)
    }

    fn spawn_edit_save(
        &mut self,
        path: PathBuf,
        text: String,
        mtime: Option<SystemTime>,
    ) -> Task<Message> {
        self.nav.write_in_flight = true;
        self.save_status = Some(SaveStatus::Saving);
        let future = SavedDocument::save(path.clone(), text.clone(), mtime);
        Task::perform(future, move |saved| {
            Message::EditSaved(path.clone(), text.clone(), saved)
        })
    }

    /// A save finished (or failed). Ignored if the open document changed mid-save, or if a
    /// newer save for it already landed first. `saved_text` is the exact snapshot that save
    /// captured — not re-read from the buffer, which may have moved on while it was in flight
    /// (issue #84 §5.2).
    fn edit_saved(
        &mut self,
        path: PathBuf,
        saved_text: String,
        saved: SavedDocument,
    ) -> Task<Message> {
        let Some(result) = saved.take() else {
            return Task::none();
        };
        let Mode::Folder {
            selected: Some(doc),
            ..
        } = &mut self.mode
        else {
            return Task::none();
        };
        if doc.path != path {
            return Task::none();
        }
        self.nav.write_in_flight = false;
        let mut refresh_git = false;
        let retry = match result {
            Ok(mtime) => {
                doc.note_written(mtime);
                if self.nav.write_dirty {
                    self.nav.write_dirty = false;
                    self.edit
                        .as_ref()
                        .map(|edit| (doc.path.clone(), edit.text(), doc.mtime()))
                } else {
                    if let Some(edit) = &mut self.edit {
                        // A save-while-typing race (issue #84 §5.2) means the buffer may have
                        // moved on past what this save actually captured, in which case
                        // `mark_saved` correctly leaves the document dirty.
                        let still_current = edit.text() == saved_text;
                        edit.mark_saved(still_current);
                        if still_current {
                            let (items, outline) =
                                crate::domain::document::parse_markdown(&edit.text());
                            doc.raw = edit.text();
                            doc.items = items;
                            doc.outline = outline;
                        }
                    }
                    self.save_status = Some(SaveStatus::Saved(filename(&doc.path)));
                    // The write that actually landed (TASK-041), not one a pending edit is about
                    // to replace -- see `tasks.rs::document_saved`'s identical reasoning.
                    refresh_git = true;
                    None
                }
            }
            Err(SaveError::ReadOnly) => {
                tracing::warn!(context = "fs", path = %path.display(), "failed to save: read-only");
                self.save_status = Some(SaveStatus::ReadOnly);
                self.nav.write_dirty = false;
                None
            }
            Err(SaveError::ExternalChange) => {
                tracing::warn!(context = "fs", path = %path.display(), "failed to save: changed externally");
                self.save_status = Some(SaveStatus::ExternalChange);
                self.nav.write_dirty = false;
                None
            }
            Err(SaveError::Io(err)) => {
                tracing::error!(context = "fs", path = %path.display(), error = %err, "failed to save");
                self.save_status = Some(SaveStatus::Failed(err.to_string()));
                None
            }
        };
        let after_save = match self.nav.pending_discard.take() {
            Some(action) if self.edit.as_ref().is_none_or(|edit| !edit.is_dirty()) => {
                self.edit = None;
                self.editing = false;
                self.refresh_selection();
                self.refresh_find();
                self.start_edit_border_animation(0.0);
                self.close_dialog().chain(self.replay(action))
            }
            Some(action) => {
                // Still dirty (a race, or the write failed): leave the dialog up so the user
                // can try again rather than silently dropping the action they asked for.
                self.nav.pending_discard = Some(action);
                Task::none()
            }
            None => Task::none(),
        };
        let retry_task = match retry {
            Some((path, text, mtime)) => {
                Task::batch([self.spawn_edit_save(path, text, mtime), after_save])
            }
            None => after_save,
        };
        if refresh_git {
            Task::batch([retry_task, self.maybe_refresh_git_status()])
        } else {
            retry_task
        }
    }

    /// Discards the dirty buffer and proceeds with the action it was blocking.
    fn confirm_discard_edit(&mut self) -> Task<Message> {
        self.edit = None;
        self.editing = false;
        self.refresh_selection();
        self.refresh_find();
        self.start_edit_border_animation(0.0);
        let action = self.nav.pending_discard.take();
        let restore = self.close_dialog();
        let toast = self.notify_expiring(
            NotificationKind::Warning,
            "Changes discarded.",
            QUICK_TOAST_DURATION,
        );
        let Some(action) = action else {
            return Task::batch([restore, toast]);
        };
        Task::batch([restore, toast, self.replay(action)])
    }

    /// Replays a `PendingDiscard` action once the discard-changes dialog resolves in its
    /// favor (confirmed, or a deferred save finished and the buffer is clean again).
    fn replay(&mut self, action: PendingDiscard) -> Task<Message> {
        match action {
            PendingDiscard::OpenFile(path) => self.update(Message::FileSelected(path)),
            PendingDiscard::OpenWorkspace(request, view) => self.request_open(request, view),
            PendingDiscard::ToggleFolder(path) => self.update(Message::ToggleFolder(path)),
            PendingDiscard::SelectFolder(path) => self.select_folder(path),
            PendingDiscard::ExitEdit => self.update(Message::ExitEdit),
            PendingDiscard::HistoryBack => self.update(Message::HistoryBack),
            PendingDiscard::HistoryForward => self.update(Message::HistoryForward),
            PendingDiscard::CloseCurrent => {
                self.update(Message::MenuAction(MenuAction::CloseCurrent))
            }
            // Re-guarded rather than exiting outright (STORY-018.03 AC#6): the active tab is
            // clean by now, but another tab parked elsewhere may still be dirty, and this walks
            // to it (see `guard_dirty_action`'s own `Quit` branch below). `quit` saves the
            // session right before it actually exits (STORY-018.06).
            PendingDiscard::Quit => self.quit(),
        }
    }

    /// Guards a navigate-away or quit action against an open, dirty editing session: stashes
    /// it and asks Save/Discard/Cancel instead of silently dropping unsaved changes (issue
    /// #84's "close dirty document" rule). Returns `None` when there's nothing to guard
    /// against, so the caller proceeds with `action` as usual.
    pub(crate) fn guard_dirty_action(&mut self, action: PendingDiscard) -> Option<Task<Message>> {
        if matches!(action, PendingDiscard::Quit) && !self.has_unsaved_edit() {
            // AC#6's other half: quitting must also ask about a tab that isn't the active one.
            // Switching to it never prompts on its own, so the dirty check just above (which
            // only ever looks at the active tab) now applies to that tab for real, and opens the
            // dialog below for it -- `replay`'s `Quit` arm calls back in here once it resolves,
            // walking to the next dirty tab (if any) the same way, until every tab is clean.
            let index = self.first_dirty_parked_tab()?;
            let switch = self.switch_tab(index);
            let guard = self.guard_dirty_action(action).unwrap_or_else(Task::none);
            return Some(Task::batch([switch, guard]));
        }
        if !self.has_unsaved_edit() {
            return None;
        }
        // Already asking: the first action stands, except that quitting wins.
        if self.menus.dialog == Some(Dialog::DiscardEditChanges) {
            if matches!(action, PendingDiscard::Quit) {
                self.nav.pending_discard = Some(action);
            }
            return Some(Task::none());
        }
        self.nav.pending_discard = Some(action);
        // Any open started before the edit must not replace this workspace while the dialog
        // is pending. A confirmed workspace action starts a fresh open.
        self.nav.open_generation = self.nav.open_generation.wrapping_add(1);
        self.nav.opening = None;
        Some(self.open_dialog(Dialog::DiscardEditChanges))
    }

    /// The first tab, by `TabSet`/`self.parked` index, parked with its own dirty editing session
    /// (STORY-018.03 AC#6) -- the active tab's own dirtiness lives in `self.edit`, not here, and
    /// is never what this looks for.
    fn first_dirty_parked_tab(&self) -> Option<usize> {
        self.parked.iter().position(|parked| {
            parked
                .as_ref()
                .is_some_and(|tab| tab.edit.as_ref().is_some_and(EditSession::is_dirty))
        })
    }
}

/// The `DOC_SCROLL` offset that brings logical line `line` into view, or `None` if it already
/// is. `heights` are that line's and every line before it's wrapped height, in document order,
/// at zero pad; `pad_top` is the scrollable content's own top padding, since line 0's row sits
/// at `pad_top`, not at `0`. A line taller than `viewport_height` is pinned to its top rather
/// than its bottom, so at least the start of it (where the caret usually lands first) is shown.
fn caret_scroll_target(
    heights: &[f32],
    line: usize,
    pad_top: f32,
    viewport_top: f32,
    viewport_height: f32,
    max_offset: f32,
) -> Option<f32> {
    let top = pad_top + heights.iter().take(line).sum::<f32>();
    let height = heights.get(line).copied().unwrap_or(0.0);
    let bottom = top + height;
    let viewport_bottom = viewport_top + viewport_height;
    if top < viewport_top {
        Some(top.max(0.0))
    } else if bottom > viewport_bottom && viewport_height > 0.0 {
        Some((bottom - viewport_height).min(max_offset).max(0.0))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::MenuAction;
    use crate::app::Control;
    use crate::domain::document::Document;
    use iced::keyboard::{Key, Modifiers, key::Named};
    use iced::widget::text_editor::{Action, Edit, Motion};
    use std::fs;

    fn open_doc(dir: &std::path::Path, name: &str, body: &str) -> (State, PathBuf) {
        let path = dir.join(name);
        fs::write(&path, body).unwrap();
        let mut state = State::blank();
        let doc = Document::open(path.clone()).unwrap();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![path.clone()],
            query: String::new(),
            selected: Some(doc),
        };
        (state, path)
    }

    /// Types `c` at the end of the buffer, through the same `Message` path the view would send.
    fn type_char(state: &mut State, c: char) {
        let _ = state.update(Message::EditorAction(Action::Move(Motion::DocumentEnd)));
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert(c))));
    }

    #[test]
    fn editing_without_saving_leaves_the_file_on_disk_unchanged() {
        let dir = crate::testutil::scratch_dir("edit-no-save");
        let (mut state, path) = open_doc(&dir, "a.md", "hello");
        let _ = state.update(Message::StartEdit);
        assert!(state.editing);
        type_char(&mut state, '!');
        assert_eq!(fs::read_to_string(&path).unwrap(), "hello");
        assert!(state.edit.as_ref().unwrap().is_dirty());
    }

    #[test]
    fn saving_writes_the_file_and_marks_the_session_clean() {
        let dir = crate::testutil::scratch_dir("edit-save");
        let (mut state, path) = open_doc(&dir, "a.md", "hello");
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        let _ = state.update(Message::SaveEdit);
        assert!(state.nav.write_in_flight);
        let mtime = fs::metadata(&path).unwrap().modified().unwrap();
        let _ = state.update(Message::EditSaved(
            path.clone(),
            "hello!".into(),
            SavedDocument::ready(Ok(mtime)),
        ));
        assert!(!state.nav.write_in_flight);
        assert!(!state.edit.as_ref().unwrap().is_dirty());
        assert_eq!(state.save_status, Some(SaveStatus::Saved("a.md".into())));
        // TASK-041: a save that actually landed refreshes the git status footer.
        assert!(state.git_loading);
    }

    #[test]
    fn exiting_a_clean_session_keeps_the_buffer_and_history() {
        let dir = crate::testutil::scratch_dir("edit-reenter");
        let (mut state, path) = open_doc(&dir, "a.md", "hello");
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        let _ = state.update(Message::EditSaved(
            path,
            "hello!".into(),
            SavedDocument::ready(Ok(SystemTime::now())),
        ));
        let _ = state.update(Message::ExitEdit);
        assert!(!state.editing, "back to preview");
        assert!(
            state.edit.is_some(),
            "the session itself survives leaving edit mode"
        );
        let _ = state.update(Message::StartEdit);
        assert!(state.editing);
        assert_eq!(state.edit.as_ref().unwrap().text(), "hello!");
        assert!(state.edit.as_ref().unwrap().can_undo());
    }

    #[test]
    fn dirty_exit_prompts_and_cancel_keeps_editing() {
        let dir = crate::testutil::scratch_dir("edit-exit-cancel");
        let (mut state, path) = open_doc(&dir, "a.md", "hello");
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        let _ = state.update(Message::ExitEdit);
        assert!(state.editing);
        assert!(matches!(
            state.nav.pending_discard,
            Some(PendingDiscard::ExitEdit)
        ));
        assert!(matches!(
            state.menus.dialog,
            Some(Dialog::DiscardEditChanges)
        ));
        let _ = state.update(Message::CancelDiscardEdit);
        assert!(state.editing);
        assert_eq!(state.edit.as_ref().unwrap().text(), "hello!");
        assert_eq!(fs::read_to_string(path).unwrap(), "hello");
    }

    #[test]
    fn dirty_exit_discard_drops_buffer_and_save_waits_for_success() {
        let dir = crate::testutil::scratch_dir("edit-exit-resolve");
        let (mut state, path) = open_doc(&dir, "a.md", "hello");
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        let _ = state.update(Message::ExitEdit);
        let _ = state.update(Message::SaveEdit);
        assert!(state.editing);
        let _ = state.update(Message::EditSaved(
            path.clone(),
            "hello!".into(),
            SavedDocument::ready(Err(SaveError::ReadOnly)),
        ));
        assert!(state.editing);
        assert!(state.edit.as_ref().unwrap().is_dirty());
        assert_eq!(state.save_status, Some(SaveStatus::ReadOnly));
        assert!(matches!(
            state.menus.dialog,
            Some(Dialog::DiscardEditChanges)
        ));
        let _ = state.update(Message::SaveEdit);
        let _ = state.update(Message::EditSaved(
            path.clone(),
            "hello!".into(),
            SavedDocument::ready(Ok(SystemTime::now())),
        ));
        assert!(!state.editing);
        assert!(state.edit.is_none());
        assert!(state.menus.dialog.is_none());

        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '?');
        let _ = state.update(Message::ExitEdit);
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert!(!state.editing);
        assert!(state.edit.is_none());
        assert!(state.menus.dialog.is_none());
    }

    #[test]
    fn selecting_another_file_with_a_dirty_buffer_asks_first() {
        let dir = crate::testutil::scratch_dir("edit-guard");
        let other = dir.join("b.md");
        fs::write(&other, "# b").unwrap();
        let (mut state, _path) = open_doc(&dir, "a.md", "hello");
        if let Mode::Folder { files, .. } = &mut state.mode {
            files.push(other.clone());
        }
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        let _ = state.update(Message::FileSelected(other.clone()));
        assert!(matches!(
            state.menus.dialog,
            Some(Dialog::DiscardEditChanges)
        ));
        assert!(matches!(
            state.nav.pending_discard,
            Some(PendingDiscard::OpenFile(ref p)) if p == &other
        ));
        // The navigation did not happen yet — the original file is still open.
        if let Mode::Folder { selected, .. } = &state.mode {
            assert!(selected.as_ref().unwrap().path.ends_with("a.md"));
        }
    }

    #[test]
    fn discarding_opens_the_file_that_was_waiting() {
        let dir = crate::testutil::scratch_dir("edit-discard");
        let other = dir.join("b.md");
        fs::write(&other, "# b").unwrap();
        let (mut state, _path) = open_doc(&dir, "a.md", "hello");
        if let Mode::Folder { files, .. } = &mut state.mode {
            files.push(other.clone());
        }
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        let _ = state.update(Message::FileSelected(other.clone()));
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert!(state.edit.is_none() && !state.editing);
        assert!(state.menus.dialog.is_none());
        assert_eq!(state.nav.cursor, Some(other));
        assert_eq!(state.notifications.len(), 1);
        assert!(matches!(
            state.notifications[0].kind,
            NotificationKind::Warning
        ));
    }

    #[test]
    fn cancelling_keeps_the_dirty_buffer_and_the_original_file_open() {
        let dir = crate::testutil::scratch_dir("edit-cancel");
        let other = dir.join("b.md");
        fs::write(&other, "# b").unwrap();
        let (mut state, _path) = open_doc(&dir, "a.md", "hello");
        if let Mode::Folder { files, .. } = &mut state.mode {
            files.push(other.clone());
        }
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        let _ = state.update(Message::FileSelected(other));
        let _ = state.update(Message::CancelDiscardEdit);
        assert!(state.menus.dialog.is_none());
        assert!(state.nav.pending_discard.is_none());
        assert!(state.edit.as_ref().unwrap().is_dirty());
        if let Mode::Folder { selected, .. } = &state.mode {
            assert!(selected.as_ref().unwrap().path.ends_with("a.md"));
        }
    }

    #[test]
    fn a_save_for_a_document_no_longer_open_is_ignored() {
        let dir = crate::testutil::scratch_dir("edit-stale-save");
        let (mut state, _path) = open_doc(&dir, "a.md", "hello");
        let other = dir.join("other.md");
        fs::write(&other, "# other").unwrap();
        let _ = state.update(Message::EditSaved(
            other,
            "# other".into(),
            SavedDocument::ready(Ok(SystemTime::now())),
        ));
        assert!(state.save_status.is_none());
    }

    #[test]
    fn save_while_typing_leaves_the_newer_edit_dirty() {
        let dir = crate::testutil::scratch_dir("edit-race");
        let (mut state, path) = open_doc(&dir, "a.md", "hello");
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        let _ = state.update(Message::SaveEdit);
        // More typing happens before the save completes.
        type_char(&mut state, '?');
        let mtime = fs::metadata(&path).unwrap().modified().unwrap();
        let _ = state.update(Message::EditSaved(
            path.clone(),
            "hello!".into(),
            SavedDocument::ready(Ok(mtime)),
        ));
        assert!(
            state.edit.as_ref().unwrap().is_dirty(),
            "the save only captured \"hello!\", not \"hello!?\""
        );
    }

    #[test]
    fn undo_and_redo_round_trip_through_the_messages() {
        let dir = crate::testutil::scratch_dir("edit-undo");
        let (mut state, _path) = open_doc(&dir, "a.md", "hello");
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        let _ = state.update(Message::UndoEdit);
        assert_eq!(state.edit.as_ref().unwrap().text(), "hello");
        let _ = state.update(Message::RedoEdit);
        assert_eq!(state.edit.as_ref().unwrap().text(), "hello!");
    }

    fn press(state: &mut State, key: Named, modifiers: Modifiers) {
        let _ = state.update(Message::KeyPressed(Key::Named(key), modifiers, false));
    }

    fn chord(state: &mut State, key: &str) {
        let key = Key::Character(key.into());
        let _ = state.update(Message::KeyPressed(key, Modifiers::CTRL, false));
    }

    /// Editing `a.md`, dirty, with `b.md` beside it in the Files list.
    fn dirty_beside_another(tag: &str) -> (State, PathBuf, PathBuf) {
        let dir = crate::testutil::scratch_dir(tag);
        let (mut state, path) = open_doc(&dir, "a.md", "# a");
        let other = dir.join("b.md");
        fs::write(&other, "# b").unwrap();
        if let Mode::Folder { files, .. } = &mut state.mode {
            files.push(other.clone());
        }
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        (state, path, other)
    }

    fn pending_exit(state: &State) -> bool {
        matches!(state.menus.dialog, Some(Dialog::DiscardEditChanges))
            && matches!(state.nav.pending_discard, Some(PendingDiscard::ExitEdit))
    }

    #[test]
    fn arrows_move_between_dialog_buttons_and_leave_the_files_list_alone() {
        let (mut state, _, _) = dirty_beside_another("modal-arrows");
        let _ = state.update(Message::ExitEdit);
        // STORY-082.02: the dialog now opens on Save, not Cancel.
        for (key, highlight) in [
            (Named::ArrowLeft, Control::Cancel),
            (Named::ArrowUp, Control::Discard),
            (Named::ArrowRight, Control::Cancel),
            (Named::ArrowDown, Control::Save),
        ] {
            press(&mut state, key, Modifiers::empty());
            assert_eq!(state.dialog_control(), Some(highlight));
        }
        assert_eq!(state.nav.cursor, None);
        assert!(pending_exit(&state));
    }

    #[test]
    fn a_bare_enter_on_dialog_open_saves_instead_of_cancelling() {
        let (mut state, path, _) = dirty_beside_another("modal-bare-enter");
        let _ = state.update(Message::ExitEdit);
        assert!(pending_exit(&state));
        assert_eq!(state.dialog_control(), Some(Control::Save));
        press(&mut state, Named::Enter, Modifiers::empty());
        assert!(state.nav.write_in_flight);
        let _ = state.update(Message::EditSaved(
            path,
            "# a!".into(),
            SavedDocument::ready(Ok(SystemTime::now())),
        ));
        assert!(!state.editing);
        assert!(state.edit.is_none());
        assert!(state.menus.dialog.is_none());
    }

    #[test]
    fn nothing_but_quit_replaces_the_pending_action() {
        let (mut state, _, other) = dirty_beside_another("modal-contain");
        let _ = state.update(Message::ExitEdit);
        for key in ["w", "/", "z"] {
            chord(&mut state, key);
        }
        press(
            &mut state,
            Named::PageDown,
            Modifiers::CTRL | Modifiers::SHIFT,
        );
        let _ = state.update(Message::MenuAction(MenuAction::Shortcuts));
        let _ = state.update(Message::MenuAction(MenuAction::CloseCurrent));
        let _ = state.update(Message::FileSelected(other.clone()));
        let _ = state.update(Message::FileDropped(other));
        assert!(pending_exit(&state));
        assert_eq!(state.gutters.left_tab, crate::gutter::LeftTab::Files);
        assert!(state.edit.as_ref().unwrap().is_dirty());

        chord(&mut state, "q");
        assert!(matches!(
            state.nav.pending_discard,
            Some(PendingDiscard::Quit)
        ));
    }

    #[test]
    fn the_editor_ignores_input_while_a_dialog_is_open() {
        let (mut state, _, _) = dirty_beside_another("modal-editor");
        let before = state.edit.as_ref().unwrap().text();
        let _ = state.update(Message::MenuAction(MenuAction::CloseCurrent));
        type_char(&mut state, '?');
        let _ = state.update(Message::KeyPressed(
            Key::Named(Named::ArrowLeft),
            Modifiers::empty(),
            true,
        ));
        assert_eq!(state.edit.as_ref().unwrap().text(), before);
        // STORY-082.02: the ignored arrow leaves the highlight on the dialog's default, Save.
        assert_eq!(state.dialog_control(), Some(crate::app::Control::Save));
    }

    #[test]
    fn cancel_puts_the_files_highlight_back_on_the_edited_document() {
        let (mut state, path, _) = dirty_beside_another("modal-cancel");
        press(&mut state, Named::ArrowDown, Modifiers::empty());
        let picked = state.nav.cursor.clone().unwrap();
        let _ = state.update(Message::NavCommit(state.nav.generation, picked));
        assert!(state.menus.dialog.is_some());
        press(&mut state, Named::Escape, Modifiers::empty());
        assert_eq!(state.nav.cursor, Some(path));
        assert!(state.editing);
    }

    #[test]
    fn ctrl_s_saves_directly_from_the_discard_dialog() {
        let (mut state, path, _) = dirty_beside_another("modal-ctrl-s");
        let _ = state.update(Message::ExitEdit);
        assert!(pending_exit(&state));
        chord(&mut state, "s");
        assert!(state.nav.write_in_flight);
        let _ = state.update(Message::EditSaved(
            path,
            "# a!".into(),
            SavedDocument::ready(Ok(SystemTime::now())),
        ));
        assert!(!state.editing);
        assert!(state.edit.is_none());
        assert!(state.menus.dialog.is_none());
    }

    #[test]
    fn ctrl_s_does_nothing_in_a_dialog_with_nothing_to_save() {
        let (mut state, _, other) = dirty_beside_another("modal-ctrl-s-unrelated");
        // STORY-074/etc.'s delete flow doesn't route through `guard_dirty_action`, so
        // `ConfirmDelete` can be open at the same time as a dirty, unrelated edit session.
        let _ = state.update(Message::DeleteItem(other));
        assert_eq!(state.menus.dialog, Some(Dialog::ConfirmDelete));
        let before = state.edit.as_ref().unwrap().text();
        chord(&mut state, "s");
        assert!(!state.nav.write_in_flight);
        assert_eq!(state.menus.dialog, Some(Dialog::ConfirmDelete));
        assert_eq!(state.edit.as_ref().unwrap().text(), before);
    }

    #[test]
    fn a_caret_already_inside_the_viewport_needs_no_scroll() {
        let heights = [20.0, 20.0, 20.0, 20.0];
        assert_eq!(caret_scroll_target(&heights, 1, 0.0, 0.0, 100.0, 0.0), None);
    }

    #[test]
    fn a_caret_above_the_viewport_scrolls_up_to_its_own_top() {
        let heights = [20.0, 20.0, 20.0, 20.0];
        assert_eq!(
            caret_scroll_target(&heights, 1, 0.0, 60.0, 50.0, 80.0),
            Some(20.0)
        );
    }

    #[test]
    fn a_caret_below_the_viewport_scrolls_down_to_reveal_its_bottom() {
        let heights = [20.0, 20.0, 20.0, 20.0];
        // Line 3 spans [60, 80); a 50px viewport must end at 80 to show it, so start at 30.
        assert_eq!(
            caret_scroll_target(&heights, 3, 0.0, 0.0, 50.0, 1000.0),
            Some(30.0)
        );
    }

    #[test]
    fn scrolling_down_to_the_caret_never_passes_the_scrollable_s_own_max_offset() {
        let heights = [20.0, 20.0, 20.0, 20.0];
        assert_eq!(
            caret_scroll_target(&heights, 3, 0.0, 0.0, 50.0, 10.0),
            Some(10.0)
        );
    }

    #[test]
    fn a_click_or_drag_in_the_editor_arms_the_shared_drag_auto_scroll_flag() {
        let dir = crate::testutil::scratch_dir("editor-drag-selecting");
        let (mut state, _) = open_doc(&dir, "a.md", "# a\nsome body text here");
        let _ = state.update(Message::StartEdit);
        assert!(!state.selecting);
        let _ = state.update(Message::EditorAction(Action::Click(iced::Point::new(
            0.0, 0.0,
        ))));
        assert!(
            state.selecting,
            "a press in the editor arms SelectionArea's autoscroll"
        );
        state.selecting = false;
        let _ = state.update(Message::EditorAction(Action::Drag(iced::Point::new(
            10.0, 10.0,
        ))));
        assert!(state.selecting, "a drag in the editor arms it too");
    }

    #[test]
    fn plain_typing_does_not_arm_the_drag_auto_scroll_flag() {
        let dir = crate::testutil::scratch_dir("editor-typing-not-selecting");
        let (mut state, _) = open_doc(&dir, "a.md", "# a");
        let _ = state.update(Message::StartEdit);
        type_char(&mut state, '!');
        assert!(!state.selecting);
    }

    #[test]
    fn top_padding_shifts_every_line_s_position_down_by_the_same_amount() {
        let heights = [20.0, 20.0];
        // Line 1's top is 20 (heights[0]) plus 16 of padding: 36, not 20.
        assert_eq!(
            caret_scroll_target(&heights, 1, 16.0, 100.0, 10.0, 1000.0),
            Some(36.0)
        );
    }
}

#[cfg(test)]
mod read_only_tests {
    use crate::app::{DocumentView, Message, Mode, State};
    use crate::domain::document::Document;
    use iced::widget::text_editor::{Action, Edit};
    use std::sync::Arc;

    fn viewing_source(markdown: &str) -> (State, crate::testutil::ScratchDir) {
        let dir = crate::testutil::scratch_dir("read-only-source");
        let path = dir.join("a.md");
        std::fs::write(&path, markdown).unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![path.clone()],
            query: String::new(),
            selected: Document::open(path).ok(),
        };
        state.toggle_document_view();
        (state, dir)
    }

    fn text(state: &State) -> String {
        state.edit.as_ref().unwrap().text()
    }

    fn act(state: &mut State, action: Action) {
        let _ = state.update(Message::EditorAction(action));
    }

    #[test]
    fn typing_paste_and_cut_change_nothing() {
        let (mut state, _dir) = viewing_source("one two\n");
        let _ = state.update(Message::SelectAll);
        for edit in [
            Edit::Insert('x'),
            Edit::Paste(Arc::new("pasted".to_string())),
            Edit::Delete,
            Edit::Enter,
        ] {
            act(&mut state, Action::Edit(edit));
        }
        assert_eq!(text(&state), "one two\n");
        assert!(!state.has_unsaved_edit());
    }

    #[test]
    fn select_all_and_copy_read_the_buffer() {
        let (mut state, _dir) = viewing_source("one\n\ntwo");
        let _ = state.update(Message::SelectAll);
        assert_eq!(state.selected_text().as_deref(), Some("one\n\ntwo"));
    }

    #[test]
    fn editing_starts_on_the_same_buffer_and_keeps_the_selection() {
        let (mut state, _dir) = viewing_source("one");
        let _ = state.update(Message::SelectAll);
        let _ = state.update(Message::StartEdit);
        assert!(state.editing);
        assert_eq!(state.selected_text().as_deref(), Some("one"));
    }

    #[test]
    fn unsaved_changes_show_in_source_after_leaving_the_editor() {
        let (mut state, _dir) = viewing_source("one");
        state.toggle_document_view();
        let _ = state.update(Message::StartEdit);
        act(&mut state, Action::Edit(Edit::Insert('!')));
        state.editing = false;
        state.toggle_document_view();
        assert!(state.document_view == DocumentView::Source);
        assert_eq!(text(&state), "!one");
    }

    #[test]
    fn find_counts_every_match() {
        let (mut state, _dir) = viewing_source("two two\ntwo");
        let _ = state.update(Message::FindChanged("two".into()));
        assert_eq!(state.find.matches, [0, 0, 1]);
        assert_eq!(state.selected_text().as_deref(), Some("two"));
    }

    #[test]
    fn a_clean_buffer_follows_a_change_made_to_the_document() {
        let (mut state, _dir) = viewing_source("old");
        state.toggle_document_view();
        let Mode::Folder {
            selected: Some(doc),
            ..
        } = &mut state.mode
        else {
            unreachable!()
        };
        doc.raw = "new".to_string();
        let _ = state.update(Message::StartEdit);
        assert_eq!(text(&state), "new");
    }
}
