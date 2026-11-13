// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::{Dialog, Message, State, chrome_size};
use crate::layout::spacing;
use crate::ui::theme;
use iced::Element;
use iced::widget::{button, column, container, svg, text};

impl State {
    pub(crate) fn dialog_view(&self, dialog: Dialog) -> Element<'_, Message> {
        let appearance = self.appearance;
        let (title, lines): (&str, Vec<String>) = match dialog {
            Dialog::About => (
                "About Markdown Preview",
                vec![
                    format!("Version {}", env!("CARGO_PKG_VERSION")),
                    "A desktop viewer for Markdown files and folders.".to_string(),
                ],
            ),
            Dialog::Shortcuts => (
                "Keyboard Shortcuts",
                vec![
                    "Ctrl/⌘O  Open file".to_string(),
                    "Ctrl/⌘Shift+O  Open folder".to_string(),
                    "Ctrl/⌘W  Close current".to_string(),
                    "Ctrl/⌘F  Find in document".to_string(),
                    "Ctrl/⌘G  Next match".to_string(),
                    "Ctrl/⌘Shift+G  Previous match".to_string(),
                    "Ctrl/⌘Shift+F  Search files".to_string(),
                    "Ctrl/⌘A  Select all preview text".to_string(),
                    "Ctrl/⌘C  Copy selected text".to_string(),
                    "Ctrl/⌘E  Find selected text".to_string(),
                    "Shift+click  Extend the selection".to_string(),
                    "Ctrl+Page Up/Down  Switch right panel".to_string(),
                    "Arrow keys  Navigate files and folders".to_string(),
                    "Alt+←/→, ⌘[ ⌘], mouse Back/Forward  History".to_string(),
                    "Ctrl/⌘Q  Quit".to_string(),
                ],
            ),
        };
        let mut content = column![].spacing(spacing::units(1.5));
        if matches!(dialog, Dialog::About) {
            content = content.push(
                svg(svg::Handle::from_memory(
                    include_bytes!("../../../assets/brand/markdown-preview-icon.svg").as_slice(),
                ))
                .width(72)
                .height(72),
            );
        }
        content = content.push(text(title).size(chrome_size(19.0)));
        for line in lines {
            content = content.push(text(line).size(chrome_size(13.0)));
        }
        content = content.push(button("Close").on_press(Message::DismissDialog));
        container(content)
            .width(iced::Length::Fixed(390.0))
            .padding(spacing::units(3.0))
            .style(move |_| theme::dialog_panel(appearance))
            .into()
    }
}
