// SPDX-License-Identifier: GPL-3.0-or-later
use crate::actions::MenuAction;
use crate::app::Message;
use crate::config::{Config, ConfigError};
use crate::domain::document::Document;
use crate::domain::folder::expand_file_ancestors;
use crate::domain::recent;
use crate::domain::recent::{RecentItem, RecentKind};
use crate::domain::workspace::{SelectionIssue, Workspace};
use crate::gutter::{GutterSide, GutterState};
use crate::layout::{self, LayoutPlan, Viewport};
use crate::platform::opener::{Opener, SystemOpener};
use crate::ui::theme::{Appearance, AppearanceKind};
use std::collections::BTreeSet;
use std::path::PathBuf;

// `Mode` is one long-lived value in `State`, never stored in bulk, so the Folder
// variant's size costs nothing; boxing it would only add an indirection. Windows
// lays `Document` out just over clippy's 200-byte threshold.
#[allow(clippy::large_enum_variant)]
pub(crate) enum Mode {
    Welcome,
    Folder {
        root: PathBuf,
        files: Vec<PathBuf>,
        query: String,
        selected: Option<Document>,
    },
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Dialog {
    About,
    Shortcuts,
}

#[cfg(not(target_os = "macos"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppMenu {
    File,
    View,
    Help,
}

pub(crate) struct State {
    pub(crate) mode: Mode,
    pub(crate) find: FindState,
    pub(crate) error: Option<ErrorNotice>,
    pub(crate) config: Config,
    pub(crate) opener: Box<dyn Opener>,
    pub(crate) appearance: Appearance,
    pub(crate) gutters: GutterState,
    pub(crate) viewport: Viewport,
    pub(crate) nav: NavState,
    pub(crate) recents: Vec<RecentItem>,
    pub(crate) menus: MenuState,
}

/// Folder-tree cursor, expansion, and rescan bookkeeping.
#[derive(Default)]
pub(crate) struct NavState {
    pub(crate) cursor: Option<PathBuf>,
    /// Identifies the latest pending cursor move, so a superseded delayed open is discarded.
    pub(crate) generation: u64,
    pub(crate) scan_in_flight: bool,
    /// Identifies the latest file open, so a slower earlier load cannot replace a newer one.
    pub(crate) load_generation: u64,
    pub(crate) reload_in_flight: bool,
    pub(crate) expanded: BTreeSet<PathBuf>,
}

impl NavState {
    /// Makes any pending delayed open stale.
    pub(crate) fn invalidate_pending(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }
}

/// Open menus and dialogs.
#[derive(Default)]
pub(crate) struct MenuState {
    pub(crate) dialog: Option<Dialog>,
    #[cfg(not(target_os = "macos"))]
    pub(crate) active: Option<AppMenu>,
    #[cfg(not(target_os = "macos"))]
    pub(crate) recent_open: bool,
}

#[derive(Default)]
pub(crate) struct FindState {
    pub(crate) visible: bool,
    pub(crate) query: String,
    pub(crate) matches: Vec<usize>,
    pub(crate) active: usize,
}

pub(crate) struct ErrorNotice {
    pub(crate) message: String,
    pub(crate) retry: Option<Message>,
}

impl ErrorNotice {
    pub(crate) fn new(message: impl std::fmt::Display, retry: Option<Message>) -> Self {
        Self {
            message: message.to_string(),
            retry,
        }
    }
}

/// Detects the OS light/dark preference once at launch. Falls back to the
/// dark palette (the app's original look) when the platform can't say —
/// headless Linux/CI environments included.
pub(crate) fn detect_appearance() -> AppearanceKind {
    match dark_light::detect() {
        Ok(dark_light::Mode::Light) => AppearanceKind::Light,
        _ => AppearanceKind::Dark,
    }
}

impl State {
    pub(crate) fn new() -> Self {
        let loaded = Config::load();
        let (config, config_error) = match loaded {
            Ok(config) => (config, None),
            Err(error) => (Config::default(), Some(error)),
        };
        let system = detect_appearance();
        let (appearance, config_error) = match Appearance::from_config(&config, system) {
            Ok(appearance) => (appearance, config_error),
            Err(error) => (
                match system {
                    AppearanceKind::Light => Appearance::LIGHT,
                    AppearanceKind::Dark => Appearance::DARK,
                    AppearanceKind::Nord => Appearance::NORD,
                    AppearanceKind::Solarized => Appearance::SOLARIZED,
                },
                Some(ConfigError::from(error)),
            ),
        };
        let mut state = Self {
            mode: Mode::Welcome,
            find: FindState::default(),
            error: config_error.map(|error| {
                ErrorNotice::new(error, Some(Message::MenuAction(MenuAction::ReloadTheme)))
            }),
            config,
            opener: Box::new(SystemOpener),
            appearance,
            gutters: GutterState::default(),
            viewport: Viewport::default(),
            nav: NavState::default(),
            recents: recent::load(),
            menus: MenuState::default(),
        };

        // Skip the picker when launched with a path argument.
        if let Some(arg) = std::env::args().nth(1) {
            let path = PathBuf::from(arg);
            if path.is_dir() {
                state.open_folder(path, None);
            } else if path.is_file() {
                state.open_file(path);
            }
        }
        state
    }

    /// A `State` with no disk access, for tests.
    #[cfg(test)]
    pub(crate) fn blank() -> Self {
        Self {
            mode: Mode::Welcome,
            find: FindState::default(),
            error: None,
            config: Config::default(),
            opener: Box::new(SystemOpener),
            appearance: Appearance::DARK,
            gutters: GutterState::default(),
            viewport: Viewport::default(),
            nav: NavState::default(),
            recents: Vec::new(),
            menus: MenuState::default(),
        }
    }

    pub(crate) fn remember(&mut self, kind: RecentKind, path: PathBuf, selected: Option<PathBuf>) {
        recent::remember(
            &mut self.recents,
            RecentItem {
                kind,
                path: recent::absolute(&path),
                selected: selected.map(|path| recent::absolute(&path)),
            },
        );
        recent::save(&self.recents);
        #[cfg(target_os = "macos")]
        crate::platform::native_menu::refresh(&self.recents);
    }

    pub(crate) fn open_file(&mut self, path: PathBuf) {
        let path = recent::absolute(&path);
        match Workspace::open_file(path.clone(), &self.config.scan_rules()) {
            Ok(workspace) => {
                let opened = workspace.selected.as_ref().map(|doc| doc.path.clone());
                self.show_workspace(workspace);
                if let Some(opened) = opened {
                    self.remember(RecentKind::File, opened, None);
                }
                self.error = None;
            }
            Err(err) => {
                self.error = Some(ErrorNotice::new(
                    err.to_string(),
                    Some(Message::FileOpened(Some(path))),
                ))
            }
        }
    }

    pub(crate) fn open_folder(&mut self, root: PathBuf, selected_path: Option<PathBuf>) {
        match Workspace::open_folder(
            root.clone(),
            selected_path.clone(),
            &self.config.scan_rules(),
        ) {
            Ok(workspace) => self.show_workspace(workspace),
            Err(err) => {
                self.error = Some(ErrorNotice::new(
                    err.to_string(),
                    Some(Message::OpenRecent(RecentItem {
                        kind: RecentKind::Folder,
                        path: root,
                        selected: selected_path,
                    })),
                ));
            }
        }
    }

    pub(crate) fn show_workspace(&mut self, workspace: Workspace) {
        let Workspace {
            root,
            files,
            selected,
            issue,
        } = workspace;
        self.find = FindState::default();
        let restore_error = issue.map(|issue| {
            let retry = match &issue {
                SelectionIssue::Unreadable(error) => {
                    Some(Message::FileSelected(error.path.clone()))
                }
                SelectionIssue::Unavailable(_) => None,
            };
            ErrorNotice::new(issue.to_string(), retry)
        });
        let selected_path = selected.as_ref().map(|doc| doc.path.clone());
        self.nav.expanded.clear();
        if let Some(doc) = &selected_path {
            expand_file_ancestors(&root, doc, &mut self.nav.expanded);
        }
        self.remember(RecentKind::Folder, root.clone(), selected_path.clone());
        self.mode = Mode::Folder {
            root,
            files,
            query: String::new(),
            selected,
        };
        self.gutters.reveal(GutterSide::Left);
        self.nav.cursor = selected_path;
        self.nav.invalidate_pending();
        self.nav.scan_in_flight = false;
        self.error = restore_error;
    }

    /// Where each panel sits at the current window width.
    pub(crate) fn layout_plan(&self) -> LayoutPlan {
        layout::plan(self.viewport, self.gutters.intent())
    }

    pub(crate) fn title(&self) -> String {
        match &self.mode {
            Mode::Welcome => "Markdown Preview".to_string(),
            Mode::Folder {
                selected: Some(doc),
                ..
            } => format!(
                "{} — Markdown Preview",
                doc.path.file_name().unwrap_or_default().to_string_lossy()
            ),
            Mode::Folder { root, .. } => format!(
                "{} — Markdown Preview",
                root.file_name().unwrap_or_default().to_string_lossy()
            ),
        }
    }

    /// The document currently on screen, regardless of mode — used by the
    /// toolbar actions (Open With, Share, Inspector) that don't care how
    /// the user got here.
    pub(crate) fn current_document(&self) -> Option<&Document> {
        match &self.mode {
            Mode::Welcome => None,
            Mode::Folder { selected, .. } => selected.as_ref(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalidating_pending_changes_the_generation() {
        let mut nav = NavState::default();
        let before = nav.generation;
        nav.invalidate_pending();
        assert_ne!(nav.generation, before);
    }
}
