// SPDX-License-Identifier: GPL-3.0-or-later
//! Rendering of the current state; no transitions live here.

use crate::app::{Message, Mode, State, chrome_size};
use crate::domain::folder::matching_files;
use crate::ui::icons::svg_icon;
use crate::ui::{icons, theme};
#[cfg(not(target_os = "macos"))]
use iced::Padding;
#[cfg(not(target_os = "macos"))]
use iced::widget::mouse_area;
use iced::widget::{Responsive, Space, Stack, button, center, column, container, row, text};
use iced::{Alignment, Element, Fill};

mod dialog;
mod document;
mod folder_panes;
mod gutters;
#[cfg(not(target_os = "macos"))]
mod menu;
mod panels;
mod toolbar;

pub(crate) use document::render_markdown;
pub(crate) use folder_panes::search_bar;
pub(crate) use gutters::gutter_card;
pub(crate) use panels::{inspector_panel, outline_sidebar};

impl State {
    pub(crate) fn view(&self) -> Element<'_, Message> {
        let toolbar = self.toolbar();

        let body: Element<'_, Message> = match &self.mode {
            Mode::Welcome => {
                let mut welcome = column![
                    svg_icon(icons::FILE, theme::colors(self.appearance).file_icon, 40.0),
                    text("Open a Markdown file or folder to get started.").size(chrome_size(18.0)),
                    row![
                        button(text("Open File…").size(chrome_size(13.0)))
                            .on_press(Message::OpenFileClicked),
                        button(text("Open Folder…").size(chrome_size(13.0)))
                            .on_press(Message::OpenFolderClicked),
                    ]
                    .spacing(12),
                    text("Ctrl/⌘O file · Ctrl/⌘Shift+O folder · Ctrl/⌘F find")
                        .size(chrome_size(11.0))
                        .color(theme::colors(self.appearance).text_muted),
                ]
                .spacing(16)
                .align_x(Alignment::Center);
                if !self.recents.is_empty() {
                    welcome = welcome.push(
                        text("RECENT")
                            .size(chrome_size(11.0))
                            .color(theme::colors(self.appearance).text_muted),
                    );
                    for item in &self.recents {
                        welcome = welcome.push(
                            button(
                                column![
                                    text(item.label()).size(chrome_size(14.0)),
                                    text(item.path.display().to_string())
                                        .size(chrome_size(11.0))
                                        .color(theme::colors(self.appearance).text_muted),
                                ]
                                .spacing(2),
                            )
                            .width(420)
                            .on_press(Message::OpenRecent(item.clone())),
                        );
                    }
                }
                center(welcome).into()
            }
            Mode::Folder {
                root,
                files,
                query,
                selected,
            } => Responsive::new(|size| {
                self.folder_panes(root, files, query, selected.as_ref(), size.width)
            })
            .into(),
        };

        let content: Element<'_, Message> = if let Some(error) = &self.error {
            let mut banner = row![text(error.message.clone()).width(Fill)]
                .spacing(8)
                .align_y(Alignment::Center);
            if let Some(retry) = &error.retry {
                banner = banner
                    .push(button(text("Retry").size(chrome_size(13.0))).on_press(retry.clone()));
            }
            banner = banner.push(
                button(text("Dismiss").size(chrome_size(13.0))).on_press(Message::DismissError),
            );
            column![
                container(banner)
                    .padding(8)
                    .style(move |_| theme::error_banner(self.appearance)),
                body,
            ]
            .into()
        } else {
            body
        };

        let status = match &self.mode {
            Mode::Welcome => String::from("Ready"),
            Mode::Folder {
                root,
                files,
                query,
                selected,
            } => {
                let count = if query.trim().is_empty() {
                    format!("{} files", files.len())
                } else {
                    format!(
                        "{} of {} files",
                        matching_files(root, files, query).len(),
                        files.len()
                    )
                };
                if let Some(doc) = selected {
                    format!("{count} · {} headings", doc.outline.len())
                } else {
                    count
                }
            }
        };
        let footer_label = |value| {
            text(value)
                .size(chrome_size(10.0))
                .color(theme::colors(self.appearance).text_muted)
        };
        let footer = container(column![
            container(Space::new().height(1).width(Fill))
                .style(move |_| theme::footer_divider(self.appearance)),
            row![
                footer_label(status).width(Fill),
                footer_label(format!("Markdown Preview · v{}", env!("CARGO_PKG_VERSION"))),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .padding([5, 16]),
        ])
        .width(Fill)
        .style(move |_| theme::footer_panel(self.appearance));
        #[cfg(not(target_os = "macos"))]
        let layout = column![self.menu_bar()];
        #[cfg(target_os = "macos")]
        let layout = column![];
        let layout = layout
            .push(toolbar)
            .push(container(content).height(Fill))
            .push(footer);
        let main = container(layout).style(move |_| container::Style {
            background: Some(iced::Background::Color(
                theme::colors(self.appearance).background,
            )),
            ..container::Style::default()
        });
        #[cfg(not(target_os = "macos"))]
        let main: Element<'_, Message> = if self.menus.active.is_some() {
            Stack::new()
                .push(main)
                .push(
                    container(
                        mouse_area(container(Space::new()).width(Fill).height(Fill))
                            .on_press(Message::DismissMenu),
                    )
                    .width(Fill)
                    .height(Fill)
                    .padding(Padding {
                        top: 34.0,
                        right: 0.0,
                        bottom: 0.0,
                        left: 0.0,
                    }),
                )
                .push(Responsive::new(|size| self.menu_popup(size.width)))
                .into()
        } else {
            main.into()
        };
        #[cfg(target_os = "macos")]
        let main: Element<'_, Message> = main.into();
        if let Some(dialog) = self.menus.dialog {
            Stack::new()
                .push(main)
                .push(center(self.dialog_view(dialog)).width(Fill).height(Fill))
                .into()
        } else {
            main
        }
    }
}
