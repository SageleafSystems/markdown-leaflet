// SPDX-License-Identifier: GPL-3.0-or-later
//! Toasts stacked over the bottom-right corner of the window (issue #43).

use crate::app::{Message, State, ToastTextField, chrome_size};
use crate::layout::spacing;
use crate::ui::icons::{self, svg_icon};
use crate::ui::theme;
use iced::widget::{button, column, container, mouse_area, row, text_editor};
use iced::{Alignment, Element, Fill, Length};

const TOAST_WIDTH: f32 = 400.0;

impl State {
    /// `None` while there is nothing to show, so callers can skip the layer entirely.
    pub(crate) fn notification_stack(&self) -> Option<Element<'_, Message>> {
        if self.notifications.is_empty() {
            return None;
        }
        let appearance = self.appearance;
        let colors = theme::colors(appearance);
        let mut stack = column![].spacing(spacing::units(1.0));
        for notification in &self.notifications {
            let id = notification.id;
            let icon_color = notification.color(&colors);

            // A `text_editor` standing in for plain text, so the title and detail can be
            // selected and copied like any other text in the app (issue #126); its `Action::Edit`
            // cases are refused in `update_notifications`, so it never actually becomes editable.
            let title = text_editor(&notification.title_text)
                .size(chrome_size(13.0))
                .font(iced::Font {
                    weight: iced::font::Weight::Bold,
                    ..iced::Font::DEFAULT
                })
                .padding(0)
                .style(theme::toast_text(appearance, colors.text))
                .on_action(move |action| {
                    Message::ToastTextAction(id, ToastTextField::Title, action)
                });

            let title_row = row![
                title,
                button(svg_icon(icons::CLOSE, colors.text_muted, 14.0))
                    .padding(spacing::HALF)
                    .style(theme::search_clear_button(appearance))
                    .on_press(Message::DismissNotification(id)),
            ]
            .spacing(spacing::GAP)
            .align_y(Alignment::Center);

            let mut content = column![title_row].spacing(spacing::HALF).width(Fill);
            if let Some(detail_text) = &notification.detail_text {
                let detail = text_editor(detail_text)
                    .size(chrome_size(12.0))
                    .padding(0)
                    .style(theme::toast_text(appearance, colors.text_muted))
                    .on_action(move |action| {
                        Message::ToastTextAction(id, ToastTextField::Detail, action)
                    });
                content = content.push(detail);
            }

            // The icon gets its own column, top-aligned beside the icon-free content column, so
            // nothing in the title or detail ever sits underneath it (issue #126).
            let header = row![svg_icon(notification.icon(), icon_color, 20.0), content]
                .spacing(spacing::GAP)
                .align_y(Alignment::Start);

            let mut card = column![container(header).padding(spacing::units(1.25))];
            if !notification.actions.is_empty() {
                // Its own recessed strip along the card's bottom edge, tidier than buttons
                // loose among the title/detail text (issue #126) — each button gets a visible
                // "well" fill of its own (`toast_action_button`) so it reads as a button at rest,
                // not just on hover.
                let mut buttons = row![].spacing(spacing::GAP);
                for (label, action) in &notification.actions {
                    buttons = buttons.push(
                        button(iced::widget::text(*label).size(chrome_size(13.0)).font(
                            iced::Font {
                                weight: iced::font::Weight::Bold,
                                ..iced::Font::DEFAULT
                            },
                        ))
                        .padding([spacing::units(0.4), spacing::units(1.0)])
                        .style(theme::toast_action_button(appearance, icon_color))
                        .on_press(action.clone()),
                    );
                }
                card = card.push(
                    container(buttons)
                        .width(Fill)
                        .padding([spacing::units(0.75), spacing::units(1.25)])
                        .style(move |_| theme::toast_footer(appearance)),
                );
            }

            // A ring-colored background padded around the card's own flat fill, not a stroked
            // border: a stroke is painted *under* a container's children and the footer's own
            // opaque fill would paint over and erase it wherever the two share an edge (issue
            // #126); a ring one layer further out, which nothing in the card is ever padded past,
            // can't be.
            let ring = container(card)
                .style(move |_| theme::toast_fill(appearance))
                .width(Fill);
            stack = stack.push(
                // Absorbs clicks landing on the toast but not on one of its buttons or its
                // selectable text, so they don't fall through to whatever sits beneath it
                // (issue #126).
                mouse_area(
                    container(ring)
                        .width(Length::Fixed(TOAST_WIDTH))
                        .padding(theme::toast_ring_width())
                        .style(move |_| theme::toast_ring(appearance)),
                )
                .on_press(Message::Ignore),
            );
        }
        Some(
            container(stack)
                .width(Fill)
                .height(Fill)
                .padding(spacing::units(2.0))
                .align_x(Alignment::End)
                .align_y(Alignment::End)
                .into(),
        )
    }
}
