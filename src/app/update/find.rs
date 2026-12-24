// SPDX-License-Identifier: GPL-3.0-or-later
//! Find in document.

use crate::app::{DocumentView, Message, State};
use crate::domain::find;
use crate::ui::find_viewer::FindViewer;
use crate::ui::locate_heading::{DOC_SCROLL, LocateHeading};
use crate::ui::selectable_text::Drag;
use crate::ui::theme;
use iced::widget::markdown;
use iced::widget::text_editor::{Cursor, Position};
use iced::{Element, Task};

impl State {
    pub(crate) fn update_find(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::FindChanged(query) => {
                self.find.query = query;
                self.refresh_find();
                self.locate_find()
            }
            Message::FindNext => self.step_find(1),
            Message::FindPrevious => self.step_find(-1),
            Message::CloseFind => {
                self.find.visible = false;
                Task::none()
            }
            Message::FindLocated(Some(position)) | Message::HeadingLocated(Some(position)) => {
                iced::widget::operation::scroll_to(
                    DOC_SCROLL,
                    iced::widget::operation::AbsoluteOffset {
                        x: None,
                        y: Some(position),
                    },
                )
            }
            Message::FindLocated(None) | Message::HeadingLocated(None) => Task::none(),
            Message::JumpToHeading(index) => {
                iced::advanced::widget::operate(LocateHeading::new(index))
                    .map(Message::HeadingLocated)
            }
            _ => unreachable!("find messages are routed by State::update"),
        }
    }

    pub(crate) fn refresh_find(&mut self) {
        self.find.active = 0;
        if self.find.query.is_empty() {
            self.find.matches.clear();
            return;
        }
        let mut matches = Vec::new();
        if let Some(edit) = self.edit.as_ref().filter(|_| self.editing) {
            for (index, line) in edit.content.lines().enumerate() {
                let count = find::match_ranges(&line.text, &self.find.query).len();
                matches.extend(std::iter::repeat_n(index, count));
            }
        } else if let Some(doc) = self.current_document() {
            match self.document_view {
                DocumentView::Preview => {
                    let settings = markdown::Settings::with_style(markdown::Style::from_palette(
                        theme::palette(self.appearance),
                    ));
                    for (index, item) in doc.items.iter().enumerate() {
                        let viewer = FindViewer::new(
                            &self.find.query,
                            None,
                            self.appearance,
                            index,
                            None,
                            Drag::default(),
                        );
                        let _: Element<'_, Message> =
                            markdown::view_with([item], settings, &viewer);
                        matches.extend(std::iter::repeat_n(index, viewer.count()));
                    }
                }
                DocumentView::Source => {
                    for (index, line) in doc.raw.lines().enumerate() {
                        let count = find::match_ranges(line, &self.find.query).len();
                        matches.extend(std::iter::repeat_n(index, count));
                    }
                }
            }
        }
        self.find.matches = matches;
    }

    /// Recounts after the buffer changes, staying on the same match where it can.
    pub(crate) fn recount_find(&mut self) {
        let active = self.find.active;
        self.refresh_find();
        self.find.active = active.min(self.find.matches.len().saturating_sub(1));
    }

    /// The active match as (line or block, nth match within it).
    pub(crate) fn active_match(&self) -> Option<(usize, usize)> {
        let &index = self.find.matches.get(self.find.active)?;
        let nth = self.find.matches[..self.find.active]
            .iter()
            .filter(|&&other| other == index)
            .count();
        Some((index, nth))
    }

    /// Selects the active match in the editor, which scrolls it into view.
    fn select_match_in_editor(&mut self) {
        let Some((line, nth)) = self.active_match() else {
            return;
        };
        let Some(edit) = &mut self.edit else {
            return;
        };
        let Some(range) = edit.content.line(line).and_then(|text| {
            find::match_ranges(&text.text, &self.find.query)
                .into_iter()
                .nth(nth)
        }) else {
            return;
        };
        edit.content.move_to(Cursor {
            position: Position {
                line,
                column: range.end,
            },
            selection: Some(Position {
                line,
                column: range.start,
            }),
        });
    }

    pub(crate) fn locate_find(&mut self) -> Task<Message> {
        if self.editing {
            self.select_match_in_editor();
            return self.follow_caret();
        }
        self.find
            .matches
            .get(self.find.active)
            .map_or_else(Task::none, |index| {
                iced::advanced::widget::operate(LocateHeading::for_id(format!(
                    "document-find-{index}"
                )))
                .map(Message::FindLocated)
            })
    }

    pub(crate) fn step_find(&mut self, direction: isize) -> Task<Message> {
        if self.find.matches.is_empty() {
            return Task::none();
        }
        self.find.visible = true;
        let len = self.find.matches.len() as isize;
        self.find.active = (self.find.active as isize + direction).rem_euclid(len) as usize;
        self.locate_find()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::text_editor::{Action, Edit};

    /// Editing a file holding `one two\ntwo`, with an unsaved "two " typed at the start.
    fn editing_dirty() -> (State, crate::testutil::ScratchDir) {
        let dir = crate::testutil::scratch_dir("find-editing");
        let path = dir.join("a.md");
        std::fs::write(&path, "one two\ntwo").expect("write fixture");
        let mut state = State::blank();
        state.mode = crate::app::Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![path.clone()],
            query: String::new(),
            selected: crate::domain::document::Document::open(path).ok(),
        };
        let _ = state.update(Message::StartEdit);
        for c in "two ".chars() {
            let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert(c))));
        }
        (state, dir)
    }

    fn selected(state: &State) -> Option<String> {
        state
            .edit
            .as_ref()
            .and_then(|edit| edit.content.selection())
    }

    fn cursor_line(state: &State) -> usize {
        let edit = state.edit.as_ref().expect("editing");
        edit.content.cursor().position.line
    }

    #[test]
    fn find_counts_and_steps_through_the_unsaved_buffer() {
        let (mut state, _dir) = editing_dirty();
        let _ = state.update(Message::FindChanged("two".into()));
        assert_eq!(state.find.matches, [0, 0, 1]);
        assert_eq!(selected(&state).as_deref(), Some("two"));
        assert_eq!(cursor_line(&state), 0);

        let _ = state.update(Message::FindPrevious);
        assert_eq!(cursor_line(&state), 1);
        assert_eq!(state.active_match(), Some((1, 0)));
    }

    #[test]
    fn typing_recounts_and_keeps_the_active_match() {
        let (mut state, _dir) = editing_dirty();
        let _ = state.update(Message::FindChanged("two".into()));
        let _ = state.update(Message::FindNext);
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Delete)));
        assert_eq!(state.find.matches, [0, 1]);
        assert_eq!(state.find.active, 1);

        let _ = state.update(Message::UndoEdit);
        assert!(!state.find.matches.is_empty());
        assert!(state.find.active < state.find.matches.len());
    }

    #[test]
    fn discarding_the_buffer_recounts_against_the_saved_document() {
        let (mut state, _dir) = editing_dirty();
        state.document_view = DocumentView::Source;
        let _ = state.update(Message::FindChanged("two".into()));
        let _ = state.update(Message::ExitEdit);
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert_eq!(state.find.matches, [0, 1]);
    }

    #[test]
    fn view_source_does_not_change_the_view_while_editing() {
        let (mut state, _dir) = editing_dirty();
        state.toggle_document_view();
        assert!(state.document_view == DocumentView::Preview);
    }
}
