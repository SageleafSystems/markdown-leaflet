// SPDX-License-Identifier: GPL-3.0-or-later
//! Keyboard shortcuts: translates an `iced` key press into a `keymap::Chord`,
//! resolves it against the active scopes, and dispatches the resulting
//! `Command`. The keymap table itself lives in `domain::keymap`; this module
//! is the only place an `iced` key is touched.

use super::focus::FocusDirection;
use crate::actions::MenuAction;
use crate::app::{FIND_INPUT, Message, Mode, PendingDiscard, SEARCH_INPUT, State};
use crate::domain::keymap::{self, Chord, Command, KeyName, Scope};
use crate::gutter::{GutterSide, LeftTab, RightTab};
use crate::platform::dialogs::{pick_file, pick_folder};
use crate::ui::locate_heading::{LineScroll, PageScroll};
use iced::Task;

/// Translates an `iced` key press into a chord the keymap understands, or
/// `None` for keys the keymap has no opinion about.
fn chord_from(key: &iced::keyboard::Key, modifiers: iced::keyboard::Modifiers) -> Option<Chord> {
    use iced::keyboard::Key;
    use iced::keyboard::key::Named;
    let key = match key.as_ref() {
        Key::Character(text) => KeyName::Char(text.chars().next()?.to_ascii_lowercase()),
        Key::Named(Named::ArrowUp) => KeyName::ArrowUp,
        Key::Named(Named::ArrowDown) => KeyName::ArrowDown,
        Key::Named(Named::ArrowLeft) => KeyName::ArrowLeft,
        Key::Named(Named::ArrowRight) => KeyName::ArrowRight,
        Key::Named(Named::Tab) => KeyName::Tab,
        Key::Named(Named::Escape) => KeyName::Escape,
        Key::Named(Named::Enter) => KeyName::Enter,
        Key::Named(Named::PageUp) => KeyName::PageUp,
        Key::Named(Named::PageDown) => KeyName::PageDown,
        Key::Named(Named::F2) => KeyName::F2,
        Key::Named(Named::F11) => KeyName::F11,
        Key::Named(Named::Insert) => KeyName::Insert,
        Key::Named(Named::Delete) => KeyName::Delete,
        Key::Named(Named::Backspace) => KeyName::Backspace,
        _ => return None,
    };
    Some(Chord {
        key,
        primary: modifiers.control() || modifiers.command(),
        shift: modifiers.shift(),
        alt: modifiers.alt(),
    })
}

/// Whether the platform's drag-copy modifier is held: Option on macOS (Finder's own convention —
/// Ctrl has no special meaning in a Finder drag), Ctrl elsewhere (STORY-074). This is the inverse
/// shape of [`chord_from`]'s `primary` (Ctrl/Cmd unified for a shortcut): here the two platforms
/// use genuinely different physical keys for the same drag gesture.
pub(crate) fn copy_modifier_held(modifiers: iced::keyboard::Modifiers) -> bool {
    #[cfg(target_os = "macos")]
    return modifiers.alt();
    #[cfg(not(target_os = "macos"))]
    modifiers.control()
}

impl State {
    pub(crate) fn update_keyboard(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::KeyPressed(key, modifiers, captured) => {
                // A nav drag (or a press still watching for the drag threshold) owns Escape
                // first, the same way a draft does below (STORY-074).
                if (self.nav.press.is_some() || self.nav.drag.is_some())
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    return self.update(Message::NavDragCancelled);
                }
                // A draft being named owns the keyboard: Escape discards it, and only Global
                // bindings (quit, open…) still act, so arrows and Tab stay in the field.
                let drafting = self.nav.draft.is_some();
                if drafting
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    return self.update(Message::NewItemCancel);
                }
                // The focused text editor captures Escape itself (to unfocus), so it never
                // reaches here as an uncaptured key the keymap could resolve; check for it
                // directly, the same way the draft above does. Rather than repeat
                // `input_scopes`'s dialog/menu/search/find ordering by hand (it kept drifting
                // out of sync as new overlapping surfaces were added), ask it directly: Edit is
                // innermost only when nothing above it claims the keyboard first.
                if matches!(
                    key.as_ref(),
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                ) && self.input_scopes().first() == Some(&Scope::Edit)
                {
                    return self.update(Message::ExitEdit);
                }
                let Some(chord) = chord_from(&key, modifiers) else {
                    return Task::none();
                };
                // A focused text input already claimed this exact key (arrows,
                // Ctrl+A/C, etc.); only Global bindings may still act on it.
                let dialog_open = self.active_dialog().is_some();
                let scopes = if (captured || drafting) && !dialog_open {
                    vec![Scope::Global]
                } else {
                    self.input_scopes()
                };
                let Some(command) = keymap::resolve(&scopes, chord) else {
                    return Task::none();
                };
                // A focused field that took Enter or an arrow has used it.
                if captured
                    && matches!(
                        command,
                        Command::DialogDefaultAction
                            | Command::DialogArrowPrevious
                            | Command::DialogArrowNext
                            | Command::DialogUp
                            | Command::DialogDown
                    )
                {
                    return Task::none();
                }
                // Fullscreen keeps plain Page keys on the document, as a reading surface.
                if command == Command::CycleRightTab && self.fullscreen {
                    return iced::advanced::widget::operate(match chord.key {
                        KeyName::PageUp => PageScroll::up(),
                        KeyName::PageDown => PageScroll::down(),
                        _ => unreachable!("right-tab cycling only binds Page keys"),
                    })
                    .discard();
                }
                self.run_command(command)
            }
            Message::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers;
                Task::none()
            }
            _ => unreachable!("keyboard messages are routed by State::update"),
        }
    }

    /// The file or folder the nav highlights, for F2 and Delete; nothing while a menu or dialog
    /// is up, which owns the keyboard.
    fn keyboard_nav_target(&self) -> Option<std::path::PathBuf> {
        if self.active_dialog().is_some()
            || self.menu_open()
            || !self.left_tab_visible(LeftTab::Files)
        {
            return None;
        }
        self.visible_files_target()
    }

    pub(crate) fn left_tab_visible(&self, tab: LeftTab) -> bool {
        self.gutters.left_tab == tab && self.layout_plan().shows(GutterSide::Left)
    }

    fn run_command(&mut self, command: Command) -> Task<Message> {
        match command {
            Command::OpenFile => Task::perform(pick_file(), Message::FileOpened),
            Command::OpenFolder => {
                Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
            }
            Command::OpenFolderInNewTab => Task::perform(
                pick_folder(self.config.clone()),
                Message::FolderOpenedInNewTab,
            ),
            Command::NextFolderTab => self.switch_to_next_tab(),
            Command::PreviousFolderTab => self.switch_to_previous_tab(),
            Command::CloseCurrent => self.update(Message::MenuAction(MenuAction::CloseCurrent)),
            Command::Print => self.update(Message::MenuAction(MenuAction::Print)),
            Command::Quit => self
                .guard_dirty_action(PendingDiscard::Quit)
                .unwrap_or_else(iced::exit),
            Command::ToggleFiles => self.update(Message::TogglePanel(GutterSide::Left)),
            Command::ToggleRightGutter => self.update(Message::TogglePanel(GutterSide::Right)),
            Command::ShowOutline => self.update(Message::SelectRightTab(RightTab::Outline)),
            Command::ToggleMinimap => self.update(Message::MenuAction(MenuAction::ToggleMinimap)),
            Command::ToggleFrontmatter => {
                self.update(Message::MenuAction(MenuAction::ToggleFrontmatter))
            }
            Command::ToggleReadingLayout => {
                if let Some(uri) = self.focused_link() {
                    self.update(Message::LinkClicked(uri))
                } else if self.left_tab_visible(LeftTab::Recent) {
                    let selected = self
                        .nav
                        .recent_cursor
                        .as_ref()
                        .and_then(|path| self.recents.iter().find(|item| &item.path == path))
                        .cloned();
                    if let Some(item) = selected {
                        self.update(Message::ActivateRecent(item))
                    } else {
                        self.update(Message::ToggleReadingLayout)
                    }
                } else {
                    self.update(Message::ToggleReadingLayout)
                }
            }
            Command::ToggleFullscreen => self.update(Message::ToggleFullscreen),
            Command::ToggleSourceView => {
                self.update(Message::MenuAction(MenuAction::ToggleSourceView))
            }
            Command::ShowDetails => self.update(Message::SelectRightTab(RightTab::Details)),
            Command::DialogFocusNext | Command::DialogArrowNext => self.dialog_focus_move(1),
            Command::DialogFocusPrevious | Command::DialogArrowPrevious => {
                self.dialog_focus_move(-1)
            }
            Command::DialogDefaultAction => self.dialog_default_action(),
            Command::DialogUp => self.dialog_vertical(-1),
            Command::DialogDown => self.dialog_vertical(1),
            Command::DialogPageUp => self.dialog_page(-1),
            Command::DialogPageDown => self.dialog_page(1),
            Command::CycleRightTab => {
                if !matches!(self.mode, Mode::Folder { .. }) {
                    return Task::none();
                }
                let next = match self.gutters.right_tab {
                    RightTab::Outline => RightTab::Details,
                    RightTab::Details => RightTab::Outline,
                };
                self.update(Message::SelectRightTab(next))
            }
            Command::CycleLeftTab => {
                if !matches!(self.mode, Mode::Folder { .. }) {
                    return Task::none();
                }
                let next = match self.gutters.left_tab {
                    LeftTab::Files => LeftTab::Recent,
                    LeftTab::Recent => LeftTab::Files,
                };
                self.update(Message::SelectLeftTab(next))
            }
            Command::ShowShortcuts => self.update(Message::MenuAction(MenuAction::Shortcuts)),
            Command::ReloadTheme => self.update(Message::MenuAction(MenuAction::ReloadTheme)),
            Command::FindInDocument => {
                if self.current_document().is_none() {
                    return Task::none();
                }
                self.find.visible = true;
                iced::widget::operation::focus(FIND_INPUT)
            }
            Command::FindNext => self.update(Message::FindNext),
            Command::FindPrevious => self.update(Message::FindPrevious),
            Command::CloseFind => self.update(Message::CloseFind),
            Command::ClearSearch => match &self.mode {
                Mode::Folder { query, .. } if !query.is_empty() => {
                    self.update(Message::SearchCleared)
                }
                _ => Task::none(),
            },
            Command::FocusFolderSearch => {
                if !matches!(self.mode, Mode::Folder { .. }) {
                    return Task::none();
                }
                self.gutters.left_tab = LeftTab::Files;
                self.gutters.reveal(GutterSide::Left);
                iced::widget::operation::focus(SEARCH_INPUT)
            }
            Command::NavUp | Command::NavDown => {
                let direction = if command == Command::NavUp { -1 } else { 1 };
                if self.fullscreen && self.current_document().is_some() {
                    iced::advanced::widget::operate(if direction < 0 {
                        LineScroll::up()
                    } else {
                        LineScroll::down()
                    })
                    .discard()
                } else if self.left_tab_visible(LeftTab::Recent) {
                    self.move_recent_selection(direction)
                } else if self.left_tab_visible(LeftTab::Files) {
                    self.move_nav_selection(direction)
                } else {
                    Task::none()
                }
            }
            Command::NavExpand | Command::NavCollapse => {
                if self.left_tab_visible(LeftTab::Files) {
                    self.navigate_folder(command == Command::NavExpand)
                } else {
                    Task::none()
                }
            }
            Command::NavToggleFolder => {
                if self.left_tab_visible(LeftTab::Files) {
                    self.toggle_nav_folder()
                        .unwrap_or_else(|| self.focus_document(FocusDirection::Next))
                } else {
                    self.focus_document(FocusDirection::Next)
                }
            }
            Command::FocusPreviousTarget => self.focus_document(FocusDirection::Previous),
            Command::Copy => {
                if self.selected_text().is_some() {
                    self.update(Message::CopySelection)
                } else {
                    Task::none()
                }
            }
            Command::SelectAll => {
                if self.leaves.is_empty() && !self.showing_editor() {
                    Task::none()
                } else {
                    self.update(Message::SelectAll)
                }
            }
            Command::FindSelection => {
                if self.selected_text().is_some() {
                    self.update(Message::FindSelection)
                } else {
                    Task::none()
                }
            }
            Command::RenameItem => match self.keyboard_nav_target() {
                Some(path) => self.update(Message::RenameItem(path)),
                None => Task::none(),
            },
            Command::DeleteItem => match self.keyboard_nav_target() {
                Some(path) => self.update(Message::DeleteItem(path)),
                None => Task::none(),
            },
            // Mirrors the toolbar's own new_item_button() guard: no folder, nothing to do.
            Command::NewMarkdownFile => match self.root() {
                Some(root) => self.update(Message::NewMarkdownFile(root.to_path_buf())),
                None => Task::none(),
            },
            Command::HistoryBack => self.update(Message::HistoryBack),
            Command::HistoryForward => self.update(Message::HistoryForward),
            Command::ScrollPageUp => iced::advanced::widget::operate(PageScroll::up()).discard(),
            Command::ScrollPageDown => {
                iced::advanced::widget::operate(PageScroll::down()).discard()
            }
            Command::ScrollLineUp => iced::advanced::widget::operate(LineScroll::up()).discard(),
            Command::ScrollLineDown => {
                iced::advanced::widget::operate(LineScroll::down()).discard()
            }
            Command::ZoomIn => self.update(Message::MenuAction(MenuAction::ZoomIn)),
            Command::ZoomOut => self.update(Message::MenuAction(MenuAction::ZoomOut)),
            Command::ZoomReset => self.update(Message::MenuAction(MenuAction::ResetZoom)),
            Command::Dismiss => self.dismiss_topmost(),
            Command::StartEdit => self.update(Message::StartEdit),
            Command::ExitEdit => self.update(Message::ExitEdit),
            // Bound to both Edit and Dialog scope (STORY-082.01); outside the one dialog that
            // has something to save, there's nothing for the chord to do.
            Command::SaveEdit => match self.active_dialog() {
                None | Some(crate::app::Dialog::DiscardEditChanges) => {
                    self.update(Message::SaveEdit)
                }
                Some(_) => Task::none(),
            },
            Command::UndoEdit => self.update(Message::UndoEdit),
            Command::RedoEdit => self.update(Message::RedoEdit),
            Command::Noop => Task::none(),
        }
    }

    /// Closes whichever of the context menu, the in-window/native menu, the
    /// dialog, or a leftover selection is topmost, in that order — the same
    /// cascade Escape has always followed.
    fn dismiss_topmost(&mut self) -> Task<Message> {
        if self.menus.context.is_some() {
            return self.update(Message::DismissContextMenu);
        }
        #[cfg(not(target_os = "macos"))]
        if self.menus.active.is_some() || self.menus.recent_open {
            self.menus.active = None;
            self.menus.recent_open = false;
            return Task::none();
        }
        if self.menus.dialog.is_some() {
            return self.close_dialog();
        }
        if self.selection.is_some() {
            return self.update(Message::SelectionCleared);
        }
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use crate::app::Mode;
    use crate::app::{ContextTarget, Message, State};
    use crate::domain::recent::RecentItem;
    use crate::domain::selection::BlockId;
    use crate::domain::workspace::OpenRequest;
    use crate::gutter::{GutterSide, LeftTab, RightTab};
    use iced::keyboard::{Key, Modifiers, key::Named};

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_copy_modifier_is_ctrl_off_macos() {
        assert!(!super::copy_modifier_held(Modifiers::empty()));
        assert!(super::copy_modifier_held(Modifiers::CTRL));
        assert!(!super::copy_modifier_held(Modifiers::ALT));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_copy_modifier_is_option_on_macos() {
        assert!(!super::copy_modifier_held(Modifiers::empty()));
        assert!(super::copy_modifier_held(Modifiers::ALT));
        assert!(!super::copy_modifier_held(Modifiers::CTRL));
    }

    #[test]
    fn escape_cancels_a_nav_press_or_drag_before_anything_else() {
        let mut state = State::blank();
        state.nav.press = Some(crate::app::NavPress {
            source: "/notes/a.md".into(),
            origin: iced::Point::ORIGIN,
        });
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::empty(),
            false,
        );
        assert!(state.nav.press.is_none());

        state.nav.drag = Some(crate::app::NavDrag {
            source: "/notes/a.md".into(),
            hover: Some("/notes/sub".into()),
            hover_since: Some(std::time::Instant::now()),
        });
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::empty(),
            false,
        );
        assert!(state.nav.drag.is_none());
    }

    fn with_text() -> State {
        let mut state = State::blank();
        state.leaves = vec![
            (BlockId { item: 0, leaf: 0 }, "Title".into()),
            (BlockId { item: 1, leaf: 0 }, "Body text".into()),
        ];
        state
    }

    fn press(state: &mut State, key: Key, modifiers: Modifiers, captured: bool) {
        let _ = state.update(Message::KeyPressed(key, modifiers, captured));
    }

    fn browsing() -> State {
        let mut state = State::blank();
        state.mode = crate::app::Mode::Folder {
            root: "/notes".into(),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        state.tabs.add("/notes".into());
        state.nav.history.visit("/notes/a.md".into());
        state.nav.history.visit("/notes/b.md".into());
        state
    }

    fn browsing_with_recents() -> State {
        let mut state = browsing();
        if let crate::app::Mode::Folder { files, .. } = &mut state.mode {
            *files = vec!["/notes/a.md".into(), "/notes/b.md".into()];
        }
        state.nav.cursor = Some("/notes/a.md".into());
        state.recents = ["/older", "/middle", "/newer"]
            .into_iter()
            .map(|path| RecentItem::folder(path.into(), None))
            .collect();
        state
    }

    fn cycle_left_tab(state: &mut State) {
        press(
            state,
            Key::Named(Named::PageDown),
            Modifiers::CTRL | Modifiers::SHIFT,
            false,
        );
    }

    #[test]
    fn folder_search_shortcut_switches_recent_to_matching_files() {
        let mut state = browsing_with_recents();
        cycle_left_tab(&mut state);
        press(
            &mut state,
            Key::Character("f".into()),
            Modifiers::CTRL | Modifiers::SHIFT,
            false,
        );
        assert_eq!(state.gutters.left_tab, LeftTab::Files);
        assert!(state.layout_plan().shows(GutterSide::Left));

        let _ = state.update(Message::SearchChanged("b".into()));
        let Mode::Folder {
            root, files, query, ..
        } = &state.mode
        else {
            panic!("folder mode");
        };
        assert_eq!(query, "b");
        assert_eq!(state.visible_matches(root, files, query), vec![&files[1]]);
        assert_eq!(state.gutters.left_tab, LeftTab::Files);
    }

    #[test]
    fn recent_arrows_and_enter_open_the_highlighted_entry() {
        let mut state = browsing_with_recents();
        cycle_left_tab(&mut state);
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
        assert_eq!(state.nav.recent_cursor.as_deref(), Some("/older".as_ref()));

        press(
            &mut state,
            Key::Named(Named::ArrowDown),
            Modifiers::empty(),
            false,
        );
        assert_eq!(state.nav.recent_cursor.as_deref(), Some("/middle".as_ref()));
        assert_eq!(state.nav.cursor.as_deref(), Some("/notes/a.md".as_ref()));
        press(
            &mut state,
            Key::Named(Named::ArrowUp),
            Modifiers::empty(),
            false,
        );
        assert_eq!(state.nav.recent_cursor.as_deref(), Some("/older".as_ref()));
        press(
            &mut state,
            Key::Named(Named::ArrowDown),
            Modifiers::empty(),
            false,
        );
        // "/middle" is a different tab's folder than "/notes", and has no tab of its own yet, so
        // Enter opens it in a new tab at once (STORY-018.03 AC#4) -- no confirmation dialog.
        press(
            &mut state,
            Key::Named(Named::Enter),
            Modifiers::empty(),
            false,
        );
        assert!(state.menus.dialog.is_none());
        assert_eq!(
            state.nav.opening,
            Some(OpenRequest::folder("/middle".into(), None))
        );
        assert!(state.edit.is_none());
        assert_eq!(state.tabs.len(), 2);
        assert_eq!(state.tabs.active_index(), Some(1));
    }

    #[test]
    fn switching_tabs_keeps_each_cursor_and_blocks_hidden_file_actions() {
        let mut state = browsing_with_recents();
        let files_generation = state.nav.generation;
        cycle_left_tab(&mut state);
        press(
            &mut state,
            Key::Named(Named::ArrowDown),
            Modifiers::empty(),
            false,
        );
        press(&mut state, Key::Named(Named::F2), Modifiers::empty(), false);
        press(
            &mut state,
            Key::Named(Named::Delete),
            Modifiers::empty(),
            false,
        );
        assert!(state.nav.draft.is_none());
        assert!(state.menus.dialog.is_none());
        // A Files selection queued before the tab switch must not open behind Recent.
        let _ = state.update(Message::NavCommit(files_generation, "/notes/a.md".into()));
        assert!(state.nav.opening.is_none());

        cycle_left_tab(&mut state);
        assert_eq!(state.gutters.left_tab, LeftTab::Files);
        assert_eq!(state.nav.cursor.as_deref(), Some("/notes/a.md".as_ref()));
        press(
            &mut state,
            Key::Named(Named::ArrowDown),
            Modifiers::empty(),
            false,
        );
        assert_eq!(state.nav.cursor.as_deref(), Some("/notes/b.md".as_ref()));
        assert_eq!(state.nav.recent_cursor.as_deref(), Some("/middle".as_ref()));
        cycle_left_tab(&mut state);
        assert_eq!(state.nav.recent_cursor.as_deref(), Some("/middle".as_ref()));
        let _ = state.update(Message::NavCommit(files_generation, "/notes/a.md".into()));
        assert!(state.nav.opening.is_none());
    }

    #[test]
    fn file_actions_require_a_visible_files_row() {
        let mut state = browsing_with_recents();
        state.nav.cursor = Some("/notes/hidden.md".into());
        press(&mut state, Key::Named(Named::F2), Modifiers::empty(), false);
        press(
            &mut state,
            Key::Named(Named::Delete),
            Modifiers::empty(),
            false,
        );
        assert!(state.nav.draft.is_none());
        assert!(state.menus.dialog.is_none());
        state.nav.cursor = Some("/notes/a.md".into());
        state.gutters.sidebar_visible = false;
        press(&mut state, Key::Named(Named::F2), Modifiers::empty(), false);
        press(
            &mut state,
            Key::Named(Named::Delete),
            Modifiers::empty(),
            false,
        );
        assert!(state.nav.draft.is_none());
        assert!(state.menus.dialog.is_none());
    }

    #[test]
    fn alt_arrows_step_through_history() {
        let mut state = browsing();
        press(
            &mut state,
            Key::Named(Named::ArrowRight),
            Modifiers::ALT,
            false,
        );
        assert_eq!(state.nav.history_target, None, "nothing ahead yet");
        press(
            &mut state,
            Key::Named(Named::ArrowLeft),
            Modifiers::ALT,
            false,
        );
        assert_eq!(state.nav.history_target, Some(0));
        assert_eq!(state.nav.cursor.as_deref(), Some("/notes/a.md".as_ref()));
    }

    #[test]
    fn alt_arrows_leave_a_focused_text_box_alone() {
        let mut state = browsing();
        press(
            &mut state,
            Key::Named(Named::ArrowLeft),
            Modifiers::ALT,
            true,
        );
        assert_eq!(state.nav.history_target, None);
    }

    /// End-to-end through `KeyPressed`: Tab falls through to focus cycling (issue #116) when
    /// the nav cursor isn't on a folder — here, because nothing is browsing the nav at all.
    #[test]
    fn tab_focuses_the_document_when_the_nav_has_nothing_to_fold() {
        let mut state = with_text();
        state.focus_targets = vec![
            crate::domain::focus::Target::Item(0),
            crate::domain::focus::Target::Item(1),
        ];
        press(
            &mut state,
            Key::Named(Named::Tab),
            Modifiers::empty(),
            false,
        );
        assert_eq!(state.focused, Some(0));
        press(
            &mut state,
            Key::Named(Named::Tab),
            Modifiers::empty(),
            false,
        );
        assert_eq!(state.focused, Some(1));
        press(&mut state, Key::Named(Named::Tab), Modifiers::SHIFT, false);
        assert_eq!(state.focused, Some(0), "Shift+Tab moves the other way");
    }

    #[test]
    fn ctrl_a_selects_the_whole_preview() {
        let mut state = with_text();
        press(
            &mut state,
            Key::Character("a".into()),
            Modifiers::CTRL,
            false,
        );
        assert_eq!(state.selected_text().as_deref(), Some("Title\n\nBody text"));
    }

    #[test]
    fn shortcuts_leave_a_focused_text_box_alone() {
        let mut state = with_text();
        press(
            &mut state,
            Key::Character("a".into()),
            Modifiers::CTRL,
            true,
        );
        assert!(state.selection.is_none());
    }

    #[test]
    fn escape_closes_the_context_menu_before_clearing_the_selection() {
        let mut state = with_text();
        let _ = state.update(Message::SelectAll);
        let _ = state.update(Message::OpenContextMenu(
            ContextTarget::Preview,
            iced::Point::ORIGIN,
        ));
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::empty(),
            false,
        );
        assert!(state.menus.context.is_none());
        assert!(state.selection.is_some());
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::empty(),
            false,
        );
        assert!(state.selection.is_none());
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn app_and_recent_menus_contain_navigation_until_escape() {
        use crate::app::AppMenu;

        for recent_open in [false, true] {
            let mut state = browsing_with_recents();
            let cursor = state.nav.cursor.clone();
            let _ = state.update(Message::ToggleMenu(AppMenu::File));
            if recent_open {
                let _ = state.update(Message::OpenRecentMenu);
            }
            for key in [
                Named::ArrowDown,
                Named::ArrowUp,
                Named::Enter,
                Named::F2,
                Named::Delete,
            ] {
                press(&mut state, Key::Named(key), Modifiers::empty(), false);
            }
            assert_eq!(state.nav.cursor, cursor);
            assert!(state.edit.is_none());
            assert!(state.menus.dialog.is_none());

            press(
                &mut state,
                Key::Named(Named::Escape),
                Modifiers::empty(),
                false,
            );
            assert!(!state.menu_open());
            press(
                &mut state,
                Key::Named(Named::ArrowDown),
                Modifiers::empty(),
                false,
            );
            assert_ne!(state.nav.cursor, cursor);
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn global_shortcuts_remain_available_with_a_menu_open() {
        use crate::app::AppMenu;

        let mut state = browsing();
        let _ = state.update(Message::ToggleMenu(AppMenu::File));
        assert!(state.menu_open());
        press(
            &mut state,
            Key::Character("/".into()),
            Modifiers::CTRL,
            false,
        );
        assert!(matches!(
            state.menus.dialog,
            Some(crate::app::Dialog::Shortcuts)
        ));
    }

    #[test]
    fn shift_click_extends_from_the_anchor_in_either_direction() {
        let mut state = with_text();
        let body = BlockId { item: 1, leaf: 0 };
        let _ = state.update(Message::SelectionStarted(body, 4));
        let _ = state.update(Message::SelectionEnded);
        let _ = state.update(Message::SelectionExtendedTo(body, 9));
        assert_eq!(state.selected_text().as_deref(), Some(" text"));
        let _ = state.update(Message::SelectionExtendedTo(
            BlockId { item: 0, leaf: 0 },
            2,
        ));
        assert_eq!(state.selected_text().as_deref(), Some("tle\n\nBody"));
    }

    #[test]
    fn ctrl_alt_b_toggles_the_right_gutter() {
        let mut state = browsing();
        assert!(!state.gutters.inspector_visible);
        press(
            &mut state,
            Key::Character("b".into()),
            Modifiers::CTRL | Modifiers::ALT,
            false,
        );
        assert!(state.gutters.inspector_visible);
    }

    #[test]
    fn ctrl_alt_1_shows_the_outline() {
        let mut state = browsing();
        state.gutters.right_tab = RightTab::Details;
        press(
            &mut state,
            Key::Character("1".into()),
            Modifiers::CTRL | Modifiers::ALT,
            false,
        );
        assert_eq!(state.gutters.right_tab, RightTab::Outline);
        assert!(state.gutters.inspector_visible);
    }

    #[test]
    fn ctrl_shift_page_down_cycles_the_left_tab() {
        let mut state = browsing();
        assert_eq!(state.gutters.left_tab, LeftTab::Files);
        press(
            &mut state,
            Key::Named(Named::PageDown),
            Modifiers::CTRL | Modifiers::SHIFT,
            false,
        );
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
        assert!(state.gutters.sidebar_visible);
        press(
            &mut state,
            Key::Named(Named::PageDown),
            Modifiers::CTRL | Modifiers::SHIFT,
            false,
        );
        assert_eq!(state.gutters.left_tab, LeftTab::Files);
    }

    #[test]
    fn ctrl_slash_opens_the_shortcuts_dialog() {
        let mut state = State::blank();
        press(
            &mut state,
            Key::Character("/".into()),
            Modifiers::CTRL,
            false,
        );
        assert!(matches!(
            state.menus.dialog,
            Some(crate::app::Dialog::Shortcuts)
        ));
    }

    #[test]
    fn closing_a_dialog_returns_focus_to_the_search_it_interrupted() {
        let mut state = State::blank();
        state.search_focused = true;
        let _ = state.open_dialog(crate::app::Dialog::About);
        assert!(state.dialog_restores_search);
        let _ = state.close_dialog();
        assert!(state.menus.dialog.is_none() && !state.dialog_restores_search);
        // Without prior focus there is nothing to restore.
        state.search_focused = false;
        let _ = state.open_dialog(crate::app::Dialog::About);
        assert!(!state.dialog_restores_search);
    }

    #[test]
    fn plain_page_keys_cycle_and_reveal_the_right_tab_in_folder_mode() {
        let mut state = browsing();
        let before = state.gutters.right_tab;
        state.gutters.inspector_visible = false;
        press(
            &mut state,
            Key::Named(Named::PageUp),
            Modifiers::default(),
            false,
        );
        assert_ne!(state.gutters.right_tab, before);
        assert!(state.gutters.inspector_visible);
        press(
            &mut state,
            Key::Named(Named::PageDown),
            Modifiers::default(),
            false,
        );
        assert_eq!(state.gutters.right_tab, before);
    }

    #[test]
    fn plain_page_up_does_nothing_outside_folder_mode() {
        let mut state = State::blank();
        let before = state.gutters.right_tab;
        press(
            &mut state,
            Key::Named(Named::PageUp),
            Modifiers::default(),
            false,
        );
        assert_eq!(state.gutters.right_tab, before);
    }

    #[test]
    fn plain_page_keys_keep_the_right_gutter_hidden_in_fullscreen() {
        let mut state = browsing();
        state.fullscreen = true;
        state.gutters.inspector_visible = false;
        for key in [Named::PageUp, Named::PageDown] {
            press(&mut state, Key::Named(key), Modifiers::default(), false);
            assert_eq!(state.gutters.right_tab, RightTab::Outline);
            assert!(!state.gutters.inspector_visible);
        }
    }

    #[test]
    fn escape_in_a_focused_search_clears_it_and_otherwise_does_nothing_itself() {
        let mut state = browsing();
        state.search_focused = true;
        assert_eq!(
            state.input_scopes().first(),
            Some(&crate::domain::keymap::Scope::Search)
        );
        let _ = state.update(Message::SearchChanged("abc".into()));
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::default(),
            false,
        );
        let crate::app::Mode::Folder { query, .. } = &state.mode else {
            panic!("folder mode");
        };
        assert!(query.is_empty(), "the first Escape clears the text");
        // With nothing to clear, the keymap leaves Escape to the field, which blurs itself.
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::default(),
            false,
        );
        assert!(
            state.search_focused,
            "the app does not blur it behind the field's back"
        );
    }

    /// A document with one link, open and with the Tab ring already on it — the state after
    /// cycling focus onto it, without going through rendering to get there — plus a handle to
    /// read what its opener was asked to do.
    fn with_focused_link() -> (
        State,
        crate::testutil::ScratchDir,
        crate::testutil::RecordingOpener,
    ) {
        let dir = crate::testutil::scratch_dir("keyboard-link-focus");
        std::fs::write(
            dir.join("a.md"),
            "See [a link](https://example.com) for more.",
        )
        .unwrap();
        let mut state = State::blank();
        state.mode = crate::app::Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![dir.join("a.md")],
            query: String::new(),
            selected: crate::domain::document::Document::open(dir.join("a.md")).ok(),
        };
        state.refresh_selection();
        let opener = crate::testutil::RecordingOpener::default();
        state.opener = Box::new(opener.clone());
        let _ = state.focus_document(super::FocusDirection::Next);
        (state, dir, opener)
    }

    /// Enter on a Tab-focused link (issue #118) opens it exactly as a click on it already does
    /// (`Message::LinkClicked`), instead of toggling the reading layout.
    #[test]
    fn enter_on_a_focused_link_opens_it_like_a_click_would() {
        let (mut state, _dir, opener) = with_focused_link();
        assert_eq!(
            state.focus_targets,
            vec![crate::domain::focus::Target::Link { item: 0, nth: 0 }],
        );
        assert_eq!(state.focused, Some(0));
        press(
            &mut state,
            Key::Named(Named::Enter),
            Modifiers::empty(),
            false,
        );
        assert_eq!(
            opener.calls(),
            vec![crate::testutil::OpenerCall::Link(
                "https://example.com".into()
            )]
        );
        assert!(state.edit.is_none(), "Enter must not also toggle editing");
    }

    #[test]
    fn focused_document_link_takes_enter_over_a_recent_selection() {
        let (mut state, dir, opener) = with_focused_link();
        state.recents = vec![RecentItem::folder(dir.to_path_buf(), None)];
        cycle_left_tab(&mut state);
        assert_eq!(state.gutters.left_tab, LeftTab::Recent);
        press(
            &mut state,
            Key::Named(Named::Enter),
            Modifiers::empty(),
            false,
        );
        assert_eq!(
            opener.calls(),
            vec![crate::testutil::OpenerCall::Link(
                "https://example.com".into()
            )]
        );
        assert!(state.nav.opening.is_none());
    }

    /// With nothing focused, Enter toggles the temporary reading layout and E starts editing.
    #[test]
    fn enter_with_no_link_focused_toggles_layout_and_e_starts_edit() {
        let dir = crate::testutil::scratch_dir("keyboard-no-link-focus");
        std::fs::write(dir.join("a.md"), "# Title\n\nJust text.").unwrap();
        let mut state = State::blank();
        state.mode = crate::app::Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![dir.join("a.md")],
            query: String::new(),
            selected: crate::domain::document::Document::open(dir.join("a.md")).ok(),
        };
        state.refresh_selection();
        press(
            &mut state,
            Key::Named(Named::Enter),
            Modifiers::empty(),
            false,
        );
        assert!(state.reading_layout.is_some());
        assert!(state.edit.is_none());
        press(
            &mut state,
            Key::Character("e".into()),
            Modifiers::empty(),
            false,
        );
        assert!(state.edit.is_some());
    }

    fn editing_document() -> (State, crate::testutil::ScratchDir) {
        let dir = crate::testutil::scratch_dir("keyboard-editing");
        std::fs::write(dir.join("a.md"), "hello").unwrap();
        let mut state = State::blank();
        state.mode = crate::app::Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![dir.join("a.md")],
            query: String::new(),
            selected: crate::domain::document::Document::open(dir.join("a.md")).ok(),
        };
        let _ = state.update(Message::StartEdit);
        assert!(state.editing && !state.edit.as_ref().unwrap().is_dirty());
        (state, dir)
    }

    /// A document open in Edit mode, with a dirty buffer — the state the discard-changes
    /// dialog's guard puts the app in.
    fn editing_dirty_document() -> (State, crate::testutil::ScratchDir) {
        let (mut state, dir) = editing_document();
        let _ = state.update(Message::EditorAction(
            iced::widget::text_editor::Action::Edit(iced::widget::text_editor::Edit::Insert('!')),
        ));
        assert!(state.editing && state.edit.as_ref().unwrap().is_dirty());
        (state, dir)
    }

    /// An open menu outranks the editor for Escape too, same as search and Find — covering the
    /// combination the `input_scopes().first()` refactor must still get right.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn escape_closes_a_menu_before_leaving_the_editor() {
        use crate::app::AppMenu;

        let (mut state, _dir) = editing_document();
        let _ = state.update(Message::ToggleMenu(AppMenu::File));
        assert!(state.menu_open());

        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::empty(),
            false,
        );
        assert!(!state.menu_open());
        assert!(state.editing, "Escape closed the menu, not the editor");
    }

    #[test]
    fn escape_clears_search_before_leaving_clean_or_dirty_editor() {
        for (mut state, _dir) in [editing_document(), editing_dirty_document()] {
            let dirty = state.edit.as_ref().unwrap().is_dirty();
            state.search_focused = true;
            let _ = state.update(Message::SearchChanged("a".into()));

            press(
                &mut state,
                Key::Named(Named::Escape),
                Modifiers::empty(),
                false,
            );

            assert!(matches!(&state.mode, Mode::Folder { query, .. } if query.is_empty()));
            assert!(state.search_focused);
            assert!(state.editing);
            assert_eq!(state.edit.as_ref().unwrap().is_dirty(), dirty);
            assert!(state.menus.dialog.is_none());

            press(
                &mut state,
                Key::Named(Named::Escape),
                Modifiers::empty(),
                false,
            );
            assert!(
                state.editing,
                "empty search still owns Escape until it blurs"
            );
            state.search_focused = false;
            press(
                &mut state,
                Key::Named(Named::Escape),
                Modifiers::empty(),
                false,
            );
            assert_eq!(state.editing, dirty);
            assert_eq!(state.menus.dialog.is_some(), dirty);
        }
    }

    #[test]
    fn escape_closes_find_before_leaving_clean_or_dirty_editor() {
        for (mut state, _dir) in [editing_document(), editing_dirty_document()] {
            let dirty = state.edit.as_ref().unwrap().is_dirty();
            state.find.visible = true;

            press(
                &mut state,
                Key::Named(Named::Escape),
                Modifiers::empty(),
                false,
            );

            assert!(!state.find.visible);
            assert!(state.editing);
            assert_eq!(state.edit.as_ref().unwrap().is_dirty(), dirty);
            assert!(state.menus.dialog.is_none());

            press(
                &mut state,
                Key::Named(Named::Escape),
                Modifiers::empty(),
                false,
            );
            assert_eq!(state.editing, dirty);
            assert_eq!(state.menus.dialog.is_some(), dirty);
        }
    }

    #[test]
    fn escape_prompts_before_leaving_a_dirty_editor() {
        let (mut state, _dir) = editing_dirty_document();
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::empty(),
            false,
        );
        assert!(state.editing);
        assert!(matches!(
            state.menus.dialog,
            Some(crate::app::Dialog::DiscardEditChanges)
        ));
        assert!(matches!(
            state.nav.pending_discard,
            Some(crate::app::PendingDiscard::ExitEdit)
        ));
        let _ = state.update(Message::CancelDiscardEdit);
        assert!(state.editing);
        assert!(
            state
                .edit
                .as_ref()
                .is_some_and(crate::domain::edit::EditSession::is_dirty)
        );
    }

    #[test]
    fn escape_closes_the_discard_dialog_instead_of_exiting_edit_mode() {
        let (mut state, dir) = editing_dirty_document();
        let _ = state.update(Message::FileSelected(dir.join("other.md")));
        assert!(
            matches!(
                state.menus.dialog,
                Some(crate::app::Dialog::DiscardEditChanges)
            ),
            "a different file while dirty opens the discard dialog"
        );
        press(
            &mut state,
            Key::Named(Named::Escape),
            Modifiers::empty(),
            false,
        );
        assert!(
            state.editing,
            "Escape must close the dialog, not silently exit edit mode out from under it"
        );
        assert!(state.menus.dialog.is_none(), "the dialog itself closes");
        assert!(
            state.nav.pending_discard.is_none(),
            "the deferred navigation is dropped, same as Cancel"
        );
    }

    #[test]
    fn tab_cycles_the_discard_dialogs_buttons_and_enter_activates_the_highlighted_one() {
        let (mut state, dir) = editing_dirty_document();
        let _ = state.update(Message::FileSelected(dir.join("other.md")));
        assert_eq!(
            state.dialog_control(),
            Some(crate::app::Control::Save),
            "Save is the default before any Tab press (STORY-082.02): it's the one outcome \
             here that can never lose data"
        );
        press(
            &mut state,
            Key::Named(Named::Tab),
            Modifiers::empty(),
            false,
        );
        assert_eq!(state.dialog_control(), Some(crate::app::Control::Discard));
        press(
            &mut state,
            Key::Named(Named::Tab),
            Modifiers::empty(),
            false,
        );
        assert_eq!(state.dialog_control(), Some(crate::app::Control::Cancel));
        press(&mut state, Key::Named(Named::Tab), Modifiers::SHIFT, false);
        assert_eq!(
            state.dialog_control(),
            Some(crate::app::Control::Discard),
            "Shift+Tab cycles the other way"
        );
        press(&mut state, Key::Named(Named::Tab), Modifiers::SHIFT, false);
        assert_eq!(state.dialog_control(), Some(crate::app::Control::Save));
        press(
            &mut state,
            Key::Named(Named::Enter),
            Modifiers::empty(),
            false,
        );
        assert!(state.nav.write_in_flight, "Enter activated Save");
    }
}
