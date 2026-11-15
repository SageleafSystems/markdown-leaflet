// SPDX-License-Identifier: GPL-3.0-or-later
//! Menus and dialogs.

use crate::actions::MenuAction;
use crate::app::{Dialog, ErrorNotice, FindState, Message, Mode, State, detect_appearance};
use crate::config::{Config, ConfigError};
use crate::gutter::{GutterSide, RightTab};
use crate::ui::theme::Appearance;
use iced::Task;

impl State {
    /// Shows `dialog`, remembering whether the folder search had focus so closing can return it.
    pub(crate) fn open_dialog(&mut self, dialog: Dialog) {
        self.dialog_restores_search = self.search_focused;
        self.menus.dialog = Some(dialog);
    }

    /// Hides the dialog and hands focus back to whatever held it before it opened.
    pub(crate) fn close_dialog(&mut self) -> Task<Message> {
        self.menus.dialog = None;
        if std::mem::take(&mut self.dialog_restores_search) {
            iced::widget::operation::focus(crate::app::SEARCH_INPUT)
        } else {
            Task::none()
        }
    }

    pub(crate) fn update_menu(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MenuAction(action) => {
                #[cfg(not(target_os = "macos"))]
                {
                    self.menus.active = None;
                    self.menus.recent_open = false;
                }
                match action {
                    MenuAction::About => {
                        self.open_dialog(Dialog::About);
                        Task::none()
                    }
                    MenuAction::Shortcuts => {
                        self.open_dialog(Dialog::Shortcuts);
                        Task::none()
                    }
                    MenuAction::Quit => iced::exit(),
                    MenuAction::OpenFile => self.update(Message::OpenFileClicked),
                    MenuAction::OpenFolder => self.update(Message::OpenFolderClicked),
                    MenuAction::Recent(item) => self.update(Message::OpenRecent(item)),
                    MenuAction::CloseCurrent => {
                        self.mode = Mode::Welcome;
                        self.nav.history.clear();
                        self.nav.history_target = None;
                        self.find = FindState::default();
                        self.nav.cursor = None;
                        self.nav.invalidate_pending();
                        self.clear_minimap();
                        Task::none()
                    }
                    MenuAction::ShowFiles => {
                        self.gutters.reveal(GutterSide::Left);
                        Task::none()
                    }
                    MenuAction::ShowOutline => {
                        self.update(Message::SelectRightTab(RightTab::Outline))
                    }
                    MenuAction::ShowDetails => {
                        self.update(Message::SelectRightTab(RightTab::Details))
                    }
                    MenuAction::ToggleMinimap => {
                        let shown = !self.config.preview.minimap;
                        match Config::save_minimap(shown) {
                            Ok(()) => {
                                self.config.preview.minimap = shown;
                                self.error = None;
                            }
                            Err(error) => self.error = Some(ErrorNotice::new(error, None)),
                        }
                        Task::none()
                    }
                    MenuAction::Appearance(choice) => {
                        let result = Config::load().and_then(|disk| {
                            let mut next = self.config.clone();
                            next.theme = disk.theme;
                            next.theme.appearance = choice;
                            let appearance = Appearance::from_config(&next, detect_appearance())?;
                            Config::save_appearance(choice)?;
                            Ok((next, appearance))
                        });
                        match result {
                            Ok((next, appearance)) => {
                                self.config = next;
                                self.appearance = appearance;
                                self.error = None;
                            }
                            Err(error) => self.error = Some(ErrorNotice::new(error, None)),
                        }
                        Task::none()
                    }
                    MenuAction::PreviewFont(choice) => {
                        match Config::save_font(choice) {
                            Ok(()) => {
                                self.config.preview.font = choice;
                                self.error = None;
                            }
                            Err(error) => self.error = Some(ErrorNotice::new(error, None)),
                        }
                        Task::none()
                    }
                    MenuAction::ReloadTheme => {
                        match Config::load().and_then(|config| {
                            Appearance::from_config(&config, detect_appearance())
                                .map(|appearance| (config, appearance))
                                .map_err(ConfigError::from)
                        }) {
                            Ok((config, appearance)) => {
                                self.config.theme = config.theme;
                                self.config.preview = config.preview;
                                self.appearance = appearance;
                                self.error = None;
                            }
                            Err(error) => {
                                self.error = Some(ErrorNotice::new(
                                    error,
                                    Some(Message::MenuAction(MenuAction::ReloadTheme)),
                                ))
                            }
                        }
                        Task::none()
                    }
                }
            }
            #[cfg(not(target_os = "macos"))]
            Message::ToggleMenu(menu) => {
                self.menus.active = (self.menus.active != Some(menu)).then_some(menu);
                self.menus.recent_open = false;
                Task::none()
            }
            #[cfg(not(target_os = "macos"))]
            Message::ActivateMenu(menu) => {
                if self.menus.active != Some(menu) {
                    self.menus.active = Some(menu);
                    self.menus.recent_open = false;
                }
                Task::none()
            }
            #[cfg(not(target_os = "macos"))]
            Message::OpenRecentMenu => {
                self.menus.recent_open = true;
                Task::none()
            }
            #[cfg(not(target_os = "macos"))]
            Message::CloseRecentMenu => {
                self.menus.recent_open = false;
                Task::none()
            }
            #[cfg(not(target_os = "macos"))]
            Message::DismissMenu => {
                self.menus.active = None;
                self.menus.recent_open = false;
                Task::none()
            }
            Message::DismissDialog => self.close_dialog(),
            #[cfg(target_os = "macos")]
            Message::NativeMenuTick => {
                crate::platform::native_menu::install(&self.recents);
                if let Some(action) = crate::platform::native_menu::next_action(&self.recents) {
                    return self.update(Message::MenuAction(action));
                }
                Task::none()
            }
            _ => unreachable!("menu messages are routed by State::update"),
        }
    }
}
