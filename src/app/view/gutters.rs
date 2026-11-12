// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::{Message, SIDEBAR_HANDLE_WIDTH, SIDEBAR_WELL_MARGIN, State, chrome_size};
use crate::gutter::{GutterSide, RightTab};
use crate::ui::icons::svg_icon;
use crate::ui::press_area::PressArea;
use crate::ui::theme::Appearance;
use crate::ui::{icons, theme};
use iced::widget::{Space, button, container, mouse_area, row, text};
use iced::{Alignment, Element, Fill, Padding};

impl State {
    /// Wraps the primary sidebar's content in its "well": a card (rounded,
    /// bordered, `surface`-filled, at the current drag-adjusted width) set
    /// into a recessed gap of `background` color along the window's edge
    /// and the toolbar, so the sidebar reads as nested rather than flush.
    pub(crate) fn sidebar_well<'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        width: f32,
    ) -> Element<'a, Message> {
        let appearance = self.appearance;
        container(card(content, appearance, width))
            .padding(
                Padding::default()
                    .top(SIDEBAR_WELL_MARGIN)
                    .left(SIDEBAR_WELL_MARGIN)
                    .bottom(SIDEBAR_WELL_MARGIN),
            )
            .height(Fill)
            .style(move |_| theme::sidebar_well(appearance))
            .into()
    }

    /// The full-height target between a gutter card and the content. Hovering or
    /// dragging it fades in one full-height line; global events continue the drag.
    pub(crate) fn drag_handle(&self, side: GutterSide) -> Element<'_, Message> {
        let appearance = self.appearance;
        let opacity = self.gutters.cue_opacity(side);
        let line = container(Space::new().width(2).height(Fill))
            .style(move |_| theme::resize_handle(appearance, opacity));
        let visual = container(line)
            .width(Fill)
            .height(Fill)
            .align_x(Alignment::Center);
        let area = mouse_area(container(visual).width(SIDEBAR_HANDLE_WIDTH).height(Fill))
            .interaction(iced::mouse::Interaction::ResizingHorizontally)
            .on_enter(Message::ResizeZoneEntered(side))
            .on_exit(Message::ResizeZoneExited(side));
        PressArea::new(area, move |x| Message::ResizeDragStart(side, x)).into()
    }

    pub(crate) fn gutter_tabs<'a>(&self) -> Element<'a, Message> {
        let appearance = self.appearance;
        let tab = |icon, label, active, message| {
            let color = if active {
                theme::colors(appearance).on_accent
            } else {
                theme::colors(appearance).text
            };
            button(
                row![
                    svg_icon(icon, color, 14.0),
                    text(label).size(chrome_size(12.0))
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([7, 10])
            .style(theme::sidebar_row(appearance, active))
            .on_press(message)
        };
        row![
            tab(
                icons::OUTLINE,
                "Outline",
                self.gutters.right_tab == RightTab::Outline,
                Message::SelectRightTab(RightTab::Outline)
            ),
            tab(
                icons::INFO,
                "Details",
                self.gutters.right_tab == RightTab::Details,
                Message::SelectRightTab(RightTab::Details),
            )
        ]
        .spacing(4)
        .into()
    }
}

pub(crate) fn gutter_card<'a>(
    content: impl Into<Element<'a, Message>>,
    appearance: Appearance,
    width: f32,
    flush_left: bool,
) -> Element<'a, Message> {
    container(card(content, appearance, width))
        .padding(if flush_left {
            Padding::default()
                .top(SIDEBAR_WELL_MARGIN)
                .right(SIDEBAR_WELL_MARGIN)
                .bottom(SIDEBAR_WELL_MARGIN)
        } else {
            Padding::new(SIDEBAR_WELL_MARGIN)
        })
        .height(Fill)
        .style(move |_| theme::sidebar_well(appearance))
        .into()
}

/// A gutter's rounded, bordered card. The resize line lives in the divider
/// beside it, not on the card's own border.
fn card<'a>(
    content: impl Into<Element<'a, Message>>,
    appearance: Appearance,
    width: f32,
) -> Element<'a, Message> {
    container(content)
        .width(width)
        .height(Fill)
        .padding(12)
        .style(move |_| theme::sidebar_card(appearance))
        .into()
}
