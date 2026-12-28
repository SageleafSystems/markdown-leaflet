// SPDX-License-Identifier: GPL-3.0-or-later
//! Menus.

use crate::actions::MenuAction;
use crate::app::{Dialog, ErrorNotice, Message, PendingDiscard, State, detect_appearance};
use crate::config::{Config, ConfigError, ExternalLinkAction};
use crate::gutter::{GutterSide, RightTab};
use crate::ui::theme::Appearance;
use iced::Task;

impl State {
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
            MenuAction::About => self.open_dialog(Dialog::About),
            MenuAction::Shortcuts => self.open_dialog(Dialog::Shortcuts),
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
                self.close_active_tab()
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
            MenuAction::ToggleFrontmatter => {
                let shown = !self.config.preview.frontmatter;
                match Config::save_frontmatter(shown) {
                    Ok(()) => {
                        self.config.preview.frontmatter = shown;
                        self.error = None;
                    }
                    Err(error) => self.error = Some(ErrorNotice::new(error, None)),
                }
                Task::none()
            }
            MenuAction::ToggleLineNumbers => {
                let shown = !self.config.preview.line_numbers;
                match Config::save_line_numbers(shown) {
                    Ok(()) => {
                        self.config.preview.line_numbers = shown;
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
            MenuAction::ToggleDiffView => {
                if self.toggle_diff_view() {
                    self.refresh_diff_view()
                } else {
                    Task::none()
                }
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
                self.load_diagrams()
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
                self.load_diagrams()
            }
            MenuAction::ZoomOut => {
                self.zoom_out();
                self.load_diagrams()
            }
            MenuAction::ResetZoom => {
                self.reset_zoom();
                self.load_diagrams()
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
                self.load_diagrams()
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
    use crate::app::Mode;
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

    /// STORY-018.03 AC#5: closing the active tab switches to whichever tab `TabSet::close`
    /// leaves active, rather than always resetting to Welcome.
    #[test]
    fn close_current_switches_to_the_remaining_tab_instead_of_welcome() {
        let dir_a = crate::testutil::scratch_dir("menu-close-a");
        std::fs::write(dir_a.join("a.md"), "# a").unwrap();
        let dir_b = crate::testutil::scratch_dir("menu-close-b");
        std::fs::write(dir_b.join("b.md"), "# b").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir_a.to_path_buf(),
            files: vec![dir_a.join("a.md")],
            query: String::new(),
            selected: Document::open(dir_a.join("a.md")).ok(),
        };
        state.tabs.add(dir_a.to_path_buf());
        let _ = state.open_as_new_tab(dir_b.to_path_buf());
        state.mode = Mode::Folder {
            root: dir_b.to_path_buf(),
            files: vec![dir_b.join("b.md")],
            query: String::new(),
            selected: Document::open(dir_b.join("b.md")).ok(),
        };
        assert_eq!(state.tabs.len(), 2);
        assert_eq!(state.tabs.active_index(), Some(1));

        let _ = state.update(Message::MenuAction(MenuAction::CloseCurrent));
        assert_eq!(state.tabs.len(), 1, "the other tab stays open");
        assert_eq!(state.tabs.active_index(), Some(0));
        match &state.mode {
            Mode::Folder { root, .. } => assert_eq!(root, &dir_a.to_path_buf()),
            Mode::Welcome => panic!("the remaining tab should still be open, not Welcome"),
        }
    }

    /// STORY-018.03 AC#6: quitting with more than one dirty tab walks to each in turn, asking
    /// Save/Discard/Cancel for every one, instead of discarding every tab but the active one
    /// silently.
    #[test]
    fn quit_walks_through_every_dirty_tab_before_exiting() {
        let dir_a = crate::testutil::scratch_dir("menu-quit-walk-a");
        std::fs::write(dir_a.join("a.md"), "hello").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir_a.to_path_buf(),
            files: vec![dir_a.join("a.md")],
            query: String::new(),
            selected: Document::open(dir_a.join("a.md")).ok(),
        };
        state.tabs.add(dir_a.to_path_buf());
        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert('!'))));
        assert!(state.edit.as_ref().unwrap().is_dirty());

        let dir_b = crate::testutil::scratch_dir("menu-quit-walk-b");
        std::fs::write(dir_b.join("b.md"), "hello").unwrap();
        // Opening a new tab never prompts, even with the tab being left dirty (doc-008): it is
        // parked, not discarded.
        let _ = state.open_as_new_tab(dir_b.to_path_buf());
        state.mode = Mode::Folder {
            root: dir_b.to_path_buf(),
            files: vec![dir_b.join("b.md")],
            query: String::new(),
            selected: Document::open(dir_b.join("b.md")).ok(),
        };
        let _ = state.update(Message::StartEdit);
        let _ = state.update(Message::EditorAction(Action::Edit(Edit::Insert('!'))));
        assert!(state.edit.as_ref().unwrap().is_dirty());
        assert_eq!(state.tabs.active_index(), Some(1));

        // The active tab (1) is dirty, so the usual single-tab guard catches it first.
        let _ = state.update(Message::MenuAction(MenuAction::Quit));
        assert_eq!(state.menus.dialog, Some(Dialog::DiscardEditChanges));
        assert_eq!(state.nav.pending_discard, Some(PendingDiscard::Quit));
        assert_eq!(state.tabs.active_index(), Some(1));

        // Discarding tab 1's edit re-guards the quit (STORY-018.03 AC#6), which finds tab 0
        // still dirty, switches to it, and asks again -- rather than exiting with tab 0's edit
        // silently dropped.
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert_eq!(
            state.tabs.active_index(),
            Some(0),
            "walked to the other dirty tab"
        );
        assert_eq!(state.menus.dialog, Some(Dialog::DiscardEditChanges));
        assert_eq!(state.nav.pending_discard, Some(PendingDiscard::Quit));

        // Discarding tab 0's edit too leaves nothing dirty, so the quit finally proceeds.
        let _ = state.update(Message::ConfirmDiscardEdit);
        assert!(state.menus.dialog.is_none());
        assert!(!state.has_unsaved_edit());
    }
}
