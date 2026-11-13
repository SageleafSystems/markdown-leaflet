// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::{Message, SIDEBAR_HANDLE_WIDTH, SIDEBAR_WELL_MARGIN, State, chrome_size};
use crate::gutter::{GutterSide, RightTab};
use crate::layout::spacing;
use crate::ui::icons::svg_icon;
use crate::ui::press_area::PressArea;
use crate::ui::theme::Appearance;
use crate::ui::{icons, theme};
use iced::widget::{Space, Stack, button, container, mouse_area, row, text};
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

    /// Overlays `well` with its resize strip on the edge that faces the preview.
    pub(crate) fn with_resize_strip<'a>(
        &self,
        well: impl Into<Element<'a, Message>>,
        side: GutterSide,
    ) -> Element<'a, Message> {
        Stack::new().push(well).push(self.resize_strip(side)).into()
    }

    /// The full-height resize target laid over a gutter card's inner edge, on the side facing the
    /// preview. It costs no layout width and sits on the card's padding, clear of its content.
    /// Hovering or dragging it fades in one full-height line along the card's edge; global events
    /// continue the drag.
    fn resize_strip<'a>(&self, side: GutterSide) -> Element<'a, Message> {
        let appearance = self.appearance;
        let opacity = self.gutters.cue_opacity(side);
        // The strip hugs the edge that faces the preview.
        let edge = match side {
            GutterSide::Left => Alignment::End,
            GutterSide::Right => Alignment::Start,
        };
        let line = container(Space::new().width(2).height(Fill))
            .style(move |_| theme::resize_handle(appearance, opacity));
        let visual = container(line).width(Fill).height(Fill).align_x(edge);
        let area = mouse_area(container(visual).width(SIDEBAR_HANDLE_WIDTH).height(Fill))
            .interaction(iced::mouse::Interaction::ResizingHorizontally)
            .on_enter(Message::ResizeZoneEntered(side))
            .on_exit(Message::ResizeZoneExited(side));
        container(PressArea::new(area, move |x| {
            Message::ResizeDragStart(side, x)
        }))
        .width(Fill)
        .height(Fill)
        .align_x(edge)
        .into()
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
                .spacing(spacing::GAP)
                .align_y(Alignment::Center),
            )
            .padding([spacing::CONTROL_PAD_V, spacing::CONTROL_PAD_H])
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
        .padding(spacing::CARD_PAD)
        .style(move |_| theme::sidebar_card(appearance))
        .into()
}
