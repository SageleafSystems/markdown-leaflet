// SPDX-License-Identifier: GPL-3.0-or-later
use crate::actions::MenuAction;
use crate::app::{AppMenu, Message, Mode, State, chrome_size};
use crate::config::AppearanceChoice;
use crate::gutter::{GutterSide, RightTab};
use crate::layout::breakpoint::MenuLayout;
use crate::ui::theme;
use crate::ui::theme::Appearance;
use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::{Alignment, Element, Fill, Padding};

/// Height of the menu bar; popups and the click-away overlay start below it.
#[cfg(not(target_os = "macos"))]
pub(crate) const MENU_BAR_HEIGHT: f32 = 40.0;

impl State {
    #[cfg(not(target_os = "macos"))]
    pub(crate) fn menu_bar(&self) -> Element<'_, Message> {
        let appearance = self.appearance;
        let mut bar = row![].spacing(2).align_y(Alignment::Center);
        for (label, menu) in [
            ("File", AppMenu::File),
            ("View", AppMenu::View),
            ("Help", AppMenu::Help),
        ] {
            let active = self.menus.active == Some(menu);
            let trigger: iced::widget::Button<'_, Message> =
                button(text(label).size(chrome_size(12.0)))
                    .padding([5, 10])
                    .style(move |t, s| theme::menu_bar_button(appearance, active)(t, s))
                    .on_press(Message::ToggleMenu(menu));
            let trigger: Element<'_, Message> = if self.menus.active.is_some() {
                mouse_area(trigger)
                    .on_enter(Message::ActivateMenu(menu))
                    .into()
            } else {
                trigger.into()
            };
            bar = bar.push(trigger);
        }
        container(bar)
            .width(Fill)
            .padding([6, 12])
            .style(move |_| theme::toolbar_panel(appearance))
            .into()
    }

    #[cfg(not(target_os = "macos"))]
    pub(crate) fn menu_popup(&self) -> Element<'_, Message> {
        let plan = self.layout_plan();
        let replace_file_menu = plan.menu == MenuLayout::Replace;
        let Some(menu) = self.menus.active else {
            return Space::new().into();
        };
        let appearance = self.appearance;
        let mut items = column![].spacing(1);
        match menu {
            AppMenu::File => {
                items = items
                    .push(menu_row_with_hover(
                        "Open File…",
                        Some("Ctrl+O"),
                        false,
                        Message::MenuAction(MenuAction::OpenFile),
                        Message::CloseRecentMenu,
                        appearance,
                    ))
                    .push(menu_row_with_hover(
                        "Open Folder…",
                        Some("Ctrl+Shift+O"),
                        false,
                        Message::MenuAction(MenuAction::OpenFolder),
                        Message::CloseRecentMenu,
                        appearance,
                    ));
                if !self.recents.is_empty() {
                    items = items
                        .push(menu_divider(appearance))
                        .push(menu_row_with_hover(
                            "Open Recent",
                            Some("›"),
                            false,
                            Message::OpenRecentMenu,
                            Message::OpenRecentMenu,
                            appearance,
                        ));
                }
                if matches!(self.mode, Mode::Folder { .. }) {
                    items = items.push(menu_row_with_hover(
                        "Close Current",
                        Some("Ctrl+W"),
                        false,
                        Message::MenuAction(MenuAction::CloseCurrent),
                        Message::CloseRecentMenu,
                        appearance,
                    ));
                }
                items = items
                    .push(menu_divider(appearance))
                    .push(menu_row_with_hover(
                        "Quit",
                        Some("Ctrl+Q"),
                        false,
                        Message::MenuAction(MenuAction::Quit),
                        Message::CloseRecentMenu,
                        appearance,
                    ));
            }
            AppMenu::View => {
                if matches!(self.mode, Mode::Folder { .. }) {
                    items = items
                        .push(menu_row(
                            "Show Files",
                            None,
                            plan.shows(GutterSide::Left),
                            Message::MenuAction(MenuAction::ShowFiles),
                            appearance,
                        ))
                        .push(menu_row(
                            "Show Outline",
                            None,
                            plan.shows(GutterSide::Right)
                                && self.gutters.right_tab == RightTab::Outline,
                            Message::MenuAction(MenuAction::ShowOutline),
                            appearance,
                        ))
                        .push(menu_row(
                            "Show Details",
                            None,
                            plan.shows(GutterSide::Right)
                                && self.gutters.right_tab == RightTab::Details,
                            Message::MenuAction(MenuAction::ShowDetails),
                            appearance,
                        ))
                        .push(menu_divider(appearance));
                }
                for (label, choice) in [
                    ("System Appearance", AppearanceChoice::System),
                    ("Light Appearance", AppearanceChoice::Light),
                    ("Dark Appearance", AppearanceChoice::Dark),
                    ("Nord Theme", AppearanceChoice::Nord),
                    ("Solarized Theme", AppearanceChoice::Solarized),
                ] {
                    items = items.push(menu_row(
                        label,
                        None,
                        self.config.theme.appearance == choice,
                        Message::MenuAction(MenuAction::Appearance(choice)),
                        appearance,
                    ));
                }
                items = items.push(menu_divider(appearance)).push(menu_row(
                    "Reload Theme",
                    None,
                    false,
                    Message::MenuAction(MenuAction::ReloadTheme),
                    appearance,
                ));
            }
            AppMenu::Help => {
                items = items
                    .push(menu_row(
                        "Keyboard Shortcuts",
                        None,
                        false,
                        Message::MenuAction(MenuAction::Shortcuts),
                        appearance,
                    ))
                    .push(menu_divider(appearance))
                    .push(menu_row(
                        "About Markdown Preview",
                        None,
                        false,
                        Message::MenuAction(MenuAction::About),
                        appearance,
                    ));
            }
        }
        let panel = container(items)
            .width(iced::Length::Fixed(230.0))
            .padding(5)
            .style(move |_| theme::menu_popup(appearance));
        let popup: Element<'_, Message> = if menu == AppMenu::File && self.menus.recent_open {
            let mut recent = column![].spacing(1);
            if replace_file_menu {
                recent = recent.push(menu_row(
                    "‹  File",
                    None,
                    false,
                    Message::CloseRecentMenu,
                    appearance,
                ));
            }
            for item in &self.recents {
                let label = item.compact_label();
                recent = recent.push(menu_row(
                    &label,
                    None,
                    false,
                    Message::MenuAction(MenuAction::Recent(item.clone())),
                    appearance,
                ));
            }
            let recent_panel = container(recent)
                .width(iced::Length::Fixed(230.0))
                .padding(5)
                .style(move |_| theme::menu_popup(appearance));
            if replace_file_menu {
                recent_panel.into()
            } else {
                row![panel, recent_panel].spacing(4).into()
            }
        } else {
            panel.into()
        };
        let desired_x: f32 = match menu {
            AppMenu::File => 12.0,
            AppMenu::View => 60.0,
            AppMenu::Help => 108.0,
        };
        let popup_width = if menu == AppMenu::File && self.menus.recent_open && !replace_file_menu {
            464.0
        } else {
            230.0
        };
        container(popup)
            .padding(Padding {
                top: MENU_BAR_HEIGHT,
                right: 0.0,
                bottom: 0.0,
                left: desired_x.min((plan.viewport.width - popup_width).max(0.0)),
            })
            .into()
    }
}

pub(crate) fn menu_row_with_hover<'a>(
    label: &str,
    shortcut: Option<&str>,
    checked: bool,
    message: Message,
    on_hover: Message,
    appearance: Appearance,
) -> Element<'a, Message> {
    mouse_area(menu_row(label, shortcut, checked, message, appearance))
        .on_enter(on_hover)
        .into()
}

pub(crate) fn menu_row<'a>(
    label: &str,
    shortcut: Option<&str>,
    checked: bool,
    message: Message,
    appearance: Appearance,
) -> Element<'a, Message> {
    let mut content = row![
        text(if checked { "✓" } else { " " })
            .size(chrome_size(12.0))
            .width(18),
        text(label.to_owned())
            .size(chrome_size(12.0))
            .wrapping(text::Wrapping::None)
            .width(Fill),
    ]
    .align_y(Alignment::Center);
    if let Some(shortcut) = shortcut {
        content = content.push(
            text(shortcut.to_owned())
                .size(chrome_size(10.0))
                .color(theme::colors(appearance).text_muted),
        );
    }
    button(content)
        .width(Fill)
        .padding([6, 8])
        .style(move |t, s| theme::menu_item(appearance)(t, s))
        .on_press(message)
        .into()
}

pub(crate) fn menu_divider(appearance: Appearance) -> Element<'static, Message> {
    container(
        container(Space::new().height(1).width(Fill))
            .style(move |_| theme::footer_divider(appearance)),
    )
    .width(Fill)
    .padding([4, 8])
    .into()
}
