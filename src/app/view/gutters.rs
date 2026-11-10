// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::{Message, SIDEBAR_HANDLE_WIDTH, SIDEBAR_WELL_MARGIN, State, chrome_size};
use crate::gutter::{GutterSide, RightTab};
use crate::ui::icons::svg_icon;
use crate::ui::press_area::PressArea;
use crate::ui::theme::Appearance;
use crate::ui::{icons, theme};
use iced::widget::{Space, Stack, button, center, container, mouse_area, row, text};
use iced::{Alignment, Element, Fill, Padding};

impl State {
    /// Wraps the primary sidebar's content in its "well": a card (rounded,
    /// bordered, `surface`-filled, at the current drag-adjusted width) set
    /// into a recessed gap of `background` color along the window's edge
    /// and the toolbar, so the sidebar reads as nested rather than flush.
    pub(crate) fn sidebar_well<'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let appearance = self.appearance;
        let resize_opacity = self.gutters.cue_opacity(GutterSide::Left);
        container(card_with_resize_edge(
            content,
            appearance,
            self.gutters.sidebar_width,
            resize_opacity,
            Alignment::End,
        ))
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

    /// The full-height target between the sidebar well and content. Its grip
    /// appears while hovered or dragged, and global events continue the drag.
    pub(crate) fn sidebar_drag_handle(
        &self,
        width: f32,
        both_visible: bool,
    ) -> Element<'_, Message> {
        self.drag_handle(GutterSide::Left, width, both_visible)
    }

    pub(crate) fn drag_handle(
        &self,
        side: GutterSide,
        window_width: f32,
        both_visible: bool,
    ) -> Element<'_, Message> {
        let appearance = self.appearance;
        let opacity = self.gutters.cue_opacity(side);
        let line = container(Space::new().width(2).height(Fill))
            .style(move |_| theme::resize_handle(appearance, opacity));
        let box_grip = container(svg_icon::<Message>(
            icons::RESIZE_GRIP,
            theme::resize_color(appearance, opacity),
            14.0,
        ))
        .width(18)
        .height(44)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| theme::resize_grip_box(appearance, opacity));
        let mut visual = Stack::new().push(
            container(line)
                .width(Fill)
                .height(Fill)
                .align_x(Alignment::Center),
        );
        if opacity > 0.0 {
            visual = visual.push(center(box_grip).width(Fill).height(Fill));
        }
        let area = mouse_area(container(visual).width(SIDEBAR_HANDLE_WIDTH).height(Fill))
            .interaction(iced::mouse::Interaction::ResizingHorizontally)
            .on_enter(Message::ResizeZoneEntered(side))
            .on_exit(Message::ResizeZoneExited(side));
        PressArea::new(area, move |x| {
            Message::ResizeDragStart(side, x, window_width, both_visible)
        })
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
    resize_opacity: f32,
    flush_left: bool,
) -> Element<'a, Message> {
    let body: Element<'a, Message> = if flush_left {
        card_with_resize_edge(content, appearance, width, resize_opacity, Alignment::Start)
    } else {
        container(content)
            .width(width)
            .height(Fill)
            .padding(12)
            .style(move |_| theme::sidebar_card(appearance))
            .into()
    };
    container(body)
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

/// Paints the cue over the card's own border, so it does not add a second edge
/// or consume preview width. A half-pixel inset covers the inner border pixel
/// at fractional display scales; the vertical inset keeps rounded corners intact.
pub(crate) fn card_with_resize_edge<'a>(
    content: impl Into<Element<'a, Message>>,
    appearance: Appearance,
    width: f32,
    opacity: f32,
    edge: Alignment,
) -> Element<'a, Message> {
    let card = container(content)
        .width(width)
        .height(Fill)
        .padding(12)
        .style(move |_| theme::sidebar_card(appearance));
    let cue = container(
        container(Space::new().width(1).height(Fill))
            .style(move |_| theme::resize_handle(appearance, opacity)),
    )
    .width(Fill)
    .height(Fill)
    .padding(match edge {
        Alignment::Start => Padding::default().top(10).bottom(10).left(0.5),
        Alignment::End => Padding::default().top(10).bottom(10).right(0.5),
        Alignment::Center => Padding::default().top(10).bottom(10),
    })
    .align_x(edge);
    Stack::new().push(card).push(cue).into()
}
