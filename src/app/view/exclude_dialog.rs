// SPDX-License-Identifier: GPL-3.0-or-later
//! The excluded file/folder patterns dialog (issue #125).

use crate::app::Control;
use crate::app::{EXCLUDE_INPUT, EXCLUDE_LIST, Message, State, chrome_size};
use crate::layout::spacing;
use crate::ui::icons::{self, svg_icon};
use crate::ui::theme;
use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Element, Fill};

impl State {
    pub(crate) fn exclude_patterns_dialog(&self) -> Element<'_, Message> {
        let appearance = self.appearance;
        let colors = theme::colors(appearance);
        let mut list = column![].spacing(spacing::units(0.5));
        if self.config.exclude.is_empty() {
            list = list.push(
                text("Nothing excluded — every file and folder is scanned.")
                    .size(chrome_size(12.0))
                    .color(colors.text_muted),
            );
        } else {
            for pattern in &self.config.exclude {
                list = list.push(
                    row![
                        text(pattern).size(chrome_size(13.0)).width(Fill),
                        button(svg_icon(icons::CLOSE, colors.text_muted, 12.0))
                            .padding(spacing::HALF)
                            .style(theme::with_focus_ring(
                                theme::search_clear_button(appearance),
                                appearance,
                                self.dialog_ring(&Control::RemovePattern(pattern.clone())),
                            ))
                            .on_press(Message::RemoveExcludePattern(pattern.clone())),
                    ]
                    .spacing(spacing::GAP)
                    .align_y(iced::Alignment::Center),
                );
            }
            // Room for the scrollbar, so it doesn't sit on top of the remove button.
            list = list.padding(iced::Padding::default().right(spacing::list::SCROLL_GUTTER));
        }
        let add_button = button(text("Add").size(chrome_size(13.0)))
            .padding([spacing::units(0.75), spacing::units(1.5)])
            .style(theme::with_focus_ring(
                theme::dialog_button_secondary(appearance),
                appearance,
                self.dialog_ring(&Control::Add),
            ))
            .on_press_maybe(
                (!self.menus.exclude_input.trim().is_empty()).then_some(Message::AddExcludePattern),
            );
        let mut chips = row![].spacing(spacing::GAP_TIGHT);
        for preset in self.offered_presets() {
            chips = chips.push(
                button(text(preset).size(chrome_size(12.0)))
                    .padding([spacing::HALF, spacing::units(0.75)])
                    .style(theme::with_focus_ring(
                        theme::dialog_button_secondary(appearance),
                        appearance,
                        self.dialog_ring(&Control::Preset(preset)),
                    ))
                    .on_press(Message::AddExcludePreset(preset.to_string())),
            );
        }
        let chips = chips.wrap();
        let content =
            column![
            text("Excluded Files and Folders").size(chrome_size(19.0)),
            text(
                "Files and folders matching these names are hidden from the sidebar and search. \
                 Remove any you don't need, or add your own below."
            )
            .size(chrome_size(12.0))
            .color(colors.text_muted),
            container(scrollable(list)
                    .id(EXCLUDE_LIST)
                    .height(iced::Length::Fixed(180.0)))
                .width(Fill)
                .padding(spacing::units(1.0))
                .style(move |_| theme::dialog_well(appearance)),
            chips,
            row![
                text_input("Folder or file name…", &self.menus.exclude_input)
                    .id(EXCLUDE_INPUT)
                    .on_input(Message::ExcludeInputChanged)
                    .on_submit(Message::AddExcludePattern)
                    .size(chrome_size(13.0))
                    .width(Fill),
                add_button,
            ]
            .spacing(spacing::GAP),
            button(text("Close").size(chrome_size(13.0)))
                .padding([spacing::units(0.75), spacing::units(2.0)])
                .style(theme::with_focus_ring(
                    theme::dialog_button_primary(appearance),
                    appearance,
                    self.dialog_ring(&Control::Close),
                ))
                .on_press(Message::DismissDialog),
        ]
            .spacing(spacing::units(1.5));
        container(content)
            .width(iced::Length::Fixed(420.0))
            .padding(spacing::units(3.0))
            .style(move |_| theme::dialog_panel(appearance))
            .into()
    }
}
