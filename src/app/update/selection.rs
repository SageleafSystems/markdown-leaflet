// SPDX-License-Identifier: GPL-3.0-or-later
//! Drag-selecting rendered preview text and copying it.

use crate::app::{FIND_INPUT, Message, State};
use crate::domain::selection::{Position, Selection};
use crate::ui::locate_heading::DOC_SCROLL;
use iced::Task;
use iced::widget::text_editor::Action;

/// Longest query Find Selection puts in the find box.
const FIND_SELECTION_MAX_CHARS: usize = 200;

impl State {
    pub(crate) fn update_selection(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SelectionStarted(block, offset) => {
                self.selection = Some(Selection::at(Position { block, offset }));
                self.selecting = true;
                Task::none()
            }
            Message::SelectionExtended(block, offset) => {
                if self.selecting {
                    let position = Position { block, offset };
                    match &mut self.selection {
                        Some(selection) => selection.extend(position),
                        // Dragging was armed by a press on blank space (no leaf under the
                        // pointer to start from): the drag's first touch of actual text
                        // becomes the anchor, so a selection can still begin from there.
                        None => self.selection = Some(Selection::at(position)),
                    }
                }
                Task::none()
            }
            Message::SelectionExtendedTo(block, offset) => {
                let to = Position { block, offset };
                match &mut self.selection {
                    Some(selection) => selection.extend(to),
                    None => self.selection = Some(Selection::at(to)),
                }
                self.selecting = true;
                Task::none()
            }
            Message::SelectionRange(block, start, end) => {
                self.selection = Some(Selection {
                    anchor: Position {
                        block,
                        offset: start,
                    },
                    head: Position { block, offset: end },
                });
                self.selecting = false;
                self.write_primary()
            }
            Message::SelectionEnded => {
                self.selecting = false;
                self.autoscroll = 0.0;
                self.write_primary()
            }
            Message::SelectionCleared => {
                self.selection = None;
                self.selecting = false;
                self.autoscroll = 0.0;
                Task::none()
            }
            Message::SelectionPressedBlank => {
                self.selection = None;
                self.selecting = true;
                self.autoscroll = 0.0;
                Task::none()
            }
            Message::SelectAll if self.showing_editor() => {
                let Some(edit) = &mut self.edit else {
                    return Task::none();
                };
                edit.content.perform(Action::SelectAll);
                // The editor only draws its selection while focused.
                Task::batch([
                    iced::widget::operation::focus(crate::app::DOCUMENT_EDITOR),
                    self.write_primary(),
                ])
            }
            Message::SelectAll => {
                self.selection = Selection::all(
                    self.leaves
                        .iter()
                        .map(|(block, text)| (*block, text.as_str())),
                );
                self.selecting = false;
                self.write_primary()
            }
            Message::SelectionAutoScroll(speed) => {
                self.autoscroll = if self.selecting { speed } else { 0.0 };
                Task::none()
            }
            Message::AutoScrollTick => {
                if !self.selecting || self.autoscroll == 0.0 {
                    return Task::none();
                }
                iced::widget::operation::scroll_by(
                    DOC_SCROLL,
                    iced::widget::operation::AbsoluteOffset {
                        x: 0.0,
                        y: self.autoscroll,
                    },
                )
            }
            Message::CopySelection => match self.selected_text() {
                Some(text) => iced::clipboard::write(text),
                None => Task::none(),
            },
            Message::FindSelection => {
                let Some(query) = self.selected_text().and_then(|text| {
                    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
                    Some(
                        line.chars()
                            .take(FIND_SELECTION_MAX_CHARS)
                            .collect::<String>(),
                    )
                }) else {
                    return Task::none();
                };
                self.find.query = query;
                self.find.visible = true;
                self.refresh_find();
                Task::batch([
                    iced::widget::operation::focus(FIND_INPUT),
                    self.locate_find(),
                ])
            }
            _ => unreachable!("selection messages are routed by State::update"),
        }
    }

    /// Mirrors the selection into the X11/Wayland primary selection, so a
    /// middle-click pastes it into other apps.
    #[cfg(all(unix, not(target_os = "macos")))]
    fn write_primary(&self) -> Task<Message> {
        self.selected_text()
            .map_or_else(Task::none, iced::clipboard::write_primary)
    }

    #[cfg(not(all(unix, not(target_os = "macos"))))]
    #[allow(clippy::unused_self)] // Same signature as the Linux version, which reads the selection.
    fn write_primary(&self) -> Task<Message> {
        Task::none()
    }

    /// The selected text, of the editor or the preview. Leaves of the same block (e.g. a code block's lines, or a
    /// list's items) join with a single newline, matching their tight visual spacing; leaves
    /// of different blocks (paragraphs, headings, sections) join with a blank line, matching
    /// the gap the preview actually renders between them. `None` when nothing is selected.
    pub(crate) fn selected_text(&self) -> Option<String> {
        if self.showing_editor() {
            return self.edit.as_ref()?.content.selection();
        }
        let selection = self.selection.filter(|selection| !selection.is_empty())?;
        let mut leaves: Vec<_> = self
            .leaves
            .iter()
            .filter(|(block, _)| selection.touches(*block))
            .collect();
        leaves.sort_by_key(|(block, _)| *block);
        let mut text = String::new();
        let mut previous_item = None;
        for (block, content) in leaves {
            let Some(range) = selection.range_in(*block, content.len()) else {
                continue;
            };
            if let Some(item) = previous_item {
                text.push_str(if item == block.item { "\n" } else { "\n\n" });
            }
            text.push_str(&content[range]);
            previous_item = Some(block.item);
        }
        (!text.is_empty()).then_some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::selection::BlockId;

    fn pos(item: usize, leaf: usize, offset: usize) -> Position {
        Position {
            block: BlockId { item, leaf },
            offset,
        }
    }

    #[test]
    fn a_press_on_blank_space_then_a_drag_into_text_starts_a_selection() {
        let mut state = State::blank();
        state.leaves = vec![(BlockId { item: 0, leaf: 0 }, "Body text".into())];
        // Press landed on blank space (no leaf under the pointer), not on text.
        let _ = state.update(Message::SelectionPressedBlank);
        assert!(state.selection.is_none(), "nothing to anchor on yet");
        assert!(state.selecting, "armed for a drag that might cross text");
        // The drag then crosses into the leaf.
        let _ = state.update(Message::SelectionExtended(BlockId { item: 0, leaf: 0 }, 5));
        assert_eq!(
            state.selection,
            Some(Selection::at(pos(0, 0, 5))),
            "the first text the drag touched becomes the anchor"
        );
        let _ = state.update(Message::SelectionExtended(BlockId { item: 0, leaf: 0 }, 9));
        assert_eq!(state.selected_text().as_deref(), Some("text"));
    }

    #[test]
    fn releasing_over_blank_space_still_ends_the_drag() {
        let mut state = State::blank();
        state.leaves = vec![(BlockId { item: 0, leaf: 0 }, "Body text".into())];
        let _ = state.update(Message::SelectionPressedBlank);
        let _ = state.update(Message::SelectionExtended(BlockId { item: 0, leaf: 0 }, 0));
        let _ = state.update(Message::SelectionExtended(BlockId { item: 0, leaf: 0 }, 4));
        // The release lands back over blank space: no leaf is under the pointer to publish
        // SelectionEnded, so SelectionArea itself must (see `ui::selection_area`).
        let _ = state.update(Message::SelectionEnded);
        assert!(!state.selecting);
        assert!(
            state.selection.is_some(),
            "the selection made during the drag survives"
        );
    }

    #[test]
    fn different_blocks_copy_with_a_blank_line_between_them() {
        let mut state = State::blank();
        state.leaves = vec![
            (BlockId { item: 0, leaf: 0 }, "Heading".into()),
            (BlockId { item: 1, leaf: 0 }, "First paragraph.".into()),
            (BlockId { item: 2, leaf: 0 }, "Second paragraph.".into()),
        ];
        state.selection = Some(Selection {
            anchor: pos(0, 0, 0),
            head: pos(2, 0, "Second paragraph.".len()),
        });
        assert_eq!(
            state.selected_text().as_deref(),
            Some("Heading\n\nFirst paragraph.\n\nSecond paragraph.")
        );
    }

    #[test]
    fn leaves_of_the_same_block_copy_with_a_single_newline() {
        let mut state = State::blank();
        // A code block's lines (or a list's rows) are several leaves under one item.
        state.leaves = vec![
            (BlockId { item: 0, leaf: 0 }, "line one".into()),
            (BlockId { item: 0, leaf: 1 }, String::new()),
            (BlockId { item: 0, leaf: 2 }, "line three".into()),
        ];
        state.selection = Some(Selection {
            anchor: pos(0, 0, 0),
            head: pos(0, 2, "line three".len()),
        });
        assert_eq!(
            state.selected_text().as_deref(),
            Some("line one\n\nline three"),
            "the blank middle line still contributes its line break"
        );
    }
}
