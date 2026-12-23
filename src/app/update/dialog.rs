// SPDX-License-Identifier: GPL-3.0-or-later
//! The one focus model every dialog shares. `iced` buttons and checkboxes can't take keyboard
//! focus, so each dialog lists its controls in display order, `MenuState::dialog_highlight` picks
//! one, and Tab, arrows and Enter act on it. Text fields are stops in the same list.

use crate::app::{
    DIALOG_SCROLL, Dialog, EXCLUDE_INPUT, EXCLUDE_LIST, FIND_INPUT, GIT_COMMIT_INPUT, Message,
    NEW_ITEM_INPUT, SEARCH_INPUT, SaveStatus, State,
};
use crate::domain::create;
use crate::domain::editors::EDITORS;
use crate::domain::walk::COMMON_EXCLUDE_PRESETS;
use iced::Task;
use iced::advanced::widget::{operate, operation::focusable::unfocus};
use iced::widget::operation::{self, AbsoluteOffset, RelativeOffset};

/// How far one arrow press, and one Page press, scrolls a dialog's list.
const LINE: f32 = 48.0;
const PAGE: f32 = 288.0;

/// One keyboard stop in a dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Control {
    /// The dialog's text field.
    Field,
    Close,
    Cancel,
    Trash,
    Switch,
    Save,
    Discard,
    OpenFolder,
    OpenDocument,
    /// Index into `EDITORS`.
    OpenWith(usize),
    Always,
    RemovePattern(String),
    Preset(&'static str),
    Add,
    /// Commit, Create or Rename.
    Confirm,
}

impl State {
    /// The dialog on screen. A draft with no room inline is named in one too.
    pub(crate) fn active_dialog(&self) -> Option<Dialog> {
        self.menus.dialog.or_else(|| {
            (self.nav.draft.is_some() && !self.draft_inline()).then_some(Dialog::NewItem)
        })
    }

    /// Why the commit dialog can't commit yet, if it can't.
    pub(crate) fn commit_blocker(&self) -> Option<&'static str> {
        if self.git.as_ref().is_none_or(|status| status.staged == 0) {
            Some("Nothing staged to commit")
        } else if self.git_commit_message.trim().is_empty() {
            Some("A commit message is required")
        } else {
            None
        }
    }

    /// The exclude presets not already in the list.
    pub(crate) fn offered_presets(&self) -> impl Iterator<Item = &'static str> {
        COMMON_EXCLUDE_PRESETS
            .iter()
            .copied()
            .filter(|preset| !self.config.exclude.iter().any(|p| p == preset))
    }

    /// `dialog`'s stops, in display order. A disabled button stays a stop, so the others keep
    /// their places while it is disabled.
    fn controls(&self, dialog: Dialog) -> Vec<Control> {
        use Control as C;
        match dialog {
            Dialog::About | Dialog::Shortcuts | Dialog::GitChangedFiles => vec![C::Close],
            Dialog::ConfirmDelete => vec![C::Trash, C::Cancel],
            Dialog::SwitchWorkspace => vec![C::Switch, C::Cancel],
            Dialog::DiscardEditChanges => vec![C::Save, C::Discard, C::Cancel],
            Dialog::GitCommit | Dialog::NewItem => vec![C::Field, C::Confirm, C::Cancel],
            Dialog::ExternalLink => [C::OpenFolder, C::OpenDocument]
                .into_iter()
                .chain((0..EDITORS.len()).map(C::OpenWith))
                .chain([C::Always, C::Cancel])
                .collect(),
            Dialog::ExcludePatterns => self
                .config
                .exclude
                .iter()
                .cloned()
                .map(C::RemovePattern)
                .chain(self.offered_presets().map(C::Preset))
                .chain([C::Field, C::Add, C::Close])
                .collect(),
        }
    }

    /// Where a dialog starts: its text field, else a choice a reflex Enter can't regret.
    /// `SwitchWorkspace` starts on Switch so Enter, Enter completes the activation that opened
    /// it (STORY-069 D7); the dirty-edit guard still runs first.
    fn default_control(&self, dialog: Dialog) -> usize {
        let wanted = match dialog {
            Dialog::About | Dialog::Shortcuts | Dialog::GitChangedFiles => Control::Close,
            Dialog::ConfirmDelete | Dialog::DiscardEditChanges | Dialog::ExternalLink => {
                Control::Cancel
            }
            Dialog::SwitchWorkspace => Control::Switch,
            Dialog::ExcludePatterns | Dialog::GitCommit | Dialog::NewItem => Control::Field,
        };
        self.controls(dialog)
            .iter()
            .position(|control| *control == wanted)
            .unwrap_or_default()
    }

    /// The stop the keyboard is on.
    pub(crate) fn dialog_control(&self) -> Option<Control> {
        let mut controls = self.controls(self.active_dialog()?);
        // The list can shrink under the highlight (a removed pattern).
        let index = self
            .menus
            .dialog_highlight
            .min(controls.len().checked_sub(1)?);
        Some(controls.swap_remove(index))
    }

    pub(crate) fn dialog_ring(&self, control: &Control) -> bool {
        self.dialog_control().as_ref() == Some(control)
    }

    /// What activating `control` sends; `None` for the text field and disabled buttons.
    fn control_message(&self, dialog: Dialog, control: Control) -> Option<Message> {
        Some(match control {
            Control::Field => return None,
            Control::Close => Message::DismissDialog,
            Control::Cancel => match dialog {
                Dialog::ConfirmDelete => Message::CancelDelete,
                Dialog::SwitchWorkspace => Message::CancelSwitchWorkspace,
                Dialog::DiscardEditChanges => Message::CancelDiscardEdit,
                Dialog::ExternalLink => Message::CancelExternalLink,
                Dialog::NewItem => Message::NewItemCancel,
                _ => Message::DismissDialog,
            },
            Control::Trash => Message::ConfirmDelete,
            Control::Switch => Message::ConfirmSwitchWorkspace,
            Control::Save => {
                return (!matches!(self.save_status, Some(SaveStatus::Saving)))
                    .then_some(Message::SaveEdit);
            }
            Control::Discard => Message::ConfirmDiscardEdit,
            Control::OpenFolder => Message::ExternalLinkOpenFolder,
            Control::OpenDocument => Message::ExternalLinkOpenDocument,
            Control::OpenWith(index) => Message::ExternalLinkOpenWith(EDITORS.get(index)?.clone()),
            Control::Always => Message::ExternalLinkAlways(!self.nav.external_always),
            Control::RemovePattern(pattern) => Message::RemoveExcludePattern(pattern),
            Control::Preset(preset) => Message::AddExcludePreset(preset.to_owned()),
            Control::Add => {
                return (!self.menus.exclude_input.trim().is_empty())
                    .then_some(Message::AddExcludePattern);
            }
            Control::Confirm if dialog == Dialog::GitCommit => {
                return self
                    .commit_blocker()
                    .is_none()
                    .then_some(Message::CommitGit);
            }
            Control::Confirm => {
                let draft = self.nav.draft.as_ref();
                return draft
                    .is_some_and(|draft| create::validate_item(draft).is_ok())
                    .then_some(Message::NewItemSubmit);
            }
        })
    }

    /// Moves real focus to match the highlight: into the text field, or off everything, so
    /// nothing behind the dialog can be typed into.
    pub(super) fn sync_dialog_focus(&self) -> Task<Message> {
        let field = match self.active_dialog() {
            Some(Dialog::ExcludePatterns) => EXCLUDE_INPUT,
            Some(Dialog::GitCommit) => GIT_COMMIT_INPUT,
            Some(Dialog::NewItem) => NEW_ITEM_INPUT,
            _ => return operate(unfocus()),
        };
        match self.dialog_control() {
            Some(Control::Field) => operation::focus(field),
            Some(Control::RemovePattern(pattern)) => {
                // Keep the highlighted row of the scrolling list in view.
                let last = self.config.exclude.len().saturating_sub(1).max(1);
                let row = self.config.exclude.iter().position(|p| *p == pattern);
                let y = row.unwrap_or_default() as f32 / last as f32;
                Task::batch([
                    operate(unfocus()),
                    operation::snap_to(EXCLUDE_LIST, RelativeOffset { x: 0.0, y }),
                ])
            }
            _ => operate(unfocus()),
        }
    }

    /// Shows `dialog` on its default stop, remembering whether the folder search had focus so
    /// closing can return it.
    #[must_use = "the task takes focus away from what the dialog covers"]
    pub(crate) fn open_dialog(&mut self, dialog: Dialog) -> Task<Message> {
        self.dialog_restores_search = self.search_focused;
        self.menus.dialog = Some(dialog);
        self.menus.dialog_highlight = self.default_control(dialog);
        self.sync_dialog_focus()
    }

    /// Enter: presses the highlighted button.
    pub(crate) fn dialog_default_action(&mut self) -> Task<Message> {
        let message = self
            .active_dialog()
            .zip(self.dialog_control())
            .and_then(|(dialog, control)| self.control_message(dialog, control));
        match message {
            Some(message) => self.update(message),
            None => Task::none(),
        }
    }

    /// Tab/Shift+Tab: the next or previous stop, wrapping.
    pub(crate) fn dialog_focus_move(&mut self, direction: i32) -> Task<Message> {
        let Some(dialog) = self.active_dialog() else {
            return Task::none();
        };
        let count = self.controls(dialog).len() as i32;
        let current = (self.menus.dialog_highlight as i32).min(count - 1);
        self.menus.dialog_highlight = (current + direction).rem_euclid(count) as usize;
        self.sync_dialog_focus()
    }

    /// Up/Down: scroll a read-only list, else move between stops.
    pub(crate) fn dialog_vertical(&mut self, direction: i32) -> Task<Message> {
        match self.active_dialog() {
            Some(Dialog::Shortcuts | Dialog::GitChangedFiles) => {
                scroll_dialog(direction as f32 * LINE)
            }
            _ => self.dialog_focus_move(direction),
        }
    }

    pub(crate) fn dialog_page(&mut self, direction: i32) -> Task<Message> {
        match self.active_dialog() {
            Some(Dialog::Shortcuts | Dialog::GitChangedFiles) => {
                scroll_dialog(direction as f32 * PAGE)
            }
            _ => Task::none(),
        }
    }

    /// Hides the dialog and hands focus back to the surface it covered.
    pub(crate) fn close_dialog(&mut self) -> Task<Message> {
        // Still editing means Save/Discard was not chosen: go back to the edited document.
        if self.menus.dialog == Some(Dialog::DiscardEditChanges) && self.editing {
            self.nav.cursor = self.current_document().map(|doc| doc.path.clone());
            self.nav.invalidate_pending();
        }
        self.menus.dialog = None;
        // Dismissing by Escape leaves nothing pending for the next dialog to act on.
        self.nav.pending_external = None;
        self.nav.pending_discard = None;
        self.nav.edit_after_load = false;
        self.menus.exclude_input.clear();
        if std::mem::take(&mut self.dialog_restores_search) {
            operation::focus(SEARCH_INPUT)
        } else if self.editing {
            operation::focus(crate::app::DOCUMENT_EDITOR)
        } else if self.find.visible {
            operation::focus(FIND_INPUT)
        } else {
            Task::none()
        }
    }
}

fn scroll_dialog(y: f32) -> Task<Message> {
    operation::scroll_by(DIALOG_SCROLL, AbsoluteOffset { x: 0.0, y })
}

#[cfg(test)]
mod tests {
    use crate::app::{Dialog, Message, Mode, State};
    use iced::keyboard::{Key, Modifiers, key::Named};

    fn press(state: &mut State, key: Named, captured: bool) {
        let _ = state.update(Message::KeyPressed(
            Key::Named(key),
            Modifiers::empty(),
            captured,
        ));
    }

    fn external_link() -> State {
        let mut state = State::blank();
        state.nav.pending_external = Some("/elsewhere/o.md".into());
        let _ = state.open_dialog(Dialog::ExternalLink);
        state
    }

    fn excluding(patterns: &[&str]) -> State {
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: "/notes".into(),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        state.config.exclude = patterns.iter().map(ToString::to_string).collect();
        let _ = state.update(Message::OpenExcludeDialog);
        state
    }

    #[test]
    fn a_reflex_enter_on_the_external_link_dialog_cancels() {
        let mut state = external_link();
        press(&mut state, Named::Enter, false);
        assert!(state.menus.dialog.is_none() && state.nav.pending_external.is_none());
    }

    #[test]
    fn tab_reaches_the_always_checkbox_and_enter_toggles_it() {
        let mut state = external_link();
        // Cancel is last; the checkbox sits just before it.
        let _ = state.update(Message::KeyPressed(
            Key::Named(Named::Tab),
            Modifiers::SHIFT,
            false,
        ));
        press(&mut state, Named::Enter, false);
        assert!(state.nav.external_always);
        assert_eq!(state.menus.dialog, Some(Dialog::ExternalLink));
    }

    #[test]
    fn tab_reaches_a_pattern_remove_button_and_enter_removes_it() {
        let mut state = excluding(&["a", "b"]);
        // Past Add and Close, round to the top of the list.
        for _ in 0..3 {
            press(&mut state, Named::Tab, false);
        }
        press(&mut state, Named::Enter, false);
        assert_eq!(state.config.exclude, ["b"]);
    }

    #[test]
    fn enter_taken_by_a_text_field_does_not_also_press_a_button() {
        let mut state = excluding(&["a"]);
        for _ in 0..3 {
            press(&mut state, Named::Tab, false);
        }
        press(&mut state, Named::Enter, true);
        assert_eq!(state.config.exclude, ["a"]);
    }

    #[test]
    fn the_narrow_window_new_item_dialog_owns_the_keyboard() {
        let dir = crate::testutil::scratch_dir("dialog-new-item");
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        state.viewport.width = 500.0;
        let _ = state.update(Message::NewMarkdownFile(dir.to_path_buf()));
        assert!(!state.draft_inline(), "precondition: named in a dialog");

        // Field, Create, Cancel: Shift+Tab from the field lands on Cancel.
        let _ = state.update(Message::KeyPressed(
            Key::Named(Named::Tab),
            Modifiers::SHIFT,
            false,
        ));
        press(&mut state, Named::Enter, false);
        assert!(state.nav.draft.is_none());
        assert!(!dir.join("Untitled.md").exists());
    }

    #[test]
    fn the_new_item_dialog_starts_on_its_field_whatever_the_last_dialog_left() {
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: "/notes".into(),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        state.viewport.width = 500.0;
        state.menus.dialog_highlight = 2;
        let _ = state.update(Message::NewMarkdownFile("/notes".into()));
        assert_eq!(state.dialog_control(), Some(crate::app::Control::Field));
    }
}
