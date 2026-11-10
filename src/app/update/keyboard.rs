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
                let primary = modifiers.control() || modifiers.command();
                match key.as_ref() {
                    iced::keyboard::Key::Character("q" | "Q") if primary => iced::exit(),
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
                        self.gutters.sidebar_visible = true;
                        self.gutters.active = GutterSide::Left;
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
