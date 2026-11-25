// SPDX-License-Identifier: GPL-3.0-or-later
//! Tab/Shift+Tab focus cycling through the open document's headings, images, and links (issues
//! #116, #118). Dispatched directly from `Command::NavToggleFolder`/`FocusPreviousTarget` in
//! `update/keyboard.rs`, the same way `NavUp`/`NavDown` call a plain `State` method with no
//! `Message` of their own — there's nothing here any other code path needs to trigger.

use crate::app::{Message, State};
use crate::domain::focus;
use iced::Task;
use iced::widget::markdown;

/// Which way Tab/Shift+Tab moves focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FocusDirection {
    Next,
    Previous,
}

impl State {
    /// Moves `focused` to the next or previous entry of `focus_targets`, wrapping around; a
    /// no-op with nothing to focus (an empty document, or Source view).
    pub(crate) fn focus_document(&mut self, direction: FocusDirection) -> Task<Message> {
        let len = self.focus_targets.len();
        self.focused = match direction {
            FocusDirection::Next => focus::next(self.focused, len),
            FocusDirection::Previous => focus::previous(self.focused, len),
        };
        Task::none()
    }

    /// The URL of the currently Tab-focused link, if the focused target is one (issue #118) —
    /// what Enter/Space activates, the same link `focus::targets` counted it as.
    pub(crate) fn focused_link(&self) -> Option<markdown::Uri> {
        let target = self.focus_targets.get(self.focused?)?;
        let focus::Target::Link { item, nth } = *target else {
            return None;
        };
        focus::link_uri_at(&self.current_document()?.items, item, nth)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Mode;
    use crate::domain::document::Document;

    fn with_document(markdown: &str) -> (State, crate::testutil::ScratchDir) {
        let dir = crate::testutil::scratch_dir("focus-cycle");
        std::fs::write(dir.join("a.md"), markdown).unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![dir.join("a.md")],
            query: String::new(),
            selected: Document::open(dir.join("a.md")).ok(),
        };
        state.refresh_selection();
        (state, dir)
    }

    #[test]
    fn tab_focuses_the_first_target_then_advances() {
        let (mut state, _dir) = with_document("# One\n\n![alt](a.png)\n\n## Two");
        assert_eq!(state.focus_targets.len(), 3);
        let _ = state.focus_document(FocusDirection::Next);
        assert_eq!(state.focused, Some(0));
        let _ = state.focus_document(FocusDirection::Next);
        assert_eq!(state.focused, Some(1));
        let _ = state.focus_document(FocusDirection::Next);
        assert_eq!(state.focused, Some(2));
        let _ = state.focus_document(FocusDirection::Next);
        assert_eq!(state.focused, Some(0), "wraps back to the first");
    }

    #[test]
    fn shift_tab_focuses_backward_and_wraps() {
        let (mut state, _dir) = with_document("# One\n\n## Two");
        let _ = state.focus_document(FocusDirection::Previous);
        assert_eq!(state.focused, Some(1), "starts at the last target");
        let _ = state.focus_document(FocusDirection::Previous);
        assert_eq!(state.focused, Some(0));
        let _ = state.focus_document(FocusDirection::Previous);
        assert_eq!(state.focused, Some(1), "wraps back to the last");
    }

    #[test]
    fn a_document_with_nothing_to_focus_leaves_focus_untouched() {
        let (mut state, _dir) = with_document("Just a paragraph.");
        assert!(state.focus_targets.is_empty());
        let _ = state.focus_document(FocusDirection::Next);
        assert_eq!(state.focused, None);
    }

    #[test]
    fn opening_a_different_document_resets_focus() {
        let (mut state, _dir) = with_document("# One\n\n## Two");
        let _ = state.focus_document(FocusDirection::Next);
        assert_eq!(state.focused, Some(0));
        state.refresh_selection();
        assert_eq!(state.focused, None, "a fresh document starts unfocused");
    }
}
