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
use crate::layout::spacing;
use crate::ui::icons::svg_icon;
use crate::ui::{icons, theme};
#[cfg(not(target_os = "macos"))]
use iced::widget::text;
use iced::widget::{Space, button, column, container, pick_list, row, tooltip};
use iced::{Alignment, Color, Element, Fill};

/// Tooltip content: compact label on a raised, bordered chip.
pub(super) fn tip<'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
    appearance: crate::ui::theme::Appearance,
) -> Element<'a, Message> {
    container(iced::widget::text(label).size(chrome_size(11.0)))
        .padding([spacing::HALF, spacing::UNIT])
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
                .padding(spacing::CONTROL_PAD_V)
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
            .gap(spacing::TOOLTIP_GAP)
            .into()
        } else {
            Space::new().into()
        };

        #[cfg(not(target_os = "macos"))]
        let open_menu: Element<'_, Message> = button(text("Open…").size(chrome_size(13.0)))
            .padding([spacing::CONTROL_PAD_V, spacing::CONTROL_PAD_H])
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
            .padding([spacing::CONTROL_PAD_V, spacing::CONTROL_PAD_H])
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
                    .padding([spacing::CONTROL_PAD_V, spacing::CONTROL_PAD_H])
                    .style(move |t, s| theme::pick_list(appearance)(t, s))
                    .menu_style(move |_t| theme::menu(appearance)),
            ]
            .spacing(spacing::GAP)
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
                .padding(spacing::CONTROL_PAD_V)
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
            .gap(spacing::TOOLTIP_GAP)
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
            .padding(spacing::CONTROL_PAD_V)
            .style(move |t, s| theme::icon_button(appearance, false)(t, s))
            .on_press_maybe(has_document.then_some(Message::CopySource)),
            tip("Copy source path", appearance),
            tooltip::Position::Bottom,
        )
        .gap(spacing::TOOLTIP_GAP);

        let history_button = |icon: &'static str, label: &'static str, message, enabled: bool| {
            tooltip(
                button(svg_icon(
                    icon,
                    {
                        // The SVG tint ignores alpha, so dim by blending the
                        // text color toward the toolbar surface instead.
                        let c = theme::colors(appearance);
                        if enabled {
                            c.text
                        } else {
                            let t = 0.25;
                            Color::from_rgb(
                                c.surface.r + (c.text.r - c.surface.r) * t,
                                c.surface.g + (c.text.g - c.surface.g) * t,
                                c.surface.b + (c.text.b - c.surface.b) * t,
                            )
                        }
                    },
                    ICON_SIZE,
                ))
                .padding(spacing::CONTROL_PAD_V)
                .style(move |t, s| theme::icon_button(appearance, false)(t, s))
                .on_press_maybe(enabled.then_some(message)),
                tip(label, appearance),
                tooltip::Position::Bottom,
            )
            .gap(spacing::TOOLTIP_GAP)
        };
        let left_controls: Element<'_, Message> = if matches!(self.mode, Mode::Folder { .. }) {
            row![
                sidebar_toggle,
                history_button(
                    icons::CHEVRON_LEFT,
                    "Back",
                    Message::HistoryBack,
                    self.can_go_back()
                ),
                history_button(
                    icons::CHEVRON_RIGHT,
                    "Forward",
                    Message::HistoryForward,
                    self.can_go_forward()
                ),
            ]
            .spacing(spacing::GAP_TIGHT)
            .align_y(Alignment::Center)
            .into()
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
                .spacing(spacing::GAP);
                let second_row = row![search_widget, open_with]
                    .align_y(Alignment::Center)
                    .spacing(spacing::GAP);
                column![first_row, second_row].spacing(spacing::GAP).into()
            }
            ToolbarDensity::TwoRow => {
                let actions = row![open_with, share_button, gutter_button]
                    .spacing(spacing::GAP)
                    .align_y(Alignment::Center);
                let first_row = row![left_controls, open_menu, Space::new().width(Fill), actions]
                    .align_y(Alignment::Center)
                    .spacing(spacing::GAP);
                column![first_row, search_widget]
                    .spacing(spacing::GAP)
                    .into()
            }
            ToolbarDensity::Full => {
                let actions = row![open_with, share_button, gutter_button]
                    .spacing(spacing::GAP)
                    .align_y(Alignment::Center);
                row![
                    left_controls,
                    open_menu,
                    Space::new().width(Fill),
                    search_widget,
                    actions,
                ]
                .align_y(Alignment::Center)
                .spacing(spacing::GAP)
                .into()
            }
        };

        container(content)
            .padding([spacing::UNIT, spacing::CONTROL_PAD_H])
            .width(Fill)
            .style(move |_| theme::toolbar_panel(appearance))
            .into()
    }
}
