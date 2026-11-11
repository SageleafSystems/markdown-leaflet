// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::{FOLDER_POLL_INTERVAL, Message, Mode, RELOAD_POLL_INTERVAL, State};
use crate::gutter;

impl State {
    /// Polls for on-disk changes to whichever document is currently shown,
    /// so edits made in another editor show up without reopening the file.
    /// Only active while a document is actually open, so the app is fully
    /// idle on the welcome screen and folder-listing-without-selection.
    pub(crate) fn subscription(&self) -> iced::Subscription<Message> {
        let has_open_document = self.current_document().is_some();

        let reload_poll = if has_open_document {
            iced::time::every(RELOAD_POLL_INTERVAL).map(|_| Message::ReloadPoll)
        } else {
            iced::Subscription::none()
        };

        let folder_poll = if matches!(self.mode, Mode::Folder { .. }) {
            iced::time::every(FOLDER_POLL_INTERVAL).map(|_| Message::FolderPoll)
        } else {
            iced::Subscription::none()
        };

        let keyboard = iced::event::listen_with(|event, status, _window| match event {
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                Some(Message::KeyPressed(
                    key,
                    modifiers,
                    status == iced::event::Status::Captured,
                ))
            }
            _ => None,
        });

        // Only live while a drag is in progress. Global move and release
        // events keep tracking after the cursor leaves the divider target.
        let sidebar_drag = if self.gutters.drag.is_some() {
            iced::event::listen_with(|event, _status, _window| match event {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                    Some(Message::SidebarDragged(position.x))
                }
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                    iced::mouse::Button::Left,
                )) => Some(Message::SidebarDragEnd),
                _ => None,
            })
        } else {
            iced::Subscription::none()
        };

        let resize_fade = if self.gutters.is_animating() {
            iced::time::every(gutter::FADE_FRAME).map(|_| Message::ResizeFadeTick)
        } else {
            iced::Subscription::none()
        };

        let window_resize =
            iced::window::resize_events().map(|(_id, size)| Message::WindowResized(size));

        let subscriptions = [
            window_resize,
            reload_poll,
            folder_poll,
            keyboard,
            sidebar_drag,
            resize_fade,
        ];
        #[cfg(target_os = "macos")]
        return iced::Subscription::batch([
            iced::Subscription::batch(subscriptions),
            iced::time::every(std::time::Duration::from_millis(100))
                .map(|_| Message::NativeMenuTick),
        ]);
        #[cfg(not(target_os = "macos"))]
        iced::Subscription::batch(subscriptions)
    }
}
