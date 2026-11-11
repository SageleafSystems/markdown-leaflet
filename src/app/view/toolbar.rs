// SPDX-License-Identifier: GPL-3.0-or-later
#[cfg(not(target_os = "macos"))]
use crate::app::AppMenu;
#[cfg(target_os = "macos")]
use crate::app::OpenTarget;
use crate::app::view::search_bar;
use crate::app::{ICON_SIZE, Message, Mode, State, chrome_size};
use crate::domain::editors::{EDITORS, EditorOption};
use crate::gutter::GutterSide;
use crate::layout::ToolbarDensity;
use crate::ui::icons::svg_icon;
use crate::ui::{icons, theme};
#[cfg(not(target_os = "macos"))]
use iced::widget::text;
use iced::widget::{Space, button, column, container, pick_list, row, tooltip};
use iced::{Alignment, Element, Fill};

/// Tooltip content: compact label on a raised, bordered chip.
pub(super) fn tip<'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
    appearance: crate::ui::theme::Appearance,
) -> Element<'a, Message> {
    container(iced::widget::text(label).size(chrome_size(11.0)))
        .padding([4, 8])
        .style(move |_| theme::tooltip_panel(appearance))
        .into()
}

impl State {
    /// The unified toolbar: gutter toggles and a cluster
    /// of actions (search, Open With, share) mirroring a
    /// native macOS window's title-bar toolbar.
    pub(crate) fn toolbar(&self) -> Element<'_, Message> {
        let plan = self.layout_plan();
        let appearance = self.appearance;
        let has_document = self.current_document().is_some();
        let files_active = plan.shows(GutterSide::Left);
        let right_showing = plan.shows(GutterSide::Right);

        let sidebar_toggle: Element<'_, Message> = if matches!(self.mode, Mode::Folder { .. }) {
            tooltip(
                button(svg_icon(
                    icons::SIDEBAR,
                    theme::colors(appearance).text,
                    ICON_SIZE,
                ))
                .padding(6)
                .style(move |t, s| theme::icon_button(appearance, files_active)(t, s))
                .on_press(Message::TogglePanel(GutterSide::Left)),
                tip(
                    if files_active {
                        "Hide file list"
                    } else {
                        "Show file list"
                    },
                    appearance,
                ),
                tooltip::Position::Bottom,
            )
            .gap(6)
            .into()
        } else {
            Space::new().into()
        };

        #[cfg(not(target_os = "macos"))]
        let open_menu: Element<'_, Message> = button(text("Open…").size(chrome_size(13.0)))
            .padding([6, 10])
            .style(move |t, s| {
                theme::menu_bar_button(appearance, self.menus.active == Some(AppMenu::File))(t, s)
            })
            .on_press(Message::ToggleMenu(AppMenu::File))
            .into();
        #[cfg(target_os = "macos")]
        let open_menu: Element<'_, Message> = {
            let mut open_targets = vec![OpenTarget::File, OpenTarget::Folder];
            open_targets.extend(self.recents.iter().cloned().map(OpenTarget::Recent));
            pick_list(
                open_targets,
                Option::<OpenTarget>::None,
                Message::OpenRequested,
            )
            .placeholder("Open…")
            .text_size(chrome_size(13.0))
            .padding([6, 10])
            .style(move |t, s| theme::pick_list(appearance)(t, s))
            .menu_style(move |_t| theme::menu(appearance))
            .into()
        };

        let search_widget: Element<'_, Message> = match &self.mode {
            Mode::Folder { query, .. } => {
                search_bar(query, appearance, plan.toolbar == ToolbarDensity::Full)
            }
            _ => Space::new().into(),
        };

        let open_with: Element<'_, Message> = if has_document {
            row![
                svg_icon(icons::EDIT, theme::colors(appearance).utility_icon, 14.0),
                pick_list(EDITORS, Option::<EditorOption>::None, Message::OpenWith)
                    .placeholder("Open With")
                    .text_size(chrome_size(13.0))
                    .padding([6, 10])
                    .style(move |t, s| theme::pick_list(appearance)(t, s))
                    .menu_style(move |_t| theme::menu(appearance)),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .into()
        } else {
            Space::new().into()
        };

        let gutter_button: Element<'_, Message> = if matches!(self.mode, Mode::Folder { .. }) {
            tooltip(
                button(svg_icon(
                    icons::SIDEBAR_RIGHT,
                    theme::colors(appearance).text,
                    ICON_SIZE,
                ))
                .padding(6)
                .style(move |t, s| theme::icon_button(appearance, right_showing)(t, s))
                .on_press(Message::TogglePanel(GutterSide::Right)),
                tip(
                    if right_showing {
                        "Hide right gutter"
                    } else {
                        "Show right gutter"
                    },
                    appearance,
                ),
                tooltip::Position::Bottom,
            )
            .gap(6)
            .into()
        } else {
            Space::new().into()
        };

        let share_button = tooltip(
            button(svg_icon(
                icons::SHARE,
                theme::colors(appearance).text,
                ICON_SIZE,
            ))
            .padding(6)
            .style(move |t, s| theme::icon_button(appearance, false)(t, s))
            .on_press_maybe(has_document.then_some(Message::CopySource)),
            tip("Copy source path", appearance),
            tooltip::Position::Bottom,
        )
        .gap(6);

        let left_controls: Element<'_, Message> = if matches!(self.mode, Mode::Folder { .. }) {
            sidebar_toggle
        } else {
            Space::new().into()
        };

        let content: Element<'_, Message> = match plan.toolbar {
            ToolbarDensity::Stacked => {
                let first_row = row![
                    left_controls,
                    open_menu,
                    Space::new().width(Fill),
                    share_button,
                    gutter_button
                ]
                .align_y(Alignment::Center)
                .spacing(6);
                let second_row = row![search_widget, open_with]
                    .align_y(Alignment::Center)
                    .spacing(6);
                column![first_row, second_row].spacing(6).into()
            }
            ToolbarDensity::TwoRow => {
                let actions = row![open_with, share_button, gutter_button]
                    .spacing(6)
                    .align_y(Alignment::Center);
                let first_row = row![left_controls, open_menu, Space::new().width(Fill), actions]
                    .align_y(Alignment::Center)
                    .spacing(6);
                column![first_row, search_widget].spacing(6).into()
            }
            ToolbarDensity::Full => {
                let actions = row![open_with, share_button, gutter_button]
                    .spacing(6)
                    .align_y(Alignment::Center);
                row![
                    left_controls,
                    open_menu,
                    Space::new().width(Fill),
                    search_widget,
                    actions,
                ]
                .align_y(Alignment::Center)
                .spacing(8)
                .into()
            }
        };

        container(content)
            .padding([8, 12])
            .width(Fill)
            .style(move |_| theme::toolbar_panel(appearance))
            .into()
    }
}
