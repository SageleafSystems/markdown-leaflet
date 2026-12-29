// SPDX-License-Identifier: GPL-3.0-or-later
//! The window-wide folder tab strip (STORY-018.04, doc-008 variant A): shown only while two or
//! more folders are open, above the toolbar and gutter cards.

use crate::app::{Message, State, chrome_size};
use crate::domain::tabs::TabLabel;
use crate::layout::tab_strip as layout;
use crate::ui::icons::{self, svg_icon};
use crate::ui::nav_scroll::{FOLDER_TAB_CURSOR, FOLDER_TAB_SCROLL};
use crate::ui::theme;
use iced::widget::{Space, button, container, row, scrollable, text};
use iced::{Alignment, Element, Fill, Length};

/// Reserves roughly a `TOOLBAR_CONTROL_HEIGHT`-tall icon button's worth of width for the add
/// button when working out how much room the tabs themselves have to share (doc-008: the add
/// button follows the last tab, inside the same scrolling strip).
const ADD_BUTTON_RESERVE: f32 = 36.0;

impl State {
    /// `None` while fewer than two folders are open (AC#1) -- the strip costs no height then,
    /// same as before folder tabs existed.
    pub(crate) fn folder_tab_strip(&self) -> Option<Element<'_, Message>> {
        if self.tabs.len() < 2 {
            return None;
        }
        let appearance = self.appearance;
        let active = self.tabs.active_index();
        let labels = self.tabs.labels();
        let count = labels.len();
        let gaps = layout::GAP * count.max(1).saturating_sub(1) as f32;
        let available =
            (self.viewport.width - layout::PAD[1] * 2.0 - ADD_BUTTON_RESERVE - layout::GAP - gaps)
                .max(0.0);
        let width = layout::tab_width(available, count);

        let mut tabs = row![].spacing(layout::GAP).align_y(Alignment::End);
        for (index, label) in labels.into_iter().enumerate() {
            let is_active = active == Some(index);
            tabs = tabs.push(self.folder_tab(index, label, is_active, width));
        }
        tabs = tabs.push(self.folder_tab_add_button());

        let scrolled = scrollable(tabs)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(4).scroller_width(4),
            ))
            .id(FOLDER_TAB_SCROLL)
            .width(Fill);
        Some(
            container(scrolled)
                .width(Fill)
                .height(layout::HEIGHT)
                .padding(iced::Padding {
                    top: layout::PAD[0],
                    right: layout::PAD[1],
                    bottom: 0.0,
                    left: layout::PAD[1],
                })
                .style(move |_| theme::folder_tab_strip(appearance))
                .into(),
        )
    }

    /// One tab: folder icon, name (with the parent-folder hint when another open tab's folder
    /// shares the name, AC#4), a dirty dot when it holds unsaved edits (AC#2), and its own close
    /// button, which can close this tab whether or not it is the active one (AC#2,
    /// `State::close_tab`). The close button is a real nested `button` inside the tab's own
    /// outer `button` -- the same pattern `press_to_open`'s nested `mouse_area` already relies
    /// on elsewhere in this codebase: whichever inner interactive widget sits under the cursor
    /// captures the click first, so the close button's own press never also reaches the tab's.
    fn folder_tab(
        &self,
        index: usize,
        label: TabLabel,
        active: bool,
        width: f32,
    ) -> Element<'_, Message> {
        let appearance = self.appearance;
        let colors = theme::colors(appearance);
        let text_color = if active {
            colors.text
        } else {
            colors.text_muted
        };

        // The name fills the row, same as `.tab .name { flex: 1 }` in the prototype: name and
        // hint read as one left-aligned unit, with the dirty dot and close button trailing
        // wherever that unit ends, not pinned to the tab's own far edge.
        let mut content = row![svg_icon(icons::FOLDER, colors.folder_icon, 14.0)]
            .spacing(6)
            .align_y(Alignment::Center)
            .width(Fill);
        content = content.push(self.elided_label(label.name, 12.5, Some(text_color), false));
        if let Some(parent) = label.parent {
            content = content.push(
                text(parent)
                    .size(chrome_size(10.5))
                    .color(colors.text_muted),
            );
        }
        if self.tab_is_dirty(index) {
            content = content.push(
                container(
                    Space::new()
                        .width(Length::Fixed(6.0))
                        .height(Length::Fixed(6.0)),
                )
                .style(move |_| theme::dirty_dot(appearance)),
            );
        }

        let close = button(svg_icon(icons::CLOSE, colors.text_muted, 11.0))
            .padding(3)
            .style(theme::folder_tab_close(appearance))
            .on_press(Message::CloseTab(index));
        let row = row![content, close]
            .spacing(6)
            .align_y(Alignment::Center)
            .width(Fill);
        // Clipped: a tab this narrow can ask its name to elide down to nothing and still not
        // leave room for the hint/dirty-dot/close that doc-008 says stay put, and iced -- unlike
        // a browser's own `overflow: hidden` -- paints an overflowing row past its own bounds,
        // into the next tab's space, rather than cutting it off.
        let clipped = container(row).width(Fill).height(Fill).clip(true);

        let tab = button(clipped)
            .width(Length::Fixed(width))
            .padding([6.0, 10.0])
            .style(theme::folder_tab(appearance, active))
            .on_press(Message::FocusTab(index));
        if active {
            container(tab).id(FOLDER_TAB_CURSOR).into()
        } else {
            tab.into()
        }
    }

    /// Opens a folder picker whose result becomes a brand-new tab (AC#3), following the last one
    /// in the same scrolling strip (doc-008).
    fn folder_tab_add_button(&self) -> Element<'_, Message> {
        let appearance = self.appearance;
        button(svg_icon(icons::ADD, theme::colors(appearance).text, 14.0))
            .padding(6)
            .style(theme::icon_button(appearance, false))
            .on_press(Message::OpenFolderInNewTabClicked)
            .into()
    }
}
