// SPDX-License-Identifier: GPL-3.0-or-later
//! Menus and dialogs.

use crate::actions::MenuAction;
use crate::app::{
    Dialog, ErrorNotice, FindState, Message, Mode, PendingDiscard, State, detect_appearance,
};
use crate::config::{Config, ConfigError, ExternalLinkAction};
use crate::gutter::{GutterSide, RightTab};
use crate::ui::theme::Appearance;
use iced::Task;

impl State {
    /// Shows `dialog`, remembering whether the folder search had focus so closing can return it.
    pub(crate) fn open_dialog(&mut self, dialog: Dialog) {
        self.dialog_restores_search = self.search_focused;
        self.menus.dialog = Some(dialog);
        self.menus.dialog_highlight = dialog.safe_default_index();
    }

    /// Activates whichever button Enter should hit in the open dialog, since
    /// `iced` buttons can't take keyboard focus for Tab/Space to reach. Only
    /// a dialog with one unambiguous, non-destructive-by-default action gets
    /// a binding; `ExternalLink` offers several open choices and no single
    /// default, so it falls through to Cancel via Escape instead. A dialog
    /// with `Dialog::button_count().is_some()` instead activates whichever of
    /// its buttons `self.menus.dialog_highlight` currently names.
    pub(crate) fn dialog_default_action(&mut self) -> Task<Message> {
        match self.menus.dialog {
            Some(Dialog::About | Dialog::Shortcuts | Dialog::GitChangedFiles) => {
                self.update(Message::DismissDialog)
            }
            Some(Dialog::ConfirmDelete) => match self.menus.dialog_highlight {
                crate::app::CONFIRM_DELETE_TRASH => self.update(Message::ConfirmDelete),
                _ => self.update(Message::CancelDelete),
            },
            Some(Dialog::DiscardEditChanges) => match self.menus.dialog_highlight {
                crate::app::DISCARD_DIALOG_SAVE => self.update(Message::SaveEdit),
                crate::app::DISCARD_DIALOG_DISCARD => self.update(Message::ConfirmDiscardEdit),
                _ => self.update(Message::CancelDiscardEdit),
            },
            Some(Dialog::SwitchWorkspace) => match self.menus.dialog_highlight {
                crate::app::SWITCH_WORKSPACE_SWITCH => self.update(Message::ConfirmSwitchWorkspace),
                _ => self.update(Message::CancelSwitchWorkspace),
            },
            Some(
                Dialog::NewItem
                | Dialog::ExternalLink
                | Dialog::ExcludePatterns
                | Dialog::GitCommit,
            )
            | None => Task::none(),
        }
    }

    /// Tab/Shift+Tab inside a dialog. A dialog with `Dialog::button_count().is_some()` has no
    /// text input to move real keyboard focus to, so this instead cycles
    /// `MenuState::dialog_highlight` among its buttons (wrapping); every other dialog keeps the
    /// original `focus_next`/`focus_previous` behavior, for a text input such as `NewItem`'s
    /// name field.
    pub(crate) fn dialog_focus_move(&mut self, direction: i32) -> Task<Message> {
        if let Some(count) = self.menus.dialog.and_then(Dialog::button_count) {
            let count = count as i32;
            let current = self.menus.dialog_highlight as i32;
            self.menus.dialog_highlight = (current + direction).rem_euclid(count) as usize;
            return Task::none();
        }
        if direction > 0 {
            iced::widget::operation::focus_next()
        } else {
            iced::widget::operation::focus_previous()
        }
    }

    /// Arrows move between buttons only: in any other dialog they belong to its own widgets.
    pub(crate) fn dialog_arrow(&mut self, direction: i32) -> Task<Message> {
        match self.menus.dialog.and_then(Dialog::button_count) {
            Some(_) => self.dialog_focus_move(direction),
            None => Task::none(),
        }
    }

    /// Hides the dialog and hands focus back to whatever held it before it opened.
    pub(crate) fn close_dialog(&mut self) -> Task<Message> {
        // Still editing means Save/Discard was not chosen: go back to the edited document.
        let back_to_editor = self.menus.dialog == Some(Dialog::DiscardEditChanges) && self.editing;
        if back_to_editor {
            self.nav.cursor = self.current_document().map(|doc| doc.path.clone());
            self.nav.invalidate_pending();
        }
        self.menus.dialog = None;
        // Dismissing by Escape leaves nothing pending for the next dialog to act on.
        self.nav.pending_external = None;
        self.nav.pending_discard = None;
        self.nav.edit_after_load = false;
        self.menus.exclude_input.clear();
        if std::mem::take(&mut self.dialog_restores_search) {
            iced::widget::operation::focus(crate::app::SEARCH_INPUT)
        } else if back_to_editor {
            iced::widget::operation::focus(crate::app::DOCUMENT_EDITOR)
        } else {
            Task::none()
        }
    }

    /// Carries out a command chosen from the native or in-window menu.
    fn menu_action(&mut self, action: MenuAction) -> Task<Message> {
        #[cfg(not(target_os = "macos"))]
        {
            self.menus.active = None;
            self.menus.recent_open = false;
        }
        // A native menu can still fire behind the Save changes dialog.
        if self.menus.dialog == Some(Dialog::DiscardEditChanges)
            && !matches!(action, MenuAction::Quit)
        {
            return Task::none();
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
            MenuAction::Quit => self
                .guard_dirty_action(PendingDiscard::Quit)
                .unwrap_or_else(iced::exit),
            MenuAction::OpenFile => self.update(Message::OpenFileClicked),
            MenuAction::OpenFolder => self.update(Message::OpenFolderClicked),
            MenuAction::Recent(item) => self.update(Message::ActivateRecent(item)),
            MenuAction::CloseCurrent => {
                if let Some(guard) = self.guard_dirty_action(PendingDiscard::CloseCurrent) {
                    return guard;
                }
                self.mode = Mode::Welcome;
                self.nav.history.clear();
                self.nav.history_target = None;
                self.find = FindState::default();
                self.nav.cursor = None;
                self.nav.invalidate_pending();
                self.clear_minimap();
                // Defensive: nothing should be dirty here (the guard above already caught
                // that), but a clean, non-`None` session must not linger either.
                self.edit = None;
                self.editing = false;
                self.edit_border.snap_to(0.0);
                Task::none()
            }
            MenuAction::Print => self.print_current_document(),
            MenuAction::ClearImageCache => self.clear_image_cache(),
            MenuAction::TogglePathInstall => {
                self.toggle_path_install();
                Task::none()
            }
            MenuAction::ShowFiles => {
                self.gutters.reveal(GutterSide::Left);
                Task::none()
            }
            MenuAction::ShowOutline => self.update(Message::SelectRightTab(RightTab::Outline)),
            MenuAction::ShowDetails => self.update(Message::SelectRightTab(RightTab::Details)),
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
            MenuAction::ToggleSourceView => {
                self.toggle_document_view();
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
            MenuAction::AskAboutExternalLinks => {
                self.remember_external_choice(ExternalLinkAction::Ask);
                Task::none()
            }
            MenuAction::ZoomIn => {
                self.zoom_in();
                Task::none()
            }
            MenuAction::ZoomOut => {
                self.zoom_out();
                Task::none()
            }
            MenuAction::ResetZoom => {
                self.reset_zoom();
                Task::none()
            }
            MenuAction::SetDefaultEditor(editor) => {
                let command = editor.as_ref().map(|editor| editor.command);
                match Config::save_default_editor(command) {
                    Ok(()) => {
                        self.config.editing.default_editor = command.map(ToString::to_string);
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
                        self.config.links = config.links;
                        self.appearance = appearance;
                        self.error = None;
                        self.notify(
                            crate::app::NotificationKind::Info,
                            "Theme reloaded.",
                            Vec::new(),
                        );
                    }
                    Err(error) => {
                        self.error = Some(ErrorNotice::new(
                            error,
                            Some(Message::MenuAction(MenuAction::ReloadTheme)),
                        ));
                    }
                }
                Task::none()
            }
        }
    }

    /// Adds or removes the PATH link and reports the outcome in a toast or the error banner.
    fn toggle_path_install(&mut self) {
        let result = if self.cli_installed {
            crate::command::uninstall_cli()
        } else {
            crate::command::install_cli()
        };
        match result {
            Ok(report) => {
                self.cli_installed = crate::command::cli_installed();
                #[cfg(target_os = "macos")]
                crate::platform::native_menu::set_path_installed(self.cli_installed);
                self.notify_detail(
                    crate::app::NotificationKind::Success,
                    report.title,
                    report.detail,
                );
            }
            Err(text) => {
                self.error = Some(ErrorNotice::new(
                    text,
                    Some(Message::MenuAction(MenuAction::TogglePathInstall)),
                ));
            }
        }
    }

    pub(crate) fn update_menu(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MenuAction(action) => self.menu_action(action),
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
            Message::WindowCloseRequested => self
                .guard_dirty_action(PendingDiscard::Quit)
                .unwrap_or_else(iced::exit),
            #[cfg(target_os = "macos")]
            Message::NativeMenuTick => {
                crate::platform::native_menu::install(&self.recents);
                crate::platform::macos_open::install();
                // Files Finder asked to open (double-click, Open With, Dock drop). Each is opened
                // in turn, so the last stays on screen and all land in Recent; one that no
                // longer exists is reported.
                let mut tasks = Vec::new();
                for path in crate::platform::macos_open::take() {
                    match State::recent_for_path(path.clone()) {
                        Some(item) => tasks.push(self.update(Message::OpenRecent(item))),
                        None => {
                            self.error = Some(ErrorNotice::new(
                                format!("Couldn't open {}: it no longer exists.", path.display()),
                                None,
                            ));
                        }
                    }
                }
                if !tasks.is_empty() {
                    return Task::batch(tasks);
                }
                if let Some(action) = crate::platform::native_menu::next_action(&self.recents) {
                    return self.update(Message::MenuAction(action));
                }
                Task::none()
            }
            _ => unreachable!("menu messages are routed by State::update"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::document::Document;
    use iced::widget::text_editor::{Action, Edit};

    fn editing_dirty_document() -> (State, crate::testutil::ScratchDir) {
        let dir = crate::testutil::scratch_dir("menu-editing");
        std::fs::write(dir.join("a.md"), "hello").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![dir.join("a.md")],
            query: String::new(),
            selected: Document::open(dir.join("a.md")).ok(),
        };
        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert('!'))));
        assert!(state.edit.as_ref().unwrap().is_dirty());
        (state, dir)
    }

    #[test]
    fn close_current_asks_before_discarding_a_dirty_buffer() {
        let (mut state, _dir) = editing_dirty_document();
        let _ = state.update(Message::MenuAction(MenuAction::CloseCurrent));
        assert!(matches!(
            state.menus.dialog,
            Some(Dialog::DiscardEditChanges)
        ));
        assert!(matches!(
            state.nav.pending_discard,
            Some(PendingDiscard::CloseCurrent)
        ));
        assert!(matches!(state.mode, Mode::Folder { .. }), "not closed yet");
        assert!(state.editing, "and still editing");
    }

    #[test]
    fn confirming_discard_then_closes_the_folder() {
        let (mut state, _dir) = editing_dirty_document();
        let _ = state.update(Message::MenuAction(MenuAction::CloseCurrent));
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert!(matches!(state.mode, Mode::Welcome));
        assert!(state.edit.is_none() && !state.editing);
    }

    #[test]
    fn close_current_proceeds_immediately_when_nothing_is_dirty() {
        let mut state = State::blank();
        state.mode = Mode::Welcome;
        let _ = state.update(Message::MenuAction(MenuAction::CloseCurrent));
        assert!(state.menus.dialog.is_none());
        assert!(matches!(state.mode, Mode::Welcome));
    }

    #[test]
    fn quit_asks_before_discarding_a_dirty_buffer() {
        let (mut state, _dir) = editing_dirty_document();
        let _ = state.update(Message::MenuAction(MenuAction::Quit));
        assert!(matches!(
            state.menus.dialog,
            Some(Dialog::DiscardEditChanges)
        ));
        assert!(matches!(
            state.nav.pending_discard,
            Some(PendingDiscard::Quit)
        ));
    }

    #[test]
    fn window_close_requested_asks_before_discarding_a_dirty_buffer() {
        let (mut state, _dir) = editing_dirty_document();
        let _ = state.update(Message::WindowCloseRequested);
        assert!(matches!(
            state.menus.dialog,
            Some(Dialog::DiscardEditChanges)
        ));
        assert!(matches!(
            state.nav.pending_discard,
            Some(PendingDiscard::Quit)
        ));
    }
}
