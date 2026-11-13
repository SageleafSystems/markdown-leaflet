// SPDX-License-Identifier: GPL-3.0-or-later
//! Right-click menus: what each target offers, and dispatching a choice.
//!
//! A new menu is a `ContextTarget` variant plus a builder below; views open
//! it by wrapping an element in `ui::context_area::ContextArea`.

use crate::app::{ContextEntry, ContextMenu, ContextTarget, Message, State};
use crate::ui::icons;
use iced::Task;
use iced::widget::markdown;
use std::path::PathBuf;

impl State {
    pub(crate) fn update_context_menu(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ContextLinkPressed(uri) => {
                self.menus.context_link = Some(uri);
                Task::none()
            }
            Message::ContextImagePressed(path) => {
                self.menus.context_image = Some(path);
                Task::none()
            }
            Message::OpenContextMenu(target, position) => {
                let link = self.menus.context_link.take();
                let image = self.menus.context_image.take();
                let entries = match (target, image) {
                    (ContextTarget::Preview, Some(path)) => image_entries(path),
                    (ContextTarget::Preview, None) => preview_entries(
                        link,
                        self.selected_text().is_some(),
                        !self.leaves.is_empty(),
                    ),
                };
                self.menus.context = Some(ContextMenu { position, entries });
                Task::none()
            }
            Message::ContextMenuPick(index) => {
                let chosen = self.menus.context.take().and_then(|menu| {
                    match menu.entries.into_iter().nth(index)? {
                        ContextEntry::Item { message, .. } => message,
                        ContextEntry::Divider => None,
                    }
                });
                match chosen {
                    Some(message) => self.update(message),
                    None => Task::none(),
                }
            }
            Message::ContextMenuInert => Task::none(),
            Message::DismissContextMenu => {
                self.menus.context = None;
                self.menus.context_link = None;
                self.menus.context_image = None;
                Task::none()
            }
            _ => unreachable!("context menu messages are routed by State::update"),
        }
    }
}

fn item(
    label: &'static str,
    icon: &'static str,
    shortcut: Option<&'static str>,
    message: Option<Message>,
) -> ContextEntry {
    ContextEntry::Item {
        label,
        icon: Some(icon),
        shortcut,
        message,
    }
}

/// The menu for a right-clicked image.
fn image_entries(path: PathBuf) -> Vec<ContextEntry> {
    vec![
        item(
            "Open Image",
            icons::IMAGE,
            None,
            Some(Message::OpenImage(path.clone())),
        ),
        item(
            "Copy Image Path",
            icons::COPY,
            None,
            Some(Message::CopyImagePath(path)),
        ),
        ContextEntry::Divider,
        item(
            "Copy Markdown Source",
            icons::CODE,
            None,
            Some(Message::CopySource),
        ),
    ]
}

/// The preview's menu. Selection items are disabled without a selection;
/// link items appear only when a link was right-clicked.
fn preview_entries(
    link: Option<markdown::Uri>,
    has_selection: bool,
    has_text: bool,
) -> Vec<ContextEntry> {
    let mut entries = vec![
        item(
            "Copy",
            icons::COPY,
            Some("Ctrl/⌘C"),
            has_selection.then_some(Message::CopySelection),
        ),
        item(
            "Select All",
            icons::SELECT_ALL,
            Some("Ctrl/⌘A"),
            has_text.then_some(Message::SelectAll),
        ),
        item(
            "Find Selection",
            icons::SEARCH,
            Some("Ctrl/⌘E"),
            has_selection.then_some(Message::FindSelection),
        ),
    ];
    if let Some(link) = link {
        entries.extend([
            ContextEntry::Divider,
            item(
                "Open Link",
                icons::EXTERNAL,
                None,
                Some(Message::LinkClicked(link.clone())),
            ),
            item(
                "Copy Link Address",
                icons::LINK,
                None,
                Some(Message::CopyLink(link)),
            ),
        ]);
    }
    entries.extend([
        ContextEntry::Divider,
        item(
            "Copy Markdown Source",
            icons::CODE,
            None,
            Some(Message::CopySource),
        ),
    ]);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(entries: &[ContextEntry]) -> Vec<(&str, bool)> {
        entries
            .iter()
            .map(|entry| match entry {
                ContextEntry::Item { label, message, .. } => (*label, message.is_some()),
                ContextEntry::Divider => ("—", false),
            })
            .collect()
    }

    #[test]
    fn image_menu_opens_and_copies_the_path() {
        let entries = image_entries(PathBuf::from("/tmp/a.png"));
        assert_eq!(
            labels(&entries),
            vec![
                ("Open Image", true),
                ("Copy Image Path", true),
                ("—", false),
                ("Copy Markdown Source", true),
            ]
        );
    }

    #[test]
    fn preview_menu_disables_selection_items_without_a_selection() {
        assert_eq!(
            labels(&preview_entries(None, false, true)),
            vec![
                ("Copy", false),
                ("Select All", true),
                ("Find Selection", false),
                ("—", false),
                ("Copy Markdown Source", true),
            ]
        );
    }

    #[test]
    fn preview_menu_adds_link_items_for_a_link() {
        let entries = preview_entries(Some("https://example.com".into()), true, true);
        assert_eq!(
            labels(&entries)[..6],
            [
                ("Copy", true),
                ("Select All", true),
                ("Find Selection", true),
                ("—", false),
                ("Open Link", true),
                ("Copy Link Address", true),
            ]
        );
    }

    #[test]
    fn picking_an_entry_closes_the_menu_and_runs_it() {
        let mut state = State::blank();
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        assert!(state.menus.context.is_some());
        let _ = state.update(Message::ContextMenuPick(0));
        assert!(state.menus.context.is_none());
    }

    #[test]
    fn pressing_the_menu_panel_keeps_it_open() {
        let mut state = State::blank();
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        let _ = state.update(Message::ContextMenuInert);
        assert!(state.menus.context.is_some());
    }

    #[test]
    fn a_right_clicked_image_opens_the_image_menu_once() {
        let mut state = State::blank();
        let _ = state.update(Message::ContextImagePressed(PathBuf::from("/tmp/a.png")));
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        assert!(state.menus.context_image.is_none());
        let menu = state.menus.context.as_ref().unwrap();
        assert_eq!(labels(&menu.entries)[0], ("Open Image", true));
    }

    #[test]
    fn a_right_clicked_link_is_used_once() {
        let mut state = State::blank();
        let _ = state.update(Message::ContextLinkPressed("https://example.com".into()));
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        assert!(state.menus.context_link.is_none());
        let menu = state.menus.context.as_ref().unwrap();
        assert!(menu.entries.iter().any(|entry| matches!(
            entry,
            ContextEntry::Item {
                label: "Open Link",
                ..
            }
        )));
    }
}
