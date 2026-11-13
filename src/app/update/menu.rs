// SPDX-License-Identifier: GPL-3.0-or-later
//! Menus and dialogs.

use crate::actions::MenuAction;
#[cfg(target_os = "macos")]
use crate::app::OpenTarget;
use crate::app::{Dialog, ErrorNotice, FindState, Message, Mode, State, detect_appearance};
use crate::config::{Config, ConfigError};
use crate::gutter::{GutterSide, RightTab};
#[cfg(target_os = "macos")]
use crate::platform::dialogs::pick_file;
#[cfg(target_os = "macos")]
use crate::platform::dialogs::pick_folder;
use crate::ui::theme::Appearance;
use iced::Task;

impl State {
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
                        self.menus.dialog = Some(Dialog::About);
                        Task::none()
                    }
                    MenuAction::Shortcuts => {
                        self.menus.dialog = Some(Dialog::Shortcuts);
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
                    MenuAction::ReloadTheme => {
                        match Config::load().and_then(|config| {
                            Appearance::from_config(&config, detect_appearance())
                                .map(|appearance| (config, appearance))
                                .map_err(ConfigError::from)
                        }) {
                            Ok((config, appearance)) => {
                                self.config.theme = config.theme;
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
            Message::DismissDialog => {
                self.menus.dialog = None;
                Task::none()
            }
            #[cfg(target_os = "macos")]
            Message::NativeMenuTick => {
                crate::platform::native_menu::install(&self.recents);
                if let Some(action) = crate::platform::native_menu::next_action(&self.recents) {
                    return self.update(Message::MenuAction(action));
                }
                Task::none()
            }
            #[cfg(target_os = "macos")]
            Message::OpenRequested(OpenTarget::File) => {
                Task::perform(pick_file(), Message::FileOpened)
            }
            #[cfg(target_os = "macos")]
            Message::OpenRequested(OpenTarget::Folder) => {
                Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
            }
            #[cfg(target_os = "macos")]
            Message::OpenRequested(OpenTarget::Recent(item)) => {
                self.update(Message::OpenRecent(item))
            }
            _ => unreachable!("menu messages are routed by State::update"),
        }
    }
}
