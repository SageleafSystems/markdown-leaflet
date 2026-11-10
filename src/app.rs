// SPDX-License-Identifier: GPL-3.0-or-later
use crate::config::{AppearanceChoice, Config};
use crate::document::Document;
use crate::folder::{
    FolderNode, NavEntry, expand_file_ancestors, matching_files, parent_key, selection_target,
};
use crate::icons::{self, svg_icon};
use crate::outline::OutlineEntry;
use crate::press_area::PressArea;
use crate::recent::{self, RecentItem, RecentKind};
use crate::resize;
use crate::theme::{self, Appearance, AppearanceKind};
use crate::walk::{MARKDOWN_EXTENSIONS, collect_markdown_files};
use iced::widget::{
    Column, Responsive, Space, Stack, button, center, column, container, markdown, mouse_area,
    pick_list, rich_text, row, scrollable, text, text_input, tooltip,
};
use iced::{Alignment, Element, Fill, Padding, Task};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const DOC_SCROLL: &str = "document-scroll";
const SEARCH_INPUT: &str = "folder-search";
const FIND_INPUT: &str = "document-find";
const RELOAD_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(600);
const FOLDER_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_secs(3);
const NAV_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(160);
const RESIZE_FADE_DURATION: std::time::Duration = std::time::Duration::from_millis(130);
const RESIZE_FADE_FRAME: std::time::Duration = std::time::Duration::from_millis(16);
const ICON_SIZE: f32 = 16.0;
/// Multiplier for toolbar, navigation, menus, and panel text. Markdown content keeps its own scale.
const CHROME_FONT_SCALE: f32 = 1.12;
const fn chrome_size(base: f32) -> f32 {
    base * CHROME_FONT_SCALE
}

const SIDEBAR_WELL_MARGIN: f32 = resize::WELL_MARGIN;
const SIDEBAR_HANDLE_WIDTH: f32 = resize::TARGET_WIDTH;

#[derive(Debug, Clone, Copy)]
struct ResizeDrag {
    side: GutterSide,
    origin_x: f32,
    initial_width: f32,
    max_width: f32,
}

/// A handful of common editors to offer in the "Open With" menu. Each is
/// tried via its launcher command (`open::with`), so only the ones actually
/// installed and on `PATH`/registered will do anything; picking one that
/// isn't present just surfaces the OS/`open`-crate error in the banner.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EditorOption {
    name: &'static str,
    command: &'static str,
}

impl std::fmt::Display for EditorOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

const EDITORS: &[EditorOption] = &[
    EditorOption {
        name: "Visual Studio Code",
        command: "code",
    },
    EditorOption {
        name: "Cursor",
        command: "cursor",
    },
    EditorOption {
        name: "Zed",
        command: "zed",
    },
    EditorOption {
        name: "Sublime Text",
        command: "subl",
    },
    EditorOption {
        name: "gedit",
        command: "gedit",
    },
];

#[cfg(target_os = "macos")]
#[derive(Debug, Clone, PartialEq, Eq)]
enum OpenTarget {
    File,
    Folder,
    Recent(RecentItem),
}

#[cfg(target_os = "macos")]
impl std::fmt::Display for OpenTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::File => "Open File…",
            Self::Folder => "Open Folder…",
            Self::Recent(item) => return f.write_str(&compact_recent_label(item)),
        })
    }
}

/// Keep recent entries identifiable without letting a long path size every menu.
fn compact_recent_label(item: &RecentItem) -> String {
    let name = item.path.file_name().unwrap_or_default().to_string_lossy();
    let kind = match item.kind {
        RecentKind::File => "File",
        RecentKind::Folder => "Folder",
    };
    let mut short = name.chars().take(13).collect::<String>();
    if name.chars().count() > 13 {
        short.push('…');
    }
    format!("{kind}: {short}")
}

pub fn run() -> iced::Result {
    iced::application(State::new, State::update, State::view)
        .title(State::title)
        .theme(|state: &State| theme::theme(state.appearance))
        .subscription(State::subscription)
        .run()
}

enum Mode {
    Welcome,
    Folder {
        root: PathBuf,
        files: Vec<PathBuf>,
        query: String,
        selected: Option<Document>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GutterSide {
    Left,
    Right,
}

impl GutterSide {
    fn index(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct ResizeCue {
    opacity: f32,
    transition: Option<ResizeTransition>,
}

#[derive(Clone, Copy)]
struct ResizeTransition {
    from: f32,
    to: f32,
    started: std::time::Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RightTab {
    Outline,
    Details,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MenuAction {
    About,
    Quit,
    OpenFile,
    OpenFolder,
    Recent(RecentItem),
    CloseCurrent,
    ShowFiles,
    ShowOutline,
    ShowDetails,
    Appearance(AppearanceChoice),
    ReloadTheme,
    Shortcuts,
}

impl std::fmt::Display for MenuAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let label = match self {
            Self::About => "About Markdown Preview",
            Self::Quit => "Quit",
            Self::OpenFile => "Open File…",
            Self::OpenFolder => "Open Folder…",
            Self::Recent(item) => return f.write_str(&compact_recent_label(item)),
            Self::CloseCurrent => "Close Current",
            Self::ShowFiles => "Show Files",
            Self::ShowOutline => "Show Outline",
            Self::ShowDetails => "Show Details",
            Self::Appearance(AppearanceChoice::System) => "Appearance: System",
            Self::Appearance(AppearanceChoice::Light) => "Appearance: Light",
            Self::Appearance(AppearanceChoice::Dark) => "Appearance: Dark",
            Self::Appearance(AppearanceChoice::Nord) => "Appearance: Nord",
            Self::Appearance(AppearanceChoice::Solarized) => "Appearance: Solarized",
            Self::ReloadTheme => "Reload Theme",
            Self::Shortcuts => "Keyboard Shortcuts",
        };
        f.write_str(label)
    }
}

#[derive(Debug, Clone, Copy)]
enum Dialog {
    About,
    Shortcuts,
}

#[cfg(not(target_os = "macos"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppMenu {
    File,
    View,
    Help,
}

struct State {
    mode: Mode,
    find: FindState,
    error: Option<ErrorNotice>,
    config: Config,
    appearance: Appearance,
    sidebar_visible: bool,
    right_tab: RightTab,
    active_gutter: GutterSide,
    inspector_visible: bool,
    sidebar_width: f32,
    right_width: f32,
    resize_drag: Option<ResizeDrag>,
    hovered_resize: Option<GutterSide>,
    resize_cues: [ResizeCue; 2],
    nav_cursor: Option<PathBuf>,
    nav_generation: u64,
    recents: Vec<RecentItem>,
    folder_scan_in_flight: bool,
    expanded_folders: BTreeSet<PathBuf>,
    dialog: Option<Dialog>,
    #[cfg(not(target_os = "macos"))]
    active_menu: Option<AppMenu>,
    #[cfg(not(target_os = "macos"))]
    recent_menu_open: bool,
}

#[derive(Default)]
struct FindState {
    visible: bool,
    query: String,
    matches: Vec<usize>,
    active: usize,
}

struct ErrorNotice {
    message: String,
    retry: Option<Message>,
}

impl ErrorNotice {
    fn new(message: impl Into<String>, retry: Option<Message>) -> Self {
        Self {
            message: message.into(),
            retry,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    #[cfg(target_os = "macos")]
    OpenRequested(OpenTarget),
    OpenFileClicked,
    OpenFolderClicked,
    OpenRecent(RecentItem),
    FileOpened(Option<PathBuf>),
    FolderOpened(Option<(PathBuf, Vec<PathBuf>)>),
    FolderPoll,
    FolderScanned(PathBuf, Vec<PathBuf>),
    FileSelected(PathBuf),
    NavCommit(u64, PathBuf),
    ToggleFolder(PathBuf),
    SearchChanged(String),
    FindChanged(String),
    FindNext,
    FindPrevious,
    CloseFind,
    FindLocated(Option<f32>),
    JumpToHeading(usize),
    HeadingLocated(Option<f32>),
    LinkClicked(markdown::Uri),
    ReloadPoll,
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers, bool),
    ToggleSidebar,
    SelectRightTab(RightTab),
    ToggleRightGutter(bool),
    OpenWith(EditorOption),
    CopySource,
    ResizeDragStart(GutterSide, f32, f32, bool),
    SidebarDragged(f32),
    SidebarDragEnd,
    ResizeZoneEntered(GutterSide),
    ResizeZoneExited(GutterSide),
    ResizeFadeTick,
    DismissError,
    MenuAction(MenuAction),
    #[cfg(not(target_os = "macos"))]
    ToggleMenu(AppMenu),
    #[cfg(not(target_os = "macos"))]
    ActivateMenu(AppMenu),
    #[cfg(not(target_os = "macos"))]
    OpenRecentMenu,
    #[cfg(not(target_os = "macos"))]
    CloseRecentMenu,
    #[cfg(not(target_os = "macos"))]
    DismissMenu,
    DismissDialog,
    #[cfg(target_os = "macos")]
    NativeMenuTick,
}

/// Detects the OS light/dark preference once at launch. Falls back to the
/// dark palette (the app's original look) when the platform can't say —
/// headless Linux/CI environments included.
fn detect_appearance() -> AppearanceKind {
    match dark_light::detect() {
        Ok(dark_light::Mode::Light) => AppearanceKind::Light,
        _ => AppearanceKind::Dark,
    }
}

impl State {
    fn new() -> Self {
        let loaded = Config::load();
        let (config, config_error) = match loaded {
            Ok(config) => (config, None),
            Err(error) => (Config::default(), Some(error)),
        };
        let system = detect_appearance();
        let (appearance, config_error) = match config.appearance(system) {
            Ok(appearance) => (appearance, config_error),
            Err(error) => (
                match system {
                    AppearanceKind::Light => Appearance::LIGHT,
                    AppearanceKind::Dark => Appearance::DARK,
                    AppearanceKind::Nord => Appearance::NORD,
                    AppearanceKind::Solarized => Appearance::SOLARIZED,
                },
                Some(error),
            ),
        };
        let mut state = Self {
            mode: Mode::Welcome,
            find: FindState::default(),
            error: config_error.map(|error| {
                ErrorNotice::new(error, Some(Message::MenuAction(MenuAction::ReloadTheme)))
            }),
            config,
            appearance,
            sidebar_visible: true,
            right_tab: RightTab::Outline,
            active_gutter: GutterSide::Left,
            inspector_visible: false,
            sidebar_width: resize::LEFT_DEFAULT,
            right_width: resize::RIGHT_DEFAULT,
            resize_drag: None,
            hovered_resize: None,
            resize_cues: [ResizeCue::default(); 2],
            nav_cursor: None,
            nav_generation: 0,
            recents: recent::load(),
            folder_scan_in_flight: false,
            expanded_folders: BTreeSet::new(),
            dialog: None,
            #[cfg(not(target_os = "macos"))]
            active_menu: None,
            #[cfg(not(target_os = "macos"))]
            recent_menu_open: false,
        };

        #[cfg(target_os = "macos")]
        crate::native_menu::install(&state.recents);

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

    fn remember(&mut self, kind: RecentKind, path: PathBuf, selected: Option<PathBuf>) {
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
        crate::native_menu::refresh(&self.recents);
    }

    fn open_file(&mut self, path: PathBuf) {
        let path = recent::absolute(&path);
        match Document::open(path.clone()) {
            Ok(doc) => {
                let Some(root) = doc.path.parent().map(Path::to_path_buf) else {
                    return;
                };
                let mut files = collect_markdown_files(&root, &self.config);
                if !files.contains(&doc.path) {
                    files.push(doc.path.clone());
                    files.sort();
                }
                self.show_folder(root, files, Some(doc.path.clone()));
                self.remember(RecentKind::File, doc.path.clone(), None);
                self.error = None;
            }
            Err(err) => {
                self.error = Some(ErrorNotice::new(err, Some(Message::FileOpened(Some(path)))))
            }
        }
    }

    fn open_folder(&mut self, root: PathBuf, selected_path: Option<PathBuf>) {
        if !root.is_dir() {
            self.error = Some(ErrorNotice::new(
                format!("Folder is unavailable: {}", root.display()),
                Some(Message::OpenRecent(RecentItem {
                    kind: RecentKind::Folder,
                    path: root.clone(),
                    selected: selected_path.clone(),
                })),
            ));
            return;
        }
        let root = recent::absolute(&root);
        let files = collect_markdown_files(&root, &self.config);
        self.show_folder(root, files, selected_path);
    }

    fn show_folder(&mut self, root: PathBuf, files: Vec<PathBuf>, selected_path: Option<PathBuf>) {
        self.find = FindState::default();
        let (selected, restore_error) = match selected_path {
            Some(path) if files.contains(&path) => match Document::open(path.clone()) {
                Ok(doc) => (Some(doc), None),
                Err(err) => (
                    None,
                    Some(ErrorNotice::new(err, Some(Message::FileSelected(path)))),
                ),
            },
            Some(path) => (
                None,
                Some(ErrorNotice::new(
                    format!(
                        "Previously selected file is unavailable: {}. Choose another file from the sidebar.",
                        path.display()
                    ),
                    None,
                )),
            ),
            None => (None, None),
        };
        let selected_path = selected.as_ref().map(|doc| doc.path.clone());
        self.expanded_folders.clear();
        if let Some(doc) = &selected_path {
            expand_file_ancestors(&root, doc, &mut self.expanded_folders);
        }
        self.remember(RecentKind::Folder, root.clone(), selected_path.clone());
        self.mode = Mode::Folder {
            root,
            files,
            query: String::new(),
            selected,
        };
        self.sidebar_visible = true;
        self.active_gutter = GutterSide::Left;
        self.nav_cursor = selected_path;
        self.nav_generation = self.nav_generation.wrapping_add(1);
        self.folder_scan_in_flight = false;
        self.error = restore_error;
    }

    fn folder_file_row(
        &self,
        root: &Path,
        path: &Path,
        selected: bool,
        show_location: bool,
        depth: usize,
    ) -> Element<'static, Message> {
        let colors = theme::colors(self.appearance);
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let mut label = column![text(name).size(chrome_size(13.0))].spacing(2);
        if show_location {
            let parent = parent_key(root, path);
            if !parent.as_os_str().is_empty() {
                label = label.push(
                    text(parent.display().to_string())
                        .size(chrome_size(11.0))
                        .color(colors.text_muted),
                );
            }
        }
        button(
            row![
                Space::new().width(depth as f32 * 14.0),
                svg_icon(
                    icons::FILE,
                    if selected {
                        colors.on_accent
                    } else {
                        colors.file_icon
                    },
                    14.0
                ),
                label
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .style(theme::sidebar_row(self.appearance, selected))
        .padding([7, 8])
        .width(Fill)
        .on_press(Message::FileSelected(path.to_path_buf()))
        .into()
    }

    fn folder_tree_rows(
        &self,
        root: &Path,
        node: &FolderNode,
        path: &Path,
        depth: usize,
        selected: Option<&Document>,
    ) -> Column<'static, Message> {
        let colors = theme::colors(self.appearance);
        let mut rows = column![].spacing(2);
        for (name, child) in &node.folders {
            let child_path = path.join(name);
            let expanded = self.expanded_folders.contains(&child_path);
            let chevron = if expanded {
                icons::CHEVRON_DOWN
            } else {
                icons::CHEVRON_RIGHT
            };
            rows = rows.push(
                button(
                    row![
                        Space::new().width(depth as f32 * 14.0),
                        svg_icon(chevron, colors.text_muted, 12.0),
                        svg_icon(
                            icons::FOLDER,
                            if self.nav_cursor.as_ref() == Some(&child_path) {
                                colors.on_accent
                            } else {
                                colors.folder_icon
                            },
                            16.0
                        ),
                        text(name.clone()).size(chrome_size(13.0)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .style(theme::sidebar_row(
                    self.appearance,
                    self.nav_cursor.as_ref() == Some(&child_path),
                ))
                .padding([7, 8])
                .width(Fill)
                .on_press(Message::ToggleFolder(child_path.clone())),
            );
            if expanded {
                rows =
                    rows.push(self.folder_tree_rows(root, child, &child_path, depth + 1, selected));
            }
        }
        for file in &node.files {
            let is_selected = self.nav_cursor.as_ref().map_or_else(
                || selected.is_some_and(|doc| doc.path == *file),
                |cursor| cursor == file,
            );
            rows = rows.push(self.folder_file_row(root, file, is_selected, false, depth));
        }
        rows
    }

    fn move_nav_selection(&mut self, direction: isize) -> Task<Message> {
        let Mode::Folder {
            root,
            files,
            query,
            selected,
        } = &self.mode
        else {
            return Task::none();
        };
        let matches: Vec<NavEntry> = if query.trim().is_empty() {
            let mut visible = Vec::new();
            FolderNode::from_files(root, files).visible_entries(
                root,
                &self.expanded_folders,
                &mut visible,
            );
            visible
        } else {
            matching_files(root, files, query)
                .into_iter()
                .cloned()
                .map(NavEntry::File)
                .collect()
        };
        let selected_path = self
            .nav_cursor
            .as_deref()
            .or_else(|| selected.as_ref().map(|doc| doc.path.as_path()));
        let Some(next) = selection_target(&matches, selected_path, direction).cloned() else {
            return Task::none();
        };
        self.nav_cursor = Some(next.path().to_path_buf());
        self.nav_generation = self.nav_generation.wrapping_add(1);
        match next {
            NavEntry::Folder(_) => Task::none(),
            NavEntry::File(path) => {
                let generation = self.nav_generation;
                Task::perform(
                    async move {
                        tokio::time::sleep(NAV_DEBOUNCE).await;
                        (generation, path)
                    },
                    |(generation, path)| Message::NavCommit(generation, path),
                )
            }
        }
    }

    fn navigate_folder(&mut self, right: bool) -> Task<Message> {
        let Mode::Folder {
            root, files, query, ..
        } = &self.mode
        else {
            return Task::none();
        };
        if !query.trim().is_empty() {
            return Task::none();
        }
        let Some(cursor) = self.nav_cursor.clone() else {
            return Task::none();
        };
        let tree = FolderNode::from_files(root, files);
        let mut entries = Vec::new();
        tree.visible_entries(root, &self.expanded_folders, &mut entries);
        let entry = entries.iter().find(|entry| entry.path() == cursor);
        match entry {
            Some(NavEntry::Folder(path)) if right => {
                self.expanded_folders.insert(path.clone());
            }
            Some(NavEntry::Folder(path)) if self.expanded_folders.remove(path) => {}
            Some(_) => {
                let parent = cursor.parent().filter(|path| {
                    *path != root
                        && entries.iter().any(
                            |entry| matches!(entry, NavEntry::Folder(folder) if folder == *path),
                        )
                });
                if !right && let Some(parent) = parent {
                    self.nav_cursor = Some(parent.to_path_buf());
                    self.nav_generation = self.nav_generation.wrapping_add(1);
                }
            }
            None => {}
        }
        Task::none()
    }

    fn toggle_nav_folder(&mut self) -> Task<Message> {
        let Mode::Folder {
            root, files, query, ..
        } = &self.mode
        else {
            return Task::none();
        };
        if !query.trim().is_empty() {
            return Task::none();
        }
        let Some(cursor) = self.nav_cursor.clone() else {
            return Task::none();
        };
        let mut entries = Vec::new();
        FolderNode::from_files(root, files).visible_entries(
            root,
            &self.expanded_folders,
            &mut entries,
        );
        if entries
            .iter()
            .any(|entry| matches!(entry, NavEntry::Folder(path) if path == &cursor))
        {
            self.update(Message::ToggleFolder(cursor))
        } else {
            Task::none()
        }
    }

    fn title(&self) -> String {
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
    fn current_document(&self) -> Option<&Document> {
        match &self.mode {
            Mode::Welcome => None,
            Mode::Folder { selected, .. } => selected.as_ref(),
        }
    }

    fn refresh_find(&mut self) {
        self.find.active = 0;
        if self.find.query.is_empty() {
            self.find.matches.clear();
            return;
        }
        let mut matches = Vec::new();
        if let Some(doc) = self.current_document() {
            let settings = markdown::Settings::with_style(markdown::Style::from_palette(
                theme::palette(self.appearance),
            ));
            for (index, item) in doc.items.iter().enumerate() {
                let viewer = FindViewer::new(&self.find.query, None, self.appearance);
                let _: Element<'_, Message> = markdown::view_with([item], settings, &viewer);
                matches.extend(std::iter::repeat_n(index, viewer.count.get()));
            }
        }
        self.find.matches = matches;
    }

    fn locate_find(&self) -> Task<Message> {
        self.find
            .matches
            .get(self.find.active)
            .map_or_else(Task::none, |index| {
                iced::advanced::widget::operate(LocateHeading::for_id(format!(
                    "document-find-{index}"
                )))
                .map(Message::FindLocated)
            })
    }

    fn step_find(&mut self, direction: isize) -> Task<Message> {
        if self.find.matches.is_empty() {
            return Task::none();
        }
        self.find.visible = true;
        let len = self.find.matches.len() as isize;
        self.find.active = (self.find.active as isize + direction).rem_euclid(len) as usize;
        self.locate_find()
    }

    fn both_gutters_fit(&self, width: f32) -> bool {
        resize::both_fit(width, self.sidebar_width, self.right_width)
    }

    fn cue_opacity(&self, side: GutterSide) -> f32 {
        self.resize_cues[side.index()].opacity
    }

    fn set_resize_cue(&mut self, side: GutterSide, visible: bool) {
        let cue = &mut self.resize_cues[side.index()];
        let to = if visible { 1.0 } else { 0.0 };
        if cue.transition.is_some_and(|transition| transition.to == to)
            || (cue.transition.is_none() && cue.opacity == to)
        {
            return;
        }
        cue.transition = Some(ResizeTransition {
            from: cue.opacity,
            to,
            started: std::time::Instant::now(),
        });
    }

    fn update_resize_cues(&mut self) {
        for cue in &mut self.resize_cues {
            if let Some(transition) = cue.transition {
                let progress = (transition.started.elapsed().as_secs_f32()
                    / RESIZE_FADE_DURATION.as_secs_f32())
                .min(1.0);
                cue.opacity =
                    transition.from + (transition.to - transition.from) * progress * progress;
                if progress >= 1.0 {
                    cue.opacity = transition.to;
                    cue.transition = None;
                }
            }
        }
    }

    /// Polls for on-disk changes to whichever document is currently shown,
    /// so edits made in another editor show up without reopening the file.
    /// Only active while a document is actually open, so the app is fully
    /// idle on the welcome screen and folder-listing-without-selection.
    fn subscription(&self) -> iced::Subscription<Message> {
        let has_open_document = self.current_document().is_some();

        let reload_poll = if has_open_document {
            iced::time::every(RELOAD_POLL_INTERVAL).map(|_| Message::ReloadPoll)
        } else {
            iced::Subscription::none()
        };

        let folder_poll = if matches!(self.mode, Mode::Folder { .. }) {
            iced::time::every(FOLDER_POLL_INTERVAL).map(|_| Message::FolderPoll)
        } else {
            iced::Subscription::none()
        };

        let keyboard = iced::event::listen_with(|event, status, _window| match event {
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                Some(Message::KeyPressed(
                    key,
                    modifiers,
                    status == iced::event::Status::Captured,
                ))
            }
            _ => None,
        });

        // Only live while a drag is in progress. Global move and release
        // events keep tracking after the cursor leaves the divider target.
        let sidebar_drag = if self.resize_drag.is_some() {
            iced::event::listen_with(|event, _status, _window| match event {
                iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                    Some(Message::SidebarDragged(position.x))
                }
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                    iced::mouse::Button::Left,
                )) => Some(Message::SidebarDragEnd),
                _ => None,
            })
        } else {
            iced::Subscription::none()
        };

        let resize_fade = if self.resize_cues.iter().any(|cue| cue.transition.is_some()) {
            iced::time::every(RESIZE_FADE_FRAME).map(|_| Message::ResizeFadeTick)
        } else {
            iced::Subscription::none()
        };

        let subscriptions = [
            reload_poll,
            folder_poll,
            keyboard,
            sidebar_drag,
            resize_fade,
        ];
        #[cfg(target_os = "macos")]
        return iced::Subscription::batch([
            iced::Subscription::batch(subscriptions),
            iced::time::every(std::time::Duration::from_millis(100))
                .map(|_| Message::NativeMenuTick),
        ]);
        #[cfg(not(target_os = "macos"))]
        iced::Subscription::batch(subscriptions)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MenuAction(action) => {
                #[cfg(not(target_os = "macos"))]
                {
                    self.active_menu = None;
                    self.recent_menu_open = false;
                }
                match action {
                    MenuAction::About => {
                        self.dialog = Some(Dialog::About);
                        Task::none()
                    }
                    MenuAction::Shortcuts => {
                        self.dialog = Some(Dialog::Shortcuts);
                        Task::none()
                    }
                    MenuAction::Quit => iced::exit(),
                    MenuAction::OpenFile => self.update(Message::OpenFileClicked),
                    MenuAction::OpenFolder => self.update(Message::OpenFolderClicked),
                    MenuAction::Recent(item) => self.update(Message::OpenRecent(item)),
                    MenuAction::CloseCurrent => {
                        self.mode = Mode::Welcome;
                        self.find = FindState::default();
                        self.nav_cursor = None;
                        self.nav_generation = self.nav_generation.wrapping_add(1);
                        Task::none()
                    }
                    MenuAction::ShowFiles => {
                        self.sidebar_visible = true;
                        self.active_gutter = GutterSide::Left;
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
                            let appearance = next.appearance(detect_appearance())?;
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
                            config
                                .appearance(detect_appearance())
                                .map(|appearance| (config, appearance))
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
                self.active_menu = (self.active_menu != Some(menu)).then_some(menu);
                self.recent_menu_open = false;
                Task::none()
            }
            #[cfg(not(target_os = "macos"))]
            Message::ActivateMenu(menu) => {
                if self.active_menu != Some(menu) {
                    self.active_menu = Some(menu);
                    self.recent_menu_open = false;
                }
                Task::none()
            }
            #[cfg(not(target_os = "macos"))]
            Message::OpenRecentMenu => {
                self.recent_menu_open = true;
                Task::none()
            }
            #[cfg(not(target_os = "macos"))]
            Message::CloseRecentMenu => {
                self.recent_menu_open = false;
                Task::none()
            }
            #[cfg(not(target_os = "macos"))]
            Message::DismissMenu => {
                self.active_menu = None;
                self.recent_menu_open = false;
                Task::none()
            }
            Message::DismissDialog => {
                self.dialog = None;
                Task::none()
            }
            #[cfg(target_os = "macos")]
            Message::NativeMenuTick => {
                if let Some(action) = crate::native_menu::next_action(&self.recents) {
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
            Message::OpenRecent(item) => {
                match item.kind {
                    RecentKind::File => self.open_file(item.path),
                    RecentKind::Folder => self.open_folder(item.path, item.selected),
                }
                Task::none()
            }
            Message::OpenFileClicked => Task::perform(pick_file(), Message::FileOpened),
            Message::OpenFolderClicked => {
                Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
            }
            Message::FileOpened(Some(path)) => {
                self.open_file(path);
                Task::none()
            }
            Message::FileOpened(None) => Task::none(),
            Message::FolderOpened(Some((root, files))) => {
                self.show_folder(root, files, None);
                Task::none()
            }
            Message::FolderOpened(None) => Task::none(),
            Message::FolderPoll => {
                if self.folder_scan_in_flight {
                    return Task::none();
                }
                let Mode::Folder { root, .. } = &self.mode else {
                    return Task::none();
                };
                let root = root.clone();
                let config = self.config.clone();
                self.folder_scan_in_flight = true;
                Task::perform(
                    async move {
                        let files = collect_markdown_files(&root, &config);
                        (root, files)
                    },
                    |(root, files)| Message::FolderScanned(root, files),
                )
            }
            Message::FolderScanned(scanned_root, mut scanned_files) => {
                self.folder_scan_in_flight = false;
                let Mode::Folder {
                    root,
                    files,
                    selected,
                    ..
                } = &mut self.mode
                else {
                    return Task::none();
                };
                if *root != scanned_root {
                    return Task::none();
                }
                if !scanned_root.is_dir() {
                    self.error = Some(ErrorNotice::new(
                        format!("Folder is unavailable: {}", scanned_root.display()),
                        Some(Message::OpenRecent(RecentItem {
                            kind: RecentKind::Folder,
                            path: scanned_root.clone(),
                            selected: None,
                        })),
                    ));
                    return Task::none();
                }
                if let Some(doc) = selected.as_ref()
                    && doc.path.exists()
                    && !scanned_files.contains(&doc.path)
                {
                    scanned_files.push(doc.path.clone());
                    scanned_files.sort();
                }
                let removed_selection = selected
                    .as_ref()
                    .is_some_and(|doc| !scanned_files.contains(&doc.path));
                if removed_selection {
                    *selected = None;
                    self.find = FindState::default();
                    self.error = Some(ErrorNotice::new(
                        "The selected file was removed from this folder. Choose another file from the sidebar.",
                        None,
                    ));
                }
                if *files != scanned_files {
                    *files = scanned_files;
                }
                if self
                    .nav_cursor
                    .as_ref()
                    .is_some_and(|cursor| !cursor.exists())
                {
                    self.nav_cursor = None;
                    self.nav_generation = self.nav_generation.wrapping_add(1);
                }
                if removed_selection {
                    self.remember(RecentKind::Folder, scanned_root, None);
                }
                Task::none()
            }
            Message::FileSelected(path) => {
                self.nav_cursor = Some(path.clone());
                self.nav_generation = self.nav_generation.wrapping_add(1);
                let mut recent_folder = None;
                if let Mode::Folder { selected, .. } = &mut self.mode {
                    match Document::open(path.clone()) {
                        Ok(doc) => {
                            *selected = Some(doc);
                            self.find = FindState::default();
                            self.error = None;
                            if let Mode::Folder { root, .. } = &self.mode {
                                recent_folder = Some(root.clone());
                            }
                        }
                        Err(err) => {
                            self.error = Some(ErrorNotice::new(
                                err,
                                Some(Message::FileSelected(path.clone())),
                            ))
                        }
                    }
                }
                if let Some(root) = recent_folder {
                    expand_file_ancestors(&root, &path, &mut self.expanded_folders);
                    self.remember(RecentKind::Folder, root, Some(path));
                }
                Task::none()
            }
            Message::NavCommit(generation, path) => {
                if generation == self.nav_generation && self.nav_cursor.as_ref() == Some(&path) {
                    self.update(Message::FileSelected(path))
                } else {
                    Task::none()
                }
            }
            Message::ToggleFolder(path) => {
                self.nav_cursor = Some(path.clone());
                self.nav_generation = self.nav_generation.wrapping_add(1);
                if !self.expanded_folders.insert(path.clone()) {
                    self.expanded_folders.remove(&path);
                }
                Task::none()
            }
            Message::SearchChanged(new_query) => {
                if let Mode::Folder { query, .. } = &mut self.mode {
                    *query = new_query;
                    self.sidebar_visible = true;
                    self.active_gutter = GutterSide::Left;
                    self.nav_cursor = None;
                    self.nav_generation = self.nav_generation.wrapping_add(1);
                }
                Task::none()
            }
            Message::FindChanged(query) => {
                self.find.query = query;
                self.refresh_find();
                self.locate_find()
            }
            Message::FindNext => self.step_find(1),
            Message::FindPrevious => self.step_find(-1),
            Message::CloseFind => {
                self.find.visible = false;
                Task::none()
            }
            Message::FindLocated(Some(position)) => iced::widget::operation::scroll_to(
                DOC_SCROLL,
                iced::widget::operation::AbsoluteOffset {
                    x: None,
                    y: Some(position),
                },
            ),
            Message::FindLocated(None) => Task::none(),
            Message::JumpToHeading(index) => {
                iced::advanced::widget::operate(LocateHeading::new(index))
                    .map(Message::HeadingLocated)
            }
            Message::HeadingLocated(Some(position)) => iced::widget::operation::scroll_to(
                DOC_SCROLL,
                iced::widget::operation::AbsoluteOffset {
                    x: None,
                    y: Some(position),
                },
            ),
            Message::HeadingLocated(None) => Task::none(),
            Message::LinkClicked(uri) => {
                if let Err(err) = open::that(&uri) {
                    self.error = Some(ErrorNotice::new(
                        format!("Couldn't open link {uri}: {err}"),
                        Some(Message::LinkClicked(uri)),
                    ));
                }
                Task::none()
            }
            Message::ReloadPoll => {
                if let Mode::Folder {
                    selected: Some(doc),
                    ..
                } = &mut self.mode
                    && doc.reload_if_changed()
                {
                    self.refresh_find();
                }
                Task::none()
            }
            Message::KeyPressed(key, modifiers, captured) => {
                #[cfg(not(target_os = "macos"))]
                if self.active_menu.is_some()
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    self.active_menu = None;
                    self.recent_menu_open = false;
                    return Task::none();
                }
                if self.dialog.is_some()
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    self.dialog = None;
                    return Task::none();
                }
                if self.find.visible
                    && matches!(
                        key.as_ref(),
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    )
                {
                    return self.update(Message::CloseFind);
                }
                let primary = modifiers.control() || modifiers.command();
                match key.as_ref() {
                    iced::keyboard::Key::Character("q" | "Q") if primary => iced::exit(),
                    iced::keyboard::Key::Character("w" | "W") if primary => {
                        self.update(Message::MenuAction(MenuAction::CloseCurrent))
                    }
                    iced::keyboard::Key::Character("o" | "O") if primary && modifiers.shift() => {
                        Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
                    }
                    iced::keyboard::Key::Character("o" | "O") if primary => {
                        Task::perform(pick_file(), Message::FileOpened)
                    }
                    iced::keyboard::Key::Character("f" | "F")
                        if primary
                            && modifiers.shift()
                            && matches!(self.mode, Mode::Folder { .. }) =>
                    {
                        self.sidebar_visible = true;
                        self.active_gutter = GutterSide::Left;
                        iced::widget::operation::focus(SEARCH_INPUT)
                    }
                    iced::keyboard::Key::Character("f" | "F")
                        if primary && self.current_document().is_some() =>
                    {
                        self.find.visible = true;
                        iced::widget::operation::focus(FIND_INPUT)
                    }
                    iced::keyboard::Key::Character("g" | "G") if primary && modifiers.shift() => {
                        self.update(Message::FindPrevious)
                    }
                    iced::keyboard::Key::Character("g" | "G") if primary => {
                        self.update(Message::FindNext)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowDown)
                        if !captured && !primary =>
                    {
                        self.move_nav_selection(1)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowUp)
                        if !captured && !primary =>
                    {
                        self.move_nav_selection(-1)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowRight)
                        if !captured && !primary =>
                    {
                        self.navigate_folder(true)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowLeft)
                        if !captured && !primary =>
                    {
                        self.navigate_folder(false)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab)
                        if !captured && !primary =>
                    {
                        self.toggle_nav_folder()
                    }
                    iced::keyboard::Key::Named(
                        iced::keyboard::key::Named::PageUp | iced::keyboard::key::Named::PageDown,
                    ) if modifiers.control() && matches!(self.mode, Mode::Folder { .. }) => {
                        let next = match self.right_tab {
                            RightTab::Outline => RightTab::Details,
                            RightTab::Details => RightTab::Outline,
                        };
                        self.update(Message::SelectRightTab(next))
                    }
                    _ => Task::none(),
                }
            }
            Message::ToggleSidebar => {
                let active = self.sidebar_visible && self.active_gutter == GutterSide::Left;
                self.sidebar_visible = !active;
                if self.sidebar_visible {
                    self.active_gutter = GutterSide::Left;
                }
                Task::none()
            }
            Message::SelectRightTab(tab) => {
                self.right_tab = tab;
                self.inspector_visible = true;
                self.active_gutter = GutterSide::Right;
                Task::none()
            }
            Message::ToggleRightGutter(showing) => {
                self.inspector_visible = !showing;
                self.active_gutter = GutterSide::Right;
                Task::none()
            }
            Message::OpenWith(editor) => {
                if let Some(doc) = self.current_document() {
                    if let Err(err) = open::with(&doc.path, editor.command) {
                        self.error = Some(ErrorNotice::new(
                            format!(
                                "Couldn't open {} with {}: {err}",
                                doc.path.display(),
                                editor.name
                            ),
                            Some(Message::OpenWith(editor)),
                        ));
                    } else {
                        self.error = None;
                    }
                }
                Task::none()
            }
            Message::DismissError => {
                self.error = None;
                Task::none()
            }
            Message::CopySource => {
                if let Some(doc) = self.current_document() {
                    return iced::clipboard::write(doc.raw.clone());
                }
                Task::none()
            }
            Message::ResizeDragStart(side, origin_x, window_width, both_visible) => {
                let initial_width = match side {
                    GutterSide::Left => self.sidebar_width,
                    GutterSide::Right => self.right_width,
                };
                let other = both_visible.then_some(match side {
                    GutterSide::Left => self.right_width,
                    GutterSide::Right => self.sidebar_width,
                });
                self.resize_drag = Some(ResizeDrag {
                    side,
                    origin_x,
                    initial_width,
                    max_width: resize::feasible_max(window_width, other),
                });
                self.set_resize_cue(side, true);
                Task::none()
            }
            Message::SidebarDragged(cursor_x) => {
                if let Some(drag) = self.resize_drag {
                    let direction = if drag.side == GutterSide::Left {
                        1.0
                    } else {
                        -1.0
                    };
                    let width = resize::drag_width(
                        drag.initial_width,
                        drag.origin_x,
                        cursor_x,
                        direction,
                        drag.max_width,
                    );
                    match drag.side {
                        GutterSide::Left => self.sidebar_width = width,
                        GutterSide::Right => self.right_width = width,
                    }
                }
                Task::none()
            }
            Message::SidebarDragEnd => {
                if let Some(drag) = self.resize_drag.take() {
                    match drag.side {
                        GutterSide::Left => {
                            self.sidebar_width = resize::settle(self.sidebar_width, drag.max_width)
                        }
                        GutterSide::Right => {
                            self.right_width = resize::settle(self.right_width, drag.max_width)
                        }
                    }
                }
                for side in [GutterSide::Left, GutterSide::Right] {
                    self.set_resize_cue(side, self.hovered_resize == Some(side));
                }
                Task::none()
            }
            Message::ResizeZoneEntered(side) => {
                self.hovered_resize = Some(side);
                self.set_resize_cue(side, true);
                Task::none()
            }
            Message::ResizeZoneExited(side) => {
                if self.hovered_resize == Some(side) {
                    self.hovered_resize = None;
                }
                self.set_resize_cue(side, self.resize_drag.is_some_and(|drag| drag.side == side));
                Task::none()
            }
            Message::ResizeFadeTick => {
                self.update_resize_cues();
                Task::none()
            }
        }
    }

    /// Wraps the primary sidebar's content in its "well": a card (rounded,
    /// bordered, `surface`-filled, at the current drag-adjusted width) set
    /// into a recessed gap of `background` color along the window's edge
    /// and the toolbar, so the sidebar reads as nested rather than flush.
    fn sidebar_well<'a>(&self, content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
        let appearance = self.appearance;
        let resize_opacity = self.cue_opacity(GutterSide::Left);
        container(card_with_resize_edge(
            content,
            appearance,
            self.sidebar_width,
            resize_opacity,
            Alignment::End,
        ))
        .padding(
            Padding::default()
                .top(SIDEBAR_WELL_MARGIN)
                .left(SIDEBAR_WELL_MARGIN)
                .bottom(SIDEBAR_WELL_MARGIN),
        )
        .height(Fill)
        .style(move |_| theme::sidebar_well(appearance))
        .into()
    }

    /// The full-height target between the sidebar well and content. Its grip
    /// appears while hovered or dragged, and global events continue the drag.
    fn sidebar_drag_handle(&self, width: f32, both_visible: bool) -> Element<'_, Message> {
        self.drag_handle(GutterSide::Left, width, both_visible)
    }

    fn drag_handle(
        &self,
        side: GutterSide,
        window_width: f32,
        both_visible: bool,
    ) -> Element<'_, Message> {
        let appearance = self.appearance;
        let opacity = self.cue_opacity(side);
        let line = container(Space::new().width(2).height(Fill))
            .style(move |_| theme::resize_handle(appearance, opacity));
        let box_grip = container(svg_icon::<Message>(
            icons::RESIZE_GRIP,
            theme::resize_color(appearance, opacity),
            14.0,
        ))
        .width(18)
        .height(44)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| theme::resize_grip_box(appearance, opacity));
        let mut visual = Stack::new().push(
            container(line)
                .width(Fill)
                .height(Fill)
                .align_x(Alignment::Center),
        );
        if opacity > 0.0 {
            visual = visual.push(center(box_grip).width(Fill).height(Fill));
        }
        let area = mouse_area(container(visual).width(SIDEBAR_HANDLE_WIDTH).height(Fill))
            .interaction(iced::mouse::Interaction::ResizingHorizontally)
            .on_enter(Message::ResizeZoneEntered(side))
            .on_exit(Message::ResizeZoneExited(side));
        PressArea::new(area, move |x| {
            Message::ResizeDragStart(side, x, window_width, both_visible)
        })
        .into()
    }

    fn gutter_tabs<'a>(&self) -> Element<'a, Message> {
        let appearance = self.appearance;
        let tab = |icon, label, active, message| {
            let color = if active {
                theme::colors(appearance).on_accent
            } else {
                theme::colors(appearance).text
            };
            button(
                row![
                    svg_icon(icon, color, 14.0),
                    text(label).size(chrome_size(12.0))
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([7, 10])
            .style(theme::sidebar_row(appearance, active))
            .on_press(message)
        };
        row![
            tab(
                icons::OUTLINE,
                "Outline",
                self.right_tab == RightTab::Outline,
                Message::SelectRightTab(RightTab::Outline)
            ),
            tab(
                icons::INFO,
                "Details",
                self.right_tab == RightTab::Details,
                Message::SelectRightTab(RightTab::Details),
            )
        ]
        .spacing(4)
        .into()
    }

    fn file_list<'a>(
        &'a self,
        root: &'a Path,
        files: &'a [PathBuf],
        query: &'a str,
        selected: Option<&'a Document>,
    ) -> Element<'a, Message> {
        let matches = matching_files(root, files, query);
        let mut list: Column<'_, Message> = column![
            text("FILES · ↑ ↓ TO BROWSE")
                .size(chrome_size(11.0))
                .color(theme::colors(self.appearance).text_muted)
        ]
        .spacing(2);
        if query.trim().is_empty() {
            let tree = FolderNode::from_files(root, files);
            list = list.push(self.folder_tree_rows(root, &tree, root, 0, selected));
        } else {
            for path in &matches {
                let is_selected = self.nav_cursor.as_ref().map_or_else(
                    || selected.is_some_and(|doc| doc.path == **path),
                    |cursor| cursor == *path,
                );
                list = list.push(self.folder_file_row(root, path, is_selected, true, 0));
            }
        }
        if files.is_empty() {
            column![
                text("No Markdown files").size(chrome_size(14.0)),
                text("This folder has no Markdown files to preview.").size(chrome_size(12.0))
            ]
            .spacing(6)
            .into()
        } else if matches.is_empty() {
            column![
                text("No matches").size(chrome_size(14.0)),
                text("Try another file or folder name.").size(chrome_size(12.0))
            ]
            .spacing(6)
            .into()
        } else {
            scrollable(list).height(Fill).into()
        }
    }

    fn folder_panes<'a>(
        &'a self,
        root: &'a Path,
        files: &'a [PathBuf],
        query: &'a str,
        selected: Option<&'a Document>,
        width: f32,
    ) -> Element<'a, Message> {
        let narrow = width < resize::OVERLAY_THRESHOLD;
        let medium = !self.both_gutters_fit(width);
        let show_left = self.sidebar_visible
            && (!medium || self.active_gutter == GutterSide::Left || !self.inspector_visible);
        let show_right = self.inspector_visible
            && (!medium || self.active_gutter == GutterSide::Right || !self.sidebar_visible);
        let left = self.file_list(root, files, query, selected);
        let right: Element<'_, Message> = if self.right_tab == RightTab::Outline {
            selected.map_or_else(
                || text("Select a file to see its outline.").into(),
                |doc| outline_sidebar(&doc.outline, self.appearance),
            )
        } else {
            selected.map_or_else(
                || text("Select a file to see its details.").into(),
                |doc| inspector_panel(doc, self.appearance),
            )
        };
        let right = column![self.gutter_tabs(), right].spacing(12);
        let detail: Element<'_, Message> = match selected {
            Some(doc) => {
                let mut preview = column![].spacing(8).height(Fill);
                if self.find.visible {
                    let position = if self.find.matches.is_empty() {
                        0
                    } else {
                        self.find.active + 1
                    };
                    preview = preview.push(
                        row![
                            text_input("Find in document", &self.find.query)
                                .id(FIND_INPUT)
                                .on_input(Message::FindChanged)
                                .on_submit(Message::FindNext)
                                .width(Fill),
                            text(format!("{position}/{}", self.find.matches.len()))
                                .size(chrome_size(12.0)),
                            button(svg_icon(
                                icons::CHEVRON_UP,
                                theme::colors(self.appearance).text,
                                14.0
                            ))
                            .on_press(Message::FindPrevious),
                            button(svg_icon(
                                icons::CHEVRON_DOWN,
                                theme::colors(self.appearance).text,
                                14.0
                            ))
                            .on_press(Message::FindNext),
                            button(svg_icon(
                                icons::CLOSE,
                                theme::colors(self.appearance).text,
                                14.0
                            ))
                            .on_press(Message::CloseFind),
                        ]
                        .align_y(Alignment::Center)
                        .spacing(8),
                    );
                }
                preview = preview.push(render_markdown(&doc.items, self.appearance, &self.find));
                container(preview)
                    .width(Fill)
                    .height(Fill)
                    .padding(12)
                    .into()
            }
            None => center(
                text(if files.is_empty() {
                    "Choose another folder with Markdown files."
                } else {
                    "Select a file from the sidebar."
                })
                .color(theme::colors(self.appearance).text_muted),
            )
            .into(),
        };
        if narrow {
            let panel = if show_right {
                Some(gutter_card(
                    right,
                    self.appearance,
                    self.right_width.min((width - 20.0).max(0.0)),
                    0.0,
                    false,
                ))
            } else if show_left {
                Some(gutter_card(
                    left,
                    self.appearance,
                    self.sidebar_width.min((width - 20.0).max(0.0)),
                    0.0,
                    false,
                ))
            } else {
                None
            };
            if let Some(panel) = panel {
                Stack::new()
                    .push(detail)
                    .push(
                        container(panel)
                            .width(Fill)
                            .height(Fill)
                            .align_x(if show_right {
                                Alignment::End
                            } else {
                                Alignment::Start
                            }),
                    )
                    .width(Fill)
                    .height(Fill)
                    .into()
            } else {
                detail
            }
        } else {
            let mut panels = row![];
            if show_left {
                panels = panels.push(self.sidebar_well(left));
                panels = panels.push(self.sidebar_drag_handle(width, show_right));
            }
            panels = panels.push(container(detail).width(Fill));
            if show_right {
                panels = panels.push(self.drag_handle(GutterSide::Right, width, show_left));
                panels = panels.push(gutter_card(
                    right,
                    self.appearance,
                    self.right_width,
                    self.cue_opacity(GutterSide::Right),
                    true,
                ));
            }
            panels.into()
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let toolbar = self.toolbar();

        let body: Element<'_, Message> = match &self.mode {
            Mode::Welcome => {
                let mut welcome = column![
                    svg_icon(icons::FILE, theme::colors(self.appearance).file_icon, 40.0),
                    text("Open a Markdown file or folder to get started.").size(chrome_size(18.0)),
                    row![
                        button(text("Open File…").size(chrome_size(13.0)))
                            .on_press(Message::OpenFileClicked),
                        button(text("Open Folder…").size(chrome_size(13.0)))
                            .on_press(Message::OpenFolderClicked),
                    ]
                    .spacing(12),
                    text("Ctrl/⌘O file · Ctrl/⌘Shift+O folder · Ctrl/⌘F find")
                        .size(chrome_size(11.0))
                        .color(theme::colors(self.appearance).text_muted),
                ]
                .spacing(16)
                .align_x(Alignment::Center);
                if !self.recents.is_empty() {
                    welcome = welcome.push(
                        text("RECENT")
                            .size(chrome_size(11.0))
                            .color(theme::colors(self.appearance).text_muted),
                    );
                    for item in &self.recents {
                        welcome = welcome.push(
                            button(
                                column![
                                    text(item.label()).size(chrome_size(14.0)),
                                    text(item.path.display().to_string())
                                        .size(chrome_size(11.0))
                                        .color(theme::colors(self.appearance).text_muted),
                                ]
                                .spacing(2),
                            )
                            .width(420)
                            .on_press(Message::OpenRecent(item.clone())),
                        );
                    }
                }
                center(welcome).into()
            }
            Mode::Folder {
                root,
                files,
                query,
                selected,
            } => Responsive::new(|size| {
                self.folder_panes(root, files, query, selected.as_ref(), size.width)
            })
            .into(),
        };

        let content: Element<'_, Message> = if let Some(error) = &self.error {
            let mut banner = row![text(error.message.clone()).width(Fill)]
                .spacing(8)
                .align_y(Alignment::Center);
            if let Some(retry) = &error.retry {
                banner = banner
                    .push(button(text("Retry").size(chrome_size(13.0))).on_press(retry.clone()));
            }
            banner = banner.push(
                button(text("Dismiss").size(chrome_size(13.0))).on_press(Message::DismissError),
            );
            column![
                container(banner)
                    .padding(8)
                    .style(move |_| theme::error_banner(self.appearance)),
                body,
            ]
            .into()
        } else {
            body
        };

        let status = match &self.mode {
            Mode::Welcome => String::from("Ready"),
            Mode::Folder {
                root,
                files,
                query,
                selected,
            } => {
                let count = if query.trim().is_empty() {
                    format!("{} files", files.len())
                } else {
                    format!(
                        "{} of {} files",
                        matching_files(root, files, query).len(),
                        files.len()
                    )
                };
                if let Some(doc) = selected {
                    format!("{count} · {} headings", doc.outline.len())
                } else {
                    count
                }
            }
        };
        let footer_label = |value| {
            text(value)
                .size(chrome_size(10.0))
                .color(theme::colors(self.appearance).text_muted)
        };
        let footer = container(column![
            container(Space::new().height(1).width(Fill))
                .style(move |_| theme::footer_divider(self.appearance)),
            row![
                footer_label(status).width(Fill),
                footer_label(format!("Markdown Preview · v{}", env!("CARGO_PKG_VERSION"))),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .padding([5, 16]),
        ])
        .width(Fill)
        .style(move |_| theme::footer_panel(self.appearance));
        #[cfg(not(target_os = "macos"))]
        let layout = column![self.menu_bar()];
        #[cfg(target_os = "macos")]
        let layout = column![];
        let layout = layout
            .push(toolbar)
            .push(container(content).height(Fill))
            .push(footer);
        let main = container(layout).style(move |_| container::Style {
            background: Some(iced::Background::Color(
                theme::colors(self.appearance).background,
            )),
            ..container::Style::default()
        });
        #[cfg(not(target_os = "macos"))]
        let main: Element<'_, Message> = if self.active_menu.is_some() {
            Stack::new()
                .push(main)
                .push(
                    container(
                        mouse_area(container(Space::new()).width(Fill).height(Fill))
                            .on_press(Message::DismissMenu),
                    )
                    .width(Fill)
                    .height(Fill)
                    .padding(Padding {
                        top: 34.0,
                        right: 0.0,
                        bottom: 0.0,
                        left: 0.0,
                    }),
                )
                .push(Responsive::new(|size| self.menu_popup(size.width)))
                .into()
        } else {
            main.into()
        };
        #[cfg(target_os = "macos")]
        let main: Element<'_, Message> = main.into();
        if let Some(dialog) = self.dialog {
            Stack::new()
                .push(main)
                .push(center(self.dialog_view(dialog)).width(Fill).height(Fill))
                .into()
        } else {
            main
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn menu_bar(&self) -> Element<'_, Message> {
        let appearance = self.appearance;
        let mut bar = row![].spacing(2).align_y(Alignment::Center);
        for (label, menu) in [
            ("File", AppMenu::File),
            ("View", AppMenu::View),
            ("Help", AppMenu::Help),
        ] {
            let active = self.active_menu == Some(menu);
            let trigger: iced::widget::Button<'_, Message> =
                button(text(label).size(chrome_size(12.0)))
                    .padding([5, 10])
                    .style(move |t, s| theme::menu_bar_button(appearance, active)(t, s))
                    .on_press(Message::ToggleMenu(menu));
            let trigger: Element<'_, Message> = if self.active_menu.is_some() {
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
            .padding([3, 12])
            .style(move |_| theme::toolbar_panel(appearance))
            .into()
    }

    #[cfg(not(target_os = "macos"))]
    fn menu_popup(&self, width: f32) -> Element<'_, Message> {
        let Some(menu) = self.active_menu else {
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
                            self.sidebar_visible,
                            Message::MenuAction(MenuAction::ShowFiles),
                            appearance,
                        ))
                        .push(menu_row(
                            "Show Outline",
                            None,
                            self.inspector_visible && self.right_tab == RightTab::Outline,
                            Message::MenuAction(MenuAction::ShowOutline),
                            appearance,
                        ))
                        .push(menu_row(
                            "Show Details",
                            None,
                            self.inspector_visible && self.right_tab == RightTab::Details,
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
        let popup: Element<'_, Message> = if menu == AppMenu::File && self.recent_menu_open {
            let mut recent = column![].spacing(1);
            if width < 490.0 {
                recent = recent.push(menu_row(
                    "‹  File",
                    None,
                    false,
                    Message::CloseRecentMenu,
                    appearance,
                ));
            }
            for item in &self.recents {
                let label = compact_recent_label(item);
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
            if width < 490.0 {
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
        let popup_width = if menu == AppMenu::File && self.recent_menu_open && width >= 490.0 {
            464.0
        } else {
            230.0
        };
        container(popup)
            .padding(Padding {
                top: 34.0,
                right: 0.0,
                bottom: 0.0,
                left: desired_x.min((width - popup_width).max(0.0)),
            })
            .into()
    }

    fn dialog_view(&self, dialog: Dialog) -> Element<'_, Message> {
        let appearance = self.appearance;
        let (title, lines): (&str, Vec<String>) = match dialog {
            Dialog::About => (
                "About Markdown Preview",
                vec![
                    format!("Version {}", env!("CARGO_PKG_VERSION")),
                    "A desktop viewer for Markdown files and folders.".to_string(),
                ],
            ),
            Dialog::Shortcuts => (
                "Keyboard Shortcuts",
                vec![
                    "Ctrl/⌘O  Open file".to_string(),
                    "Ctrl/⌘Shift+O  Open folder".to_string(),
                    "Ctrl/⌘W  Close current".to_string(),
                    "Ctrl/⌘F  Find in document".to_string(),
                    "Ctrl/⌘G  Next match".to_string(),
                    "Ctrl/⌘Shift+G  Previous match".to_string(),
                    "Ctrl/⌘Shift+F  Search files".to_string(),
                    "Ctrl+Page Up/Down  Switch right panel".to_string(),
                    "Arrow keys  Navigate files and folders".to_string(),
                    "Ctrl/⌘Q  Quit".to_string(),
                ],
            ),
        };
        let mut content = column![text(title).size(chrome_size(19.0))].spacing(12);
        for line in lines {
            content = content.push(text(line).size(chrome_size(13.0)));
        }
        content = content.push(button("Close").on_press(Message::DismissDialog));
        container(content)
            .width(iced::Length::Fixed(390.0))
            .padding(24)
            .style(move |_| theme::dialog_panel(appearance))
            .into()
    }

    /// The unified toolbar: gutter toggles and a cluster
    /// of actions (search, Open With, share) mirroring a
    /// native macOS window's title-bar toolbar.
    fn toolbar(&self) -> Element<'_, Message> {
        Responsive::new(|size| self.toolbar_at_width(size.width))
            .height(iced::Length::Shrink)
            .into()
    }

    fn toolbar_at_width(&self, width: f32) -> Element<'_, Message> {
        let appearance = self.appearance;
        let has_document = self.current_document().is_some();
        let left_showing = self.sidebar_visible
            && (self.both_gutters_fit(width)
                || self.active_gutter == GutterSide::Left
                || !self.inspector_visible);
        let right_showing = self.inspector_visible
            && (self.both_gutters_fit(width)
                || self.active_gutter == GutterSide::Right
                || !self.sidebar_visible);
        let files_active = left_showing;

        let sidebar_toggle: Element<'_, Message> = if matches!(self.mode, Mode::Folder { .. }) {
            tooltip(
                button(svg_icon(
                    icons::SIDEBAR,
                    theme::colors(appearance).text,
                    ICON_SIZE,
                ))
                .padding(6)
                .style(move |t, s| theme::icon_button(appearance, files_active)(t, s))
                .on_press(Message::ToggleSidebar),
                if files_active {
                    "Hide file list"
                } else {
                    "Show file list"
                },
                tooltip::Position::Bottom,
            )
            .into()
        } else {
            Space::new().into()
        };

        #[cfg(not(target_os = "macos"))]
        let open_menu: Element<'_, Message> = button(text("Open…").size(chrome_size(13.0)))
            .padding([6, 10])
            .style(move |t, s| {
                theme::menu_bar_button(appearance, self.active_menu == Some(AppMenu::File))(t, s)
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
            Mode::Folder { query, .. } => search_bar(query, appearance, width >= 900.0),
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
                .on_press(Message::ToggleRightGutter(right_showing)),
                if right_showing {
                    "Hide right gutter"
                } else {
                    "Show right gutter"
                },
                tooltip::Position::Bottom,
            )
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
            "Copy source path",
            tooltip::Position::Bottom,
        );

        let left_controls: Element<'_, Message> = if matches!(self.mode, Mode::Folder { .. }) {
            sidebar_toggle
        } else {
            Space::new().into()
        };

        let content: Element<'_, Message> = if width < 560.0 {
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
        } else if width < 900.0 {
            let actions = row![open_with, share_button, gutter_button]
                .spacing(6)
                .align_y(Alignment::Center);
            let first_row = row![left_controls, open_menu, Space::new().width(Fill), actions]
                .align_y(Alignment::Center)
                .spacing(6);
            column![first_row, search_widget].spacing(6).into()
        } else {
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
        };

        container(content)
            .padding([8, 12])
            .width(Fill)
            .style(move |_| theme::toolbar_panel(appearance))
            .into()
    }
}

fn gutter_card<'a>(
    content: impl Into<Element<'a, Message>>,
    appearance: Appearance,
    width: f32,
    resize_opacity: f32,
    flush_left: bool,
) -> Element<'a, Message> {
    let body: Element<'a, Message> = if flush_left {
        card_with_resize_edge(content, appearance, width, resize_opacity, Alignment::Start)
    } else {
        container(content)
            .width(width)
            .height(Fill)
            .padding(12)
            .style(move |_| theme::sidebar_card(appearance))
            .into()
    };
    container(body)
        .padding(if flush_left {
            Padding::default()
                .top(SIDEBAR_WELL_MARGIN)
                .right(SIDEBAR_WELL_MARGIN)
                .bottom(SIDEBAR_WELL_MARGIN)
        } else {
            Padding::new(SIDEBAR_WELL_MARGIN)
        })
        .height(Fill)
        .style(move |_| theme::sidebar_well(appearance))
        .into()
}

/// Paints the cue over the card's own border, so it does not add a second edge
/// or consume preview width. A half-pixel inset covers the inner border pixel
/// at fractional display scales; the vertical inset keeps rounded corners intact.
fn card_with_resize_edge<'a>(
    content: impl Into<Element<'a, Message>>,
    appearance: Appearance,
    width: f32,
    opacity: f32,
    edge: Alignment,
) -> Element<'a, Message> {
    let card = container(content)
        .width(width)
        .height(Fill)
        .padding(12)
        .style(move |_| theme::sidebar_card(appearance));
    let cue = container(
        container(Space::new().width(1).height(Fill))
            .style(move |_| theme::resize_handle(appearance, opacity)),
    )
    .width(Fill)
    .height(Fill)
    .padding(match edge {
        Alignment::Start => Padding::default().top(10).bottom(10).left(0.5),
        Alignment::End => Padding::default().top(10).bottom(10).right(0.5),
        Alignment::Center => Padding::default().top(10).bottom(10),
    })
    .align_x(edge);
    Stack::new().push(card).push(cue).into()
}

#[cfg(not(target_os = "macos"))]
fn menu_row_with_hover<'a>(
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

#[cfg(not(target_os = "macos"))]
fn menu_row<'a>(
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

#[cfg(not(target_os = "macos"))]
fn menu_divider(appearance: Appearance) -> Element<'static, Message> {
    container(
        container(Space::new().height(1).width(Fill))
            .style(move |_| theme::footer_divider(appearance)),
    )
    .width(Fill)
    .padding([4, 8])
    .into()
}

fn search_bar(query: &str, appearance: Appearance, compact: bool) -> Element<'_, Message> {
    container(
        row![
            svg_icon(icons::SEARCH, theme::colors(appearance).text_muted, 14.0),
            text_input("Search files…", query)
                .id(SEARCH_INPUT)
                .on_input(Message::SearchChanged)
                .size(chrome_size(13.0))
                .style(move |t, s| theme::search_pill_input(appearance)(t, s))
                .width(Fill),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(if compact {
        iced::Length::Fixed(220.0)
    } else {
        Fill
    })
    .padding([6, 12])
    .style(move |_| theme::search_pill(appearance))
    .into()
}

fn outline_sidebar(outline: &[OutlineEntry], appearance: Appearance) -> Element<'_, Message> {
    let colors = theme::colors(appearance);
    if outline.is_empty() {
        return column![
            text("OUTLINE")
                .size(chrome_size(11.0))
                .color(colors.text_muted),
            text("No headings.")
                .size(chrome_size(13.0))
                .color(colors.text_muted),
        ]
        .spacing(12)
        .into();
    }

    let list = outline.iter().fold(
        column![
            text("OUTLINE")
                .size(chrome_size(11.0))
                .color(colors.text_muted)
        ]
        .spacing(2),
        |col, entry| {
            let indent = (entry.level.saturating_sub(1)) as f32 * 12.0;
            col.push(row![
                Space::new().width(indent),
                button(text(entry.title.clone()).size(chrome_size(13.0)))
                    .style(theme::sidebar_row(appearance, false))
                    .padding([7, 8])
                    .width(Fill)
                    .on_press(Message::JumpToHeading(entry.index)),
            ])
        },
    );

    scrollable(list).into()
}

/// Right-hand metadata panel toggled by the toolbar's info button, mirroring
/// the reference app's "Inspector panel" feature.
fn inspector_panel(doc: &Document, appearance: Appearance) -> Element<'_, Message> {
    let colors = theme::colors(appearance);
    let name = doc
        .path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let location = doc
        .path
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let words = doc.raw.split_whitespace().count();
    let headings = doc.outline.len();

    fn row_label<'a>(
        label: &'a str,
        value: String,
        colors: &theme::Colors,
    ) -> Element<'a, Message> {
        column![
            text(label).size(chrome_size(11.0)).color(colors.text_muted),
            text(value).size(chrome_size(13.0)),
        ]
        .spacing(2)
        .into()
    }

    column![
        text("DOCUMENT DETAILS")
            .size(chrome_size(11.0))
            .color(colors.text_muted),
        row_label("Name", name, &colors),
        row_label("Location", location, &colors),
        row_label("Size", human_size(doc.size), &colors),
        row_label(
            "Modified",
            doc.modified_ago().unwrap_or_else(|| "unknown".to_string()),
            &colors
        ),
        row_label("Headings", headings.to_string(), &colors),
        row_label("Words", words.to_string(), &colors),
    ]
    .spacing(14)
    .into()
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} {}", UNITS[unit])
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

struct LocateHeading {
    target: iced::advanced::widget::Id,
    content_y: Option<f32>,
    position: Option<f32>,
}

impl LocateHeading {
    fn new(index: usize) -> Self {
        Self::for_id(format!("document-heading-{index}"))
    }

    fn for_id(id: String) -> Self {
        Self {
            target: id.into(),
            content_y: None,
            position: None,
        }
    }
}

impl iced::advanced::widget::Operation<Option<f32>> for LocateHeading {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation<Option<f32>>),
    ) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        id: Option<&iced::advanced::widget::Id>,
        _bounds: iced::Rectangle,
        content_bounds: iced::Rectangle,
        _translation: iced::Vector,
        _state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if id == Some(&iced::advanced::widget::Id::new(DOC_SCROLL)) {
            self.content_y = Some(content_bounds.y);
        }
    }

    fn container(&mut self, id: Option<&iced::advanced::widget::Id>, bounds: iced::Rectangle) {
        if id == Some(&self.target) {
            self.position = self.content_y.map(|origin| bounds.y - origin);
        }
    }

    fn finish(&self) -> iced::advanced::widget::operation::Outcome<Option<f32>> {
        iced::advanced::widget::operation::Outcome::Some(self.position)
    }
}

fn render_markdown<'a>(
    items: &'a [markdown::Item],
    appearance: Appearance,
    find: &'a FindState,
) -> Element<'a, Message> {
    let settings =
        markdown::Settings::with_style(markdown::Style::from_palette(theme::palette(appearance)));
    let mut content: Column<'_, Message> = column![].spacing(settings.spacing);
    let mut heading_index = 0;
    for (item_index, item) in items.iter().enumerate() {
        let active = find.matches.get(find.active).and_then(|block| {
            (*block == item_index).then(|| {
                find.matches[..find.active]
                    .iter()
                    .filter(|&&i| i == item_index)
                    .count()
            })
        });
        let viewer = FindViewer::new(
            if find.visible { &find.query } else { "" },
            active,
            appearance,
        );
        let rendered: Element<'_, Message> = markdown::view_with([item], settings, &viewer);
        if matches!(item, markdown::Item::Heading(..)) {
            let top_padding = if item_index > 0 {
                settings.text_size.0 / 2.0
            } else {
                0.0
            };
            content = content.push(
                container(container(rendered).id(format!("document-find-{item_index}")))
                    .id(format!("document-heading-{heading_index}"))
                    .padding(Padding {
                        top: top_padding,
                        ..Padding::ZERO
                    }),
            );
            heading_index += 1;
        } else {
            content = content.push(container(rendered).id(format!("document-find-{item_index}")));
        }
    }
    scrollable(container(content).padding(16))
        .id(DOC_SCROLL)
        .width(Fill)
        .height(Fill)
        .into()
}

struct FindViewer<'a> {
    query: &'a str,
    active: Option<usize>,
    appearance: Appearance,
    count: Cell<usize>,
}

impl<'a> FindViewer<'a> {
    fn new(query: &'a str, active: Option<usize>, appearance: Appearance) -> Self {
        Self {
            query,
            active,
            appearance,
            count: Cell::new(0),
        }
    }

    fn spans(
        &self,
        content: &markdown::Text,
        style: markdown::Style,
    ) -> Vec<iced::widget::text::Span<'static, markdown::Uri>> {
        let styled = content.spans(style);
        if self.query.is_empty() {
            return styled.to_vec();
        }
        let visible = styled
            .iter()
            .map(|span| span.text.as_ref())
            .collect::<String>();
        let mut ranges = Vec::new();
        let mut cursor = 0;
        while let Some(offset) = find_ascii_case_insensitive(&visible[cursor..], self.query) {
            let start = cursor + offset;
            let end = start + self.query.len();
            ranges.push(start..end);
            cursor = end;
        }
        let first = self.count.get();
        self.count.set(first + ranges.len());
        let mut output = Vec::new();
        let mut span_start = 0;
        for source in styled.iter() {
            let value = source.text.as_ref();
            let span_end = span_start + value.len();
            let mut boundaries = vec![span_start, span_end];
            for range in &ranges {
                if range.start > span_start && range.start < span_end {
                    boundaries.push(range.start);
                }
                if range.end > span_start && range.end < span_end {
                    boundaries.push(range.end);
                }
            }
            boundaries.sort_unstable();
            boundaries.dedup();
            for pair in boundaries.windows(2) {
                let start = pair[0];
                let end = pair[1];
                let mut part = source.clone();
                part.text = value[start - span_start..end - span_start]
                    .to_string()
                    .into();
                if let Some((index, _)) = ranges
                    .iter()
                    .enumerate()
                    .find(|(_, range)| range.start <= start && end <= range.end)
                {
                    let color = if self.active == Some(first + index) {
                        self.appearance.colors.accent
                    } else {
                        self.appearance.colors.warning
                    };
                    part = part
                        .background(color)
                        .color(self.appearance.colors.on_accent);
                }
                output.push(part);
            }
            if value.is_empty() {
                let mut part = source.clone();
                part.text = String::new().into();
                output.push(part);
            }
            span_start = span_end;
        }
        output
    }
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    haystack.char_indices().map(|(i, _)| i).find(|&i| {
        haystack
            .get(i..i + needle.len())
            .is_some_and(|part| part.eq_ignore_ascii_case(needle))
    })
}

impl<'a> markdown::Viewer<'a, Message> for FindViewer<'a> {
    fn on_link_click(url: markdown::Uri) -> Message {
        Message::LinkClicked(url)
    }

    fn heading(
        &self,
        settings: markdown::Settings,
        level: &'a markdown::HeadingLevel,
        content: &'a markdown::Text,
        index: usize,
    ) -> Element<'a, Message> {
        let size = match level {
            markdown::HeadingLevel::H1 => settings.h1_size,
            markdown::HeadingLevel::H2 => settings.h2_size,
            markdown::HeadingLevel::H3 => settings.h3_size,
            markdown::HeadingLevel::H4 => settings.h4_size,
            markdown::HeadingLevel::H5 => settings.h5_size,
            markdown::HeadingLevel::H6 => settings.h6_size,
        };
        container(
            rich_text(self.spans(content, settings.style))
                .on_link_click(Self::on_link_click)
                .size(size),
        )
        .padding(Padding {
            top: if index > 0 {
                settings.text_size.0 / 2.0
            } else {
                0.0
            },
            ..Padding::ZERO
        })
        .into()
    }

    fn paragraph(
        &self,
        settings: markdown::Settings,
        content: &markdown::Text,
    ) -> Element<'a, Message> {
        rich_text(self.spans(content, settings.style))
            .size(settings.text_size)
            .on_link_click(Self::on_link_click)
            .into()
    }

    fn code_block(
        &self,
        settings: markdown::Settings,
        _language: Option<&'a str>,
        _code: &'a str,
        lines: &'a [markdown::Text],
    ) -> Element<'a, Message> {
        container(
            scrollable(
                container(column(lines.iter().map(|line| {
                    rich_text(self.spans(line, settings.style))
                        .font(settings.style.code_block_font)
                        .size(settings.code_size)
                        .on_link_click(Self::on_link_click)
                        .into()
                })))
                .padding(settings.code_size),
            )
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::default()
                    .width(settings.code_size / 2)
                    .scroller_width(settings.code_size / 2),
            )),
        )
        .width(Fill)
        .padding(settings.code_size / 4)
        .class(<iced::Theme as markdown::Catalog>::code_block())
        .into()
    }

    fn image(
        &self,
        settings: markdown::Settings,
        _url: &'a markdown::Uri,
        _title: &'a str,
        alt: &markdown::Text,
    ) -> Element<'a, Message> {
        container(rich_text(self.spans(alt, settings.style)).on_link_click(Self::on_link_click))
            .padding(settings.spacing.0)
            .class(<iced::Theme as markdown::Catalog>::code_block())
            .into()
    }
}

async fn pick_file() -> Option<PathBuf> {
    let handle = rfd::AsyncFileDialog::new()
        .add_filter("Markdown", MARKDOWN_EXTENSIONS)
        .pick_file()
        .await?;

    Some(handle.path().to_path_buf())
}

async fn pick_folder(config: Config) -> Option<(PathBuf, Vec<PathBuf>)> {
    let handle = rfd::AsyncFileDialog::new().pick_folder().await?;

    let path = handle.path().to_path_buf();
    let files = collect_markdown_files(&path, &config);
    Some((path, files))
}

#[cfg(test)]
mod find_tests {
    use super::*;

    #[test]
    fn counts_rendered_matches_in_nested_markdown() {
        let source = "# Find\n\nA **fi**nd and FIND.\n\n- find in a list\n\n| Name |\n| --- |\n| find |\n\n```text\nfind\n```";
        let items: Vec<_> = markdown::parse(source).collect();
        let settings = markdown::Settings::with_style(markdown::Style::from_palette(
            theme::palette(Appearance::DARK),
        ));
        let counts: Vec<_> = items
            .iter()
            .map(|item| {
                let viewer = FindViewer::new("find", None, Appearance::DARK);
                let _: Element<'_, Message> = markdown::view_with([item], settings, &viewer);
                viewer.count.get()
            })
            .collect();
        assert_eq!(counts.iter().sum::<usize>(), 6);
        assert_eq!(counts.iter().filter(|&&count| count > 0).count(), 5);
    }

    #[test]
    fn search_is_ascii_case_insensitive_and_unicode_safe() {
        assert_eq!(find_ascii_case_insensitive("Café FIND", "find"), Some(6));
        assert_eq!(find_ascii_case_insensitive("Café", "afé"), Some(1));
        assert_eq!(find_ascii_case_insensitive("Café", "fe"), None);
    }
}
