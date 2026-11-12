// SPDX-License-Identifier: GPL-3.0-or-later
//! The single decision point for user actions and timer messages: routes each
//! `Message` to the handler for its area.

use crate::app::{Message, State};
use iced::Task;

mod files;
mod find;
mod gutters;
mod keyboard;
mod layout;
mod menu;
mod navigation;

impl State {
    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MenuAction(..) => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::ToggleMenu(..) => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::ActivateMenu(..) => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::OpenRecentMenu => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::CloseRecentMenu => self.update_menu(message),
            #[cfg(not(target_os = "macos"))]
            Message::DismissMenu => self.update_menu(message),
            Message::DismissDialog => self.update_menu(message),
            #[cfg(target_os = "macos")]
            Message::NativeMenuTick => self.update_menu(message),
            #[cfg(target_os = "macos")]
            Message::OpenRequested(..) => self.update_menu(message),
            Message::OpenRecent(..) => self.update_files(message),
            Message::OpenFileClicked => self.update_files(message),
            Message::OpenFolderClicked => self.update_files(message),
            Message::FileOpened(..) => self.update_files(message),
            Message::FolderOpened(..) => self.update_files(message),
            Message::FolderPoll => self.update_files(message),
            Message::FolderScanned(..) => self.update_files(message),
            Message::FileSelected(..) => self.update_files(message),
            Message::DocumentLoaded(..) => self.update_files(message),
            Message::DocumentReloaded(..) => self.update_files(message),
            Message::NavCommit(..) => self.update_navigation(message),
            Message::ToggleFolder(..) => self.update_navigation(message),
            Message::SearchChanged(..) => self.update_navigation(message),
            Message::FindChanged(..) => self.update_find(message),
            Message::FindNext => self.update_find(message),
            Message::FindPrevious => self.update_find(message),
            Message::CloseFind => self.update_find(message),
            Message::FindLocated(..) => self.update_find(message),
            Message::JumpToHeading(..) => self.update_find(message),
            Message::HeadingLocated(..) => self.update_find(message),
            Message::LinkClicked(..) => self.update_files(message),
            Message::ReloadPoll => self.update_files(message),
            Message::KeyPressed(..) => self.update_keyboard(message),
            Message::TogglePanel(..) => self.update_gutters(message),
            Message::SelectRightTab(..) => self.update_gutters(message),
            Message::OpenWith(..) => self.update_files(message),
            Message::DismissError => self.update_files(message),
            Message::CopySource => self.update_files(message),
            Message::ResizeDragStart(..) => self.update_gutters(message),
            Message::SidebarDragged(..) => self.update_gutters(message),
            Message::SidebarDragEnd => self.update_gutters(message),
            Message::ResizeZoneEntered(..) => self.update_gutters(message),
            Message::ResizeZoneExited(..) => self.update_gutters(message),
            Message::ResizeFadeTick => self.update_gutters(message),
            Message::WindowResized(..) => self.update_layout(message),
        }
    }
}
