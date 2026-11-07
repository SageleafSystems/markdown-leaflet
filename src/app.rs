use crate::config::Config;
use crate::document::Document;
use crate::folder::{
    FolderNode, expand_file_ancestors, matching_files, parent_key, selection_target,
};
use crate::icons::{self, svg_icon};
use crate::outline::OutlineEntry;
use crate::recent::{self, RecentItem, RecentKind};
use crate::theme::{self, Appearance};
use crate::walk::{MARKDOWN_EXTENSIONS, collect_markdown_files};
use iced::widget::{
    Column, Responsive, Space, Stack, button, center, column, container, markdown, mouse_area,
    pick_list, row, scrollable, text, text_input, tooltip,
};
use iced::{Alignment, Element, Fill, Padding, Task};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const DOC_SCROLL: &str = "document-scroll";
const SEARCH_INPUT: &str = "folder-search";
const RELOAD_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(600);
const FOLDER_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_secs(3);
const ICON_SIZE: f32 = 16.0;
/// Multiplier for toolbar, navigation, menus, and panel text. Markdown content keeps its own scale.
const CHROME_FONT_SCALE: f32 = 1.12;
const fn chrome_size(base: f32) -> f32 {
    base * CHROME_FONT_SCALE
}

/// Default/min/max width of the primary (toggleable) sidebar, and the gap
/// that sets it apart from the window edges and toolbar — the "well" it
/// visually sits in. The drag handle reads cursor-x directly, so the
/// margin has to be subtracted back out when computing a new width.
const SIDEBAR_DEFAULT_WIDTH: f32 = 260.0;
const SIDEBAR_MIN_WIDTH: f32 = 180.0;
const SIDEBAR_MAX_WIDTH: f32 = 480.0;
const SIDEBAR_WELL_MARGIN: f32 = 10.0;
const SIDEBAR_HANDLE_WIDTH: f32 = 6.0;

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

#[derive(Debug, Clone, PartialEq, Eq)]
enum OpenTarget {
    File,
    Folder,
    Recent(RecentItem),
}

impl std::fmt::Display for OpenTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::File => "File…  (Ctrl/⌘O)",
            Self::Folder => "Folder…  (Ctrl/⌘Shift+O)",
            Self::Recent(item) => return f.write_str(&item.label()),
        })
    }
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
    File(Document),
    Folder {
        root: PathBuf,
        files: Vec<PathBuf>,
        query: String,
        selected: Option<Document>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutlineSide {
    Left,
    Right,
}

struct State {
    mode: Mode,
    error: Option<ErrorNotice>,
    config: Config,
    appearance: Appearance,
    sidebar_visible: bool,
    outline_visible: bool,
    outline_side: OutlineSide,
    outline_menu_open: bool,
    inspector_visible: bool,
    sidebar_width: f32,
    dragging_sidebar: bool,
    recents: Vec<RecentItem>,
    folder_scan_in_flight: bool,
    expanded_folders: BTreeSet<PathBuf>,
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
    OpenRequested(OpenTarget),
    OpenFileClicked,
    OpenFolderClicked,
    OpenRecent(RecentItem),
    FileOpened(Option<PathBuf>),
    FolderOpened(Option<(PathBuf, Vec<PathBuf>)>),
    FolderPoll,
    FolderScanned(PathBuf, Vec<PathBuf>),
    FileSelected(PathBuf),
    ToggleFolder(PathBuf),
    SearchChanged(String),
    JumpToHeading(usize),
    HeadingLocated(Option<f32>),
    LinkClicked(markdown::Uri),
    ReloadPoll,
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers, bool),
    ToggleSidebar,
    ToggleOutline,
    ToggleOutlineMenu,
    CloseOutlineMenu,
    MoveOutline(OutlineSide),
    ToggleInspector,
    OpenWith(EditorOption),
    CopySource,
    SidebarDragStart,
    SidebarDragged(f32),
    SidebarDragEnd,
    DismissError,
}

/// Detects the OS light/dark preference once at launch. Falls back to the
/// dark palette (the app's original look) when the platform can't say —
/// headless Linux/CI environments included.
fn detect_appearance() -> Appearance {
    match dark_light::detect() {
        Ok(dark_light::Mode::Light) => Appearance::Light,
        _ => Appearance::Dark,
    }
}

impl State {
    fn new() -> Self {
        let config = Config::load();
        let appearance = detect_appearance();
        let mut state = Self {
            mode: Mode::Welcome,
            error: None,
            config,
            appearance,
            sidebar_visible: true,
            outline_visible: true,
            outline_side: OutlineSide::Left,
            outline_menu_open: false,
            inspector_visible: false,
            sidebar_width: SIDEBAR_DEFAULT_WIDTH,
            dragging_sidebar: false,
            recents: recent::load(),
            folder_scan_in_flight: false,
            expanded_folders: BTreeSet::new(),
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
    }

    fn open_file(&mut self, path: PathBuf) {
        match Document::open(path.clone()) {
            Ok(doc) => {
                self.remember(RecentKind::File, doc.path.clone(), None);
                self.mode = Mode::File(doc);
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
        self.remember(RecentKind::Folder, root.clone(), selected_path);
        self.mode = Mode::Folder {
            root,
            files,
            query: String::new(),
            selected,
        };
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
                svg_icon(icons::FILE, colors.text_muted, 14.0),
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
                        svg_icon(icons::FOLDER, colors.text_muted, 16.0),
                        text(name.clone()).size(chrome_size(13.0)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .style(theme::sidebar_row(self.appearance, false))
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
            let is_selected = selected.is_some_and(|doc| doc.path == *file);
            rows = rows.push(self.folder_file_row(root, file, is_selected, false, depth));
        }
        rows
    }

    fn move_file_selection(&mut self, direction: isize) -> Task<Message> {
        let Mode::Folder {
            root,
            files,
            query,
            selected,
        } = &self.mode
        else {
            return Task::none();
        };
        let matches: Vec<PathBuf> = if query.trim().is_empty() {
            let mut visible = Vec::new();
            FolderNode::from_files(root, files).visible_files(
                root,
                &self.expanded_folders,
                &mut visible,
            );
            visible
        } else {
            matching_files(root, files, query)
                .into_iter()
                .cloned()
                .collect()
        };
        let candidates: Vec<_> = matches.iter().collect();
        let selected_path = selected.as_ref().map(|doc| doc.path.as_path());
        let Some(next) = selection_target(&candidates, selected_path, direction) else {
            return Task::none();
        };
        self.update(Message::FileSelected((*next).clone()))
    }

    fn title(&self) -> String {
        match &self.mode {
            Mode::Welcome => "Markdown Preview".to_string(),
            Mode::File(doc) => format!(
                "{} — Markdown Preview",
                doc.path.file_name().unwrap_or_default().to_string_lossy()
            ),
            Mode::Folder { root, .. } => format!(
                "{} — Markdown Preview",
                root.file_name().unwrap_or_default().to_string_lossy()
            ),
        }
    }

    /// Breadcrumb label for the top toolbar: just the file name while
    /// viewing a single file, or `folder ▸ file` while browsing one.
    fn breadcrumb(&self) -> String {
        fn name(path: &std::path::Path) -> std::borrow::Cow<'_, str> {
            path.file_name().unwrap_or_default().to_string_lossy()
        }

        match &self.mode {
            Mode::Welcome => "Markdown Preview".to_string(),
            Mode::File(doc) => name(&doc.path).into_owned(),
            Mode::Folder { root, selected, .. } => match selected {
                Some(doc) => format!("{} ▸ {}", name(root), name(&doc.path)),
                None => name(root).into_owned(),
            },
        }
    }

    /// The document currently on screen, regardless of mode — used by the
    /// toolbar actions (Open With, Share, Inspector) that don't care how
    /// the user got here.
    fn current_document(&self) -> Option<&Document> {
        match &self.mode {
            Mode::Welcome => None,
            Mode::File(doc) => Some(doc),
            Mode::Folder { selected, .. } => selected.as_ref(),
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

        // Only live while a drag is in progress — the sidebar handle sets
        // `dragging_sidebar` on press, and release/move are only meaningful
        // from that point on. Listening globally (rather than through the
        // handle widget itself) is what lets the drag keep tracking once
        // the cursor moves off the handle's narrow hit area.
        let sidebar_drag = if self.dragging_sidebar {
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

        iced::Subscription::batch([reload_poll, folder_poll, keyboard, sidebar_drag])
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenRequested(OpenTarget::File) => {
                Task::perform(pick_file(), Message::FileOpened)
            }
            Message::OpenRequested(OpenTarget::Folder) => {
                Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
            }
            Message::OpenRequested(OpenTarget::Recent(item)) | Message::OpenRecent(item) => {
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
            Message::FolderScanned(scanned_root, scanned_files) => {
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
                let removed_selection = selected
                    .as_ref()
                    .is_some_and(|doc| !scanned_files.contains(&doc.path));
                if removed_selection {
                    *selected = None;
                    self.error = Some(ErrorNotice::new(
                        "The selected file was removed from this folder. Choose another file from the sidebar.",
                        None,
                    ));
                }
                if *files != scanned_files {
                    *files = scanned_files;
                }
                if removed_selection {
                    self.remember(RecentKind::Folder, scanned_root, None);
                }
                Task::none()
            }
            Message::FileSelected(path) => {
                let mut recent_folder = None;
                if let Mode::Folder { selected, .. } = &mut self.mode {
                    match Document::open(path.clone()) {
                        Ok(doc) => {
                            *selected = Some(doc);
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
            Message::ToggleFolder(path) => {
                if !self.expanded_folders.insert(path.clone()) {
                    self.expanded_folders.remove(&path);
                }
                Task::none()
            }
            Message::SearchChanged(new_query) => {
                if let Mode::Folder { query, .. } = &mut self.mode {
                    *query = new_query;
                }
                Task::none()
            }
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
                match &mut self.mode {
                    Mode::File(doc) => {
                        doc.reload_if_changed();
                    }
                    Mode::Folder {
                        selected: Some(doc),
                        ..
                    } => {
                        doc.reload_if_changed();
                    }
                    _ => {}
                }
                Task::none()
            }
            Message::KeyPressed(key, modifiers, captured) => {
                let primary = modifiers.control() || modifiers.command();
                match key.as_ref() {
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                        if self.outline_menu_open =>
                    {
                        self.outline_menu_open = false;
                        Task::none()
                    }
                    iced::keyboard::Key::Character("q" | "Q") if primary => iced::exit(),
                    iced::keyboard::Key::Character("o" | "O") if primary && modifiers.shift() => {
                        Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
                    }
                    iced::keyboard::Key::Character("o" | "O") if primary => {
                        Task::perform(pick_file(), Message::FileOpened)
                    }
                    iced::keyboard::Key::Character("f" | "F")
                        if primary && matches!(self.mode, Mode::Folder { .. }) =>
                    {
                        iced::widget::operation::focus(SEARCH_INPUT)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowDown)
                        if !captured && !primary =>
                    {
                        self.move_file_selection(1)
                    }
                    iced::keyboard::Key::Named(iced::keyboard::key::Named::ArrowUp)
                        if !captured && !primary =>
                    {
                        self.move_file_selection(-1)
                    }
                    _ => Task::none(),
                }
            }
            Message::ToggleSidebar => {
                self.sidebar_visible = !self.sidebar_visible;
                Task::none()
            }
            Message::ToggleOutline => {
                self.outline_visible = !self.outline_visible;
                self.outline_menu_open = false;
                Task::none()
            }
            Message::ToggleOutlineMenu => {
                if self.current_document().is_some() {
                    self.outline_menu_open = !self.outline_menu_open;
                }
                Task::none()
            }
            Message::CloseOutlineMenu => {
                self.outline_menu_open = false;
                Task::none()
            }
            Message::MoveOutline(side) => {
                self.outline_side = side;
                self.outline_visible = true;
                self.outline_menu_open = false;
                Task::none()
            }
            Message::ToggleInspector => {
                self.inspector_visible = !self.inspector_visible;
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
            Message::SidebarDragStart => {
                self.dragging_sidebar = true;
                Task::none()
            }
            Message::SidebarDragged(cursor_x) => {
                self.sidebar_width =
                    (cursor_x - SIDEBAR_WELL_MARGIN).clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
                Task::none()
            }
            Message::SidebarDragEnd => {
                self.dragging_sidebar = false;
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
        container(
            container(content)
                .width(self.sidebar_width)
                .height(Fill)
                .padding(12)
                .style(move |_| theme::sidebar_card(appearance)),
        )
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

    /// The thin draggable strip between the sidebar well and the content
    /// pane. Pressing it starts the global cursor-tracking drag (see
    /// `subscription`); the cursor itself previews the resize affordance.
    fn sidebar_drag_handle(&self) -> Element<'_, Message> {
        mouse_area(
            container(Space::new().width(SIDEBAR_HANDLE_WIDTH).height(Fill))
                .style(move |_| theme::sidebar_well(self.appearance)),
        )
        .interaction(iced::mouse::Interaction::ResizingHorizontally)
        .on_press(Message::SidebarDragStart)
        .into()
    }

    fn document_panes<'a>(&'a self, doc: &'a Document) -> Element<'a, Message> {
        let outline = || {
            gutter_card(
                outline_sidebar(&doc.outline, self.appearance),
                self.appearance,
            )
        };
        let mut panes = row![];
        if self.outline_visible && self.outline_side == OutlineSide::Left {
            panes = panes.push(outline());
        }
        panes = panes.push(
            container(render_markdown(&doc.items, self.appearance))
                .width(Fill)
                .padding(12),
        );
        if self.outline_visible && self.outline_side == OutlineSide::Right {
            panes = panes.push(outline());
        }
        if self.inspector_visible {
            panes = panes.push(gutter_card(
                inspector_panel(doc, self.appearance),
                self.appearance,
            ));
        }
        panes.into()
    }

    fn view(&self) -> Element<'_, Message> {
        let toolbar = self.toolbar();

        let body: Element<'_, Message> = match &self.mode {
            Mode::Welcome => {
                let mut welcome = column![
                    svg_icon(icons::FILE, theme::colors(self.appearance).text_muted, 40.0),
                    text("Open a Markdown file or folder to get started.").size(chrome_size(18.0)),
                    row![
                        button(text("Open File…").size(chrome_size(13.0)))
                            .on_press(Message::OpenFileClicked),
                        button(text("Open Folder…").size(chrome_size(13.0)))
                            .on_press(Message::OpenFolderClicked),
                    ]
                    .spacing(12),
                    text("Ctrl/⌘O file · Ctrl/⌘Shift+O folder · Ctrl/⌘F search")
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
            Mode::File(doc) => self.document_panes(doc),
            Mode::Folder {
                root,
                files,
                query,
                selected,
            } => {
                let matches = matching_files(root, files, query);

                let mut file_list: Column<'_, Message> = column![
                    text("FILES · ↑ ↓ TO BROWSE")
                        .size(chrome_size(11.0))
                        .color(theme::colors(self.appearance).text_muted)
                ]
                .spacing(2);
                if query.trim().is_empty() {
                    let tree = FolderNode::from_files(root, files);
                    file_list = file_list.push(self.folder_tree_rows(
                        root,
                        &tree,
                        root,
                        0,
                        selected.as_ref(),
                    ));
                } else {
                    for path in &matches {
                        let is_selected = selected.as_ref().is_some_and(|doc| doc.path == **path);
                        file_list =
                            file_list.push(self.folder_file_row(root, path, is_selected, true, 0));
                    }
                }

                let file_list: Element<'_, Message> = if files.is_empty() {
                    container(
                        column![
                            text("No Markdown files").size(chrome_size(14.0)),
                            text("This folder has no Markdown files to preview.")
                                .size(chrome_size(12.0))
                                .color(theme::colors(self.appearance).text_muted),
                        ]
                        .spacing(6),
                    )
                    .padding(8)
                    .into()
                } else if matches.is_empty() {
                    container(
                        column![
                            text("No matches").size(chrome_size(14.0)),
                            text("Try another file or folder name.")
                                .size(chrome_size(12.0))
                                .color(theme::colors(self.appearance).text_muted),
                        ]
                        .spacing(6),
                    )
                    .padding(8)
                    .into()
                } else {
                    scrollable(file_list).into()
                };

                let mut panels = row![];
                if self.sidebar_visible {
                    panels = panels.push(self.sidebar_well(file_list));
                    panels = panels.push(self.sidebar_drag_handle());
                }

                let detail: Element<'_, Message> = match selected {
                    Some(doc) => self.document_panes(doc),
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

                panels = panels.push(container(detail).width(Fill));
                panels.into()
            }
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

        let base = container(column![toolbar, content]).style(move |_| container::Style {
            background: Some(iced::Background::Color(
                theme::colors(self.appearance).background,
            )),
            ..container::Style::default()
        });

        if self.outline_menu_open {
            Stack::new()
                .push(base)
                .push(
                    mouse_area(Space::new().width(Fill).height(Fill))
                        .on_press(Message::CloseOutlineMenu),
                )
                .push(
                    Responsive::new(|size| self.outline_menu_overlay(size.width))
                        .width(Fill)
                        .height(Fill),
                )
                .width(Fill)
                .height(Fill)
                .into()
        } else {
            base.into()
        }
    }

    fn outline_menu_overlay(&self, width: f32) -> Element<'_, Message> {
        let appearance = self.appearance;
        let choice = |side: OutlineSide, label: &'static str| {
            button(text(label).size(chrome_size(13.0)))
                .padding([8, 10])
                .width(Fill)
                .style(theme::sidebar_row(appearance, self.outline_side == side))
                .on_press(Message::MoveOutline(side))
        };
        let menu = container(
            column![
                choice(OutlineSide::Left, "Move outline to left gutter"),
                choice(OutlineSide::Right, "Move outline to right gutter"),
            ]
            .spacing(2),
        )
        .width(230)
        .padding(5)
        .style(move |_| theme::outline_menu_panel(appearance));
        let top = if self.outline_side == OutlineSide::Left || width >= 900.0 {
            54.0
        } else if width < 560.0 {
            146.0
        } else {
            100.0
        };
        let gutter_offset = if matches!(self.mode, Mode::Folder { .. }) && self.sidebar_visible {
            self.sidebar_width + SIDEBAR_WELL_MARGIN + SIDEBAR_HANDLE_WIDTH
        } else {
            0.0
        };
        let padding = if self.outline_side == OutlineSide::Left {
            Padding::default()
                .top(top)
                .left((16.0 + gutter_offset).min((width - 246.0).max(0.0)))
        } else {
            Padding::default().top(top).right(16.0)
        };
        container(menu)
            .width(Fill)
            .height(Fill)
            .align_x(if self.outline_side == OutlineSide::Left {
                Alignment::Start
            } else {
                Alignment::End
            })
            .padding(padding)
            .into()
    }

    /// The unified toolbar: sidebar toggle, document title, and a cluster
    /// of icon actions (search, Open With, inspector, share) mirroring a
    /// native macOS window's title-bar toolbar.
    fn toolbar(&self) -> Element<'_, Message> {
        Responsive::new(|size| self.toolbar_at_width(size.width))
            .height(iced::Length::Shrink)
            .into()
    }

    fn toolbar_at_width(&self, width: f32) -> Element<'_, Message> {
        let appearance = self.appearance;
        let has_document = self.current_document().is_some();

        let sidebar_toggle: Element<'_, Message> = if matches!(self.mode, Mode::Folder { .. }) {
            tooltip(
                button(svg_icon(
                    icons::SIDEBAR,
                    theme::colors(appearance).text,
                    ICON_SIZE,
                ))
                .padding(6)
                .style(move |t, s| theme::icon_button(appearance, self.sidebar_visible)(t, s))
                .on_press(Message::ToggleSidebar),
                if self.sidebar_visible {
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

        let title = text(self.breadcrumb())
            .size(chrome_size(14.0))
            .font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..iced::Font::DEFAULT
            });

        let mut open_targets = vec![OpenTarget::File, OpenTarget::Folder];
        open_targets.extend(self.recents.iter().cloned().map(OpenTarget::Recent));
        let open_menu = pick_list(
            open_targets,
            Option::<OpenTarget>::None,
            Message::OpenRequested,
        )
        .placeholder("Open…")
        .text_size(chrome_size(13.0))
        .padding([6, 10])
        .style(move |t, s| theme::pick_list(appearance)(t, s))
        .menu_style(move |_t| theme::menu(appearance));

        let search_widget: Element<'_, Message> = match &self.mode {
            Mode::Folder { query, .. } => search_bar(query, appearance),
            _ => Space::new().into(),
        };

        let open_with: Element<'_, Message> = if has_document {
            row![
                svg_icon(icons::EDIT, theme::colors(appearance).text_muted, 14.0),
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

        let info_button = tooltip(
            button(svg_icon(
                icons::INFO,
                theme::colors(appearance).text,
                ICON_SIZE,
            ))
            .padding(6)
            .style(move |t, s| theme::icon_button(appearance, self.inspector_visible)(t, s))
            .on_press_maybe(has_document.then_some(Message::ToggleInspector)),
            if self.inspector_visible {
                "Hide document details"
            } else {
                "Show document details"
            },
            tooltip::Position::Bottom,
        );

        let outline_button = || -> Element<'_, Message> {
            mouse_area(tooltip(
                button(svg_icon(
                    icons::OUTLINE,
                    theme::colors(appearance).text,
                    ICON_SIZE,
                ))
                .padding(6)
                .style(move |t, s| theme::icon_button(appearance, self.outline_visible)(t, s))
                .on_press_maybe(has_document.then_some(Message::ToggleOutline)),
                if self.outline_visible {
                    "Hide outline · Right click to move"
                } else {
                    "Show outline · Right click to move"
                },
                tooltip::Position::Bottom,
            ))
            .on_right_press(Message::ToggleOutlineMenu)
            .into()
        };

        let share_button = button(svg_icon(
            icons::SHARE,
            theme::colors(appearance).text,
            ICON_SIZE,
        ))
        .padding(6)
        .style(move |t, s| theme::icon_button(appearance, false)(t, s))
        .on_press_maybe(has_document.then_some(Message::CopySource));

        let outline_at_left = self.outline_side == OutlineSide::Left;
        let left_controls: Element<'_, Message> = if matches!(self.mode, Mode::Folder { .. }) {
            let file_control =
                container(sidebar_toggle).width(if self.sidebar_visible && width >= 900.0 {
                    self.sidebar_width + SIDEBAR_WELL_MARGIN + SIDEBAR_HANDLE_WIDTH
                } else {
                    32.0
                });
            let mut controls = row![file_control].align_y(Alignment::Center);
            if outline_at_left {
                controls = controls.push(outline_button());
            }
            controls.into()
        } else if outline_at_left {
            outline_button()
        } else {
            Space::new().into()
        };

        let mut actions = row![open_with, share_button]
            .spacing(10)
            .align_y(Alignment::Center);
        if !outline_at_left {
            actions = actions.push(outline_button());
        }
        actions = actions.push(info_button);

        let content: Element<'_, Message> = if width < 900.0 {
            let first_row = row![
                left_controls,
                open_menu,
                container(title).width(Fill).clip(true),
            ]
            .align_y(Alignment::Center)
            .spacing(10);
            if width < 560.0 {
                column![first_row, search_widget, actions].spacing(8).into()
            } else {
                column![
                    first_row,
                    row![search_widget, Space::new().width(Fill), actions]
                        .align_y(Alignment::Center)
                        .spacing(10)
                ]
                .spacing(8)
                .into()
            }
        } else {
            row![
                left_controls,
                open_menu,
                title,
                Space::new().width(Fill),
                search_widget,
                actions,
            ]
            .align_y(Alignment::Center)
            .spacing(10)
            .into()
        };

        container(content)
            .padding([10, 16])
            .width(Fill)
            .style(move |_| theme::toolbar_panel(appearance))
            .into()
    }
}

fn gutter_card<'a>(
    content: impl Into<Element<'a, Message>>,
    appearance: Appearance,
) -> Element<'a, Message> {
    container(
        container(content)
            .width(200)
            .height(Fill)
            .padding(12)
            .style(move |_| theme::sidebar_card(appearance)),
    )
    .padding(10)
    .height(Fill)
    .style(move |_| theme::sidebar_well(appearance))
    .into()
}

fn search_bar(query: &str, appearance: Appearance) -> Element<'_, Message> {
    container(
        row![
            svg_icon(icons::SEARCH, theme::colors(appearance).text_muted, 14.0),
            text_input("Search files…", query)
                .id(SEARCH_INPUT)
                .on_input(Message::SearchChanged)
                .size(chrome_size(13.0))
                .style(move |t, s| theme::search_pill_input(appearance)(t, s))
                .width(200),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([6, 14])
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
        row_label("Name", name, colors),
        row_label("Location", location, colors),
        row_label("Size", human_size(doc.size), colors),
        row_label(
            "Modified",
            doc.modified_ago().unwrap_or_else(|| "unknown".to_string()),
            colors
        ),
        row_label("Headings", headings.to_string(), colors),
        row_label("Words", words.to_string(), colors),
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
        Self {
            target: format!("document-heading-{index}").into(),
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

fn render_markdown(items: &[markdown::Item], appearance: Appearance) -> Element<'_, Message> {
    let settings =
        markdown::Settings::with_style(markdown::Style::from_palette(theme::palette(appearance)));
    let mut content: Column<'_, Message> = column![].spacing(settings.spacing);
    let mut heading_index = 0;
    for (item_index, item) in items.iter().enumerate() {
        let rendered = markdown::view([item], settings).map(Message::LinkClicked);
        if matches!(item, markdown::Item::Heading(..)) {
            let top_padding = if item_index > 0 {
                settings.text_size.0 / 2.0
            } else {
                0.0
            };
            content = content.push(
                container(rendered)
                    .id(format!("document-heading-{heading_index}"))
                    .padding(Padding {
                        top: top_padding,
                        ..Padding::ZERO
                    }),
            );
            heading_index += 1;
        } else {
            content = content.push(rendered);
        }
    }
    scrollable(container(content).padding(16))
        .id(DOC_SCROLL)
        .width(Fill)
        .into()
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
