// SPDX-License-Identifier: GPL-3.0-or-later
//! Keyboard shortcuts.

use crate::actions::MenuAction;
use crate::app::{FIND_INPUT, Message, Mode, SEARCH_INPUT, State};
use crate::gutter::{GutterSide, RightTab};
use crate::platform::dialogs::{pick_file, pick_folder};
use iced::Task;

impl State {
    pub(crate) fn update_keyboard(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::KeyPressed(key, modifiers, captured) => {
                if self.menus.context.is_some()
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    return self.update(Message::DismissContextMenu);
                }
                #[cfg(not(target_os = "macos"))]
                if self.menus.active.is_some()
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    self.menus.active = None;
                    self.menus.recent_open = false;
                    return Task::none();
                }
                if self.menus.dialog.is_some()
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    self.menus.dialog = None;
                    return Task::none();
                }
                if self.find.visible
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    return self.update(Message::CloseFind);
                }
                if self.selection.is_some()
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    return self.update(Message::SelectionCleared);
                }
                let primary = modifiers.control() || modifiers.command();
                match key.as_ref() {
                    iced::keyboard::Key::Character("q" | "Q") if primary => iced::exit(),
                    iced::keyboard::Key::Character("c" | "C")
                        if primary && !captured && self.selected_text().is_some() =>
                    {
                        self.update(Message::CopySelection)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::Insert)
                        if modifiers.control() && !captured && self.selected_text().is_some() =>
                    {
                        self.update(Message::CopySelection)
                    }
                    iced::keyboard::Key::Character("a" | "A")
                        if primary && !captured && !self.leaves.is_empty() =>
                    {
                        self.update(Message::SelectAll)
                    }
                    iced::keyboard::Key::Character("e" | "E")
                        if primary && !captured && self.selected_text().is_some() =>
                    {
                        self.update(Message::FindSelection)
                    }
                    iced::keyboard::Key::Character("w" | "W") if primary => {
                        self.update(Message::MenuAction(MenuAction::CloseCurrent))
                    }
                    iced::keyboard::Key::Character("o" | "O") if primary && modifiers.shift() => {
                        Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
                    }
                    iced::keyboard::Key::Character("o" | "O") if primary => {
                        Task::perform(pick_file(), Message::FileOpened)
                    }
                    iced::keyboard::Key::Character("f" | "F")
                        if primary
                            && modifiers.shift()
                            && matches!(self.mode, Mode::Folder { .. }) =>
                    {
                        self.gutters.reveal(GutterSide::Left);
                        iced::widget::operation::focus(SEARCH_INPUT)
                    }
                    iced::keyboard::Key::Character("f" | "F")
                        if primary && self.current_document().is_some() =>
                    {
                        self.find.visible = true;
                        iced::widget::operation::focus(FIND_INPUT)
                    }
                    iced::keyboard::Key::Character("g" | "G") if primary && modifiers.shift() => {
                        self.update(Message::FindPrevious)
                    }
                    iced::keyboard::Key::Character("g" | "G") if primary => {
                        self.update(Message::FindNext)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowLeft)
                        if !captured && modifiers.alt() =>
                    {
                        self.update(Message::HistoryBack)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowRight)
                        if !captured && modifiers.alt() =>
                    {
                        self.update(Message::HistoryForward)
                    }
                    iced::keyboard::Key::Character("[") if modifiers.command() && !captured => {
                        self.update(Message::HistoryBack)
                    }
                    iced::keyboard::Key::Character("]") if modifiers.command() && !captured => {
                        self.update(Message::HistoryForward)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowDown)
                        if !captured && !primary =>
                    {
                        self.move_nav_selection(1)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowUp)
                        if !captured && !primary =>
                    {
                        self.move_nav_selection(-1)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowRight)
                        if !captured && !primary =>
                    {
                        self.navigate_folder(true)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowLeft)
                        if !captured && !primary =>
                    {
                        self.navigate_folder(false)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab)
                        if !captured && !primary =>
                    {
                        self.toggle_nav_folder()
                    }
                    iced::keyboard::Key::Named(
                        iced::keyboard::key::Named::PageUp | iced::keyboard::key::Named::PageDown,
                    ) if modifiers.control() && matches!(self.mode, Mode::Folder { .. }) => {
                        let next = match self.gutters.right_tab {
                            RightTab::Outline => RightTab::Details,
                            RightTab::Details => RightTab::Outline,
                        };
                        self.update(Message::SelectRightTab(next))
                    }
                    _ => Task::none(),
                }
            }
            _ => unreachable!("keyboard messages are routed by State::update"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::{ContextTarget, Message, State};
    use crate::domain::selection::BlockId;
    use iced::keyboard::{Key, Modifiers, key::Named};

    fn with_text() -> State {
        let mut state = State::blank();
        state.leaves = vec![
            (BlockId { item: 0, leaf: 0 }, "Title".into()),
            (BlockId { item: 1, leaf: 0 }, "Body text".into()),
        ];
        state
    }

    fn press(state: &mut State, key: Key, modifiers: Modifiers, captured: bool) {
        let _ = state.update(Message::KeyPressed(key, modifiers, captured));
    }

    fn browsing() -> State {
        let mut state = State::blank();
        state.mode = crate::app::Mode::Folder {
            root: "/notes".into(),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        state.nav.history.visit("/notes/a.md".into());
        state.nav.history.visit("/notes/b.md".into());
        state
    }

    #[test]
    fn alt_arrows_step_through_history() {
        let mut state = browsing();
        press(
            &mut state,
            Key::Named(Named::ArrowRight),
            Modifiers::ALT,
            false,
        );
        assert_eq!(state.nav.history_target, None, "nothing ahead yet");
        press(
            &mut state,
            Key::Named(Named::ArrowLeft),
            Modifiers::ALT,
            false,
        );
        assert_eq!(state.nav.history_target, Some(0));
        assert_eq!(state.nav.cursor.as_deref(), Some("/notes/a.md".as_ref()));
    }

    #[test]
    fn alt_arrows_leave_a_focused_text_box_alone() {
        let mut state = browsing();
        press(
            &mut state,
            Key::Named(Named::ArrowLeft),
            Modifiers::ALT,
            true,
        );
        assert_eq!(state.nav.history_target, None);
    }

    #[test]
    fn ctrl_a_selects_the_whole_preview() {
        let mut state = with_text();
        press(
            &mut state,
            Key::Character("a".into()),
            Modifiers::CTRL,
            false,
        );
        assert_eq!(state.selected_text().as_deref(), Some("Title\nBody text"));
    }

    #[test]
    fn shortcuts_leave_a_focused_text_box_alone() {
        let mut state = with_text();
        press(
            &mut state,
            Key::Character("a".into()),
            Modifiers::CTRL,
            true,
        );
        assert!(state.selection.is_none());
    }

    #[test]
    fn escape_closes_the_context_menu_before_clearing_the_selection() {
        let mut state = with_text();
        let _ = state.update(Message::SelectAll);
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::empty(),
            false,
        );
        assert!(state.menus.context.is_none());
        assert!(state.selection.is_some());
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::empty(),
            false,
        );
        assert!(state.selection.is_none());
    }

    #[test]
    fn shift_click_extends_from_the_anchor_in_either_direction() {
        let mut state = with_text();
        let body = BlockId { item: 1, leaf: 0 };
        let _ = state.update(Message::SelectionStarted(body, 4));
        let _ = state.update(Message::SelectionEnded);
        let _ = state.update(Message::SelectionExtendedTo(body, 9));
        assert_eq!(state.selected_text().as_deref(), Some(" text"));
        let _ = state.update(Message::SelectionExtendedTo(
            BlockId { item: 0, leaf: 0 },
            2,
        ));
        assert_eq!(state.selected_text().as_deref(), Some("tle\nBody"));
    }
}
