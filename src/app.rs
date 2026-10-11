use crate::config::Config;
use crate::document::Document;
use crate::icons::{self, svg_icon};
use crate::outline::OutlineEntry;
use crate::theme::{self, Appearance};
use crate::walk::{collect_markdown_files, MARKDOWN_EXTENSIONS};
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use iced::widget::{
    button, center, column, container, markdown, mouse_area, pick_list, row, scrollable, text,
    text_input, Column, Space,
};
use iced::{Alignment, Element, Fill, Padding, Task};
use std::path::PathBuf;

const DOC_SCROLL: &str = "document-scroll";
const RELOAD_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(600);
const ICON_SIZE: f32 = 16.0;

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
    EditorOption { name: "Visual Studio Code", command: "code" },
    EditorOption { name: "Cursor", command: "cursor" },
    EditorOption { name: "Zed", command: "zed" },
    EditorOption { name: "Sublime Text", command: "subl" },
    EditorOption { name: "TextEdit / gedit", command: "gedit" },
];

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

struct State {
    mode: Mode,
    error: Option<String>,
    config: Config,
    appearance: Appearance,
    sidebar_visible: bool,
    inspector_visible: bool,
    sidebar_width: f32,
    dragging_sidebar: bool,
}

#[derive(Debug, Clone)]
enum Message {
    OpenFileClicked,
    OpenFolderClicked,
    FileOpened(Result<PathBuf, String>),
    FolderOpened(Result<(PathBuf, Vec<PathBuf>), String>),
    FileSelected(PathBuf),
    SearchChanged(String),
    JumpToHeading(f32),
    LinkClicked(markdown::Uri),
    ReloadPoll,
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers),
    ToggleSidebar,
    ToggleInspector,
    OpenWith(EditorOption),
    CopySource,
    SidebarDragStart,
    SidebarDragged(f32),
    SidebarDragEnd,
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

        // Skip the picker when launched with a path argument, e.g. `markdown-preview-rust ./notes`.
        if let Some(arg) = std::env::args().nth(1) {
            let path = PathBuf::from(arg);
            if path.is_dir() {
                let files = collect_markdown_files(&path, &config);
                return Self {
                    mode: Mode::Folder { root: path, files, query: String::new(), selected: None },
                    error: None,
                    config,
                    appearance,
                    sidebar_visible: true,
                    inspector_visible: false,
                    sidebar_width: SIDEBAR_DEFAULT_WIDTH,
                    dragging_sidebar: false,
                };
            } else if path.is_file() {
                return match Document::open(path) {
                    Ok(doc) => Self {
                        mode: Mode::File(doc),
                        error: None,
                        config,
                        appearance,
                        sidebar_visible: true,
                        inspector_visible: false,
                        sidebar_width: SIDEBAR_DEFAULT_WIDTH,
                        dragging_sidebar: false,
                    },
                    Err(err) => Self {
                        mode: Mode::Welcome,
                        error: Some(err),
                        config,
                        appearance,
                        sidebar_visible: true,
                        inspector_visible: false,
                        sidebar_width: SIDEBAR_DEFAULT_WIDTH,
                        dragging_sidebar: false,
                    },
                };
            }
        }

        Self {
            mode: Mode::Welcome,
            error: None,
            config,
            appearance,
            sidebar_visible: true,
            inspector_visible: false,
            sidebar_width: SIDEBAR_DEFAULT_WIDTH,
            dragging_sidebar: false,
        }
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

        let keyboard = iced::keyboard::listen().map(|event| match event {
            iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
                Message::KeyPressed(key, modifiers)
            }
            _ => Message::KeyPressed(iced::keyboard::Key::Unidentified, iced::keyboard::Modifiers::empty()),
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
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => {
                    Some(Message::SidebarDragEnd)
                }
                _ => None,
            })
        } else {
            iced::Subscription::none()
        };

        iced::Subscription::batch([reload_poll, keyboard, sidebar_drag])
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenFileClicked => Task::perform(pick_file(), Message::FileOpened),
            Message::OpenFolderClicked => {
                Task::perform(pick_folder(self.config.clone()), Message::FolderOpened)
            }
            Message::FileOpened(Ok(path)) => {
                match Document::open(path) {
                    Ok(doc) => {
                        self.error = None;
                        self.mode = Mode::File(doc);
                    }
                    Err(err) => self.error = Some(err),
                }
                Task::none()
            }
            Message::FileOpened(Err(err)) => {
                self.error = Some(err);
                Task::none()
            }
            Message::FolderOpened(Ok((root, files))) => {
                self.error = None;
                self.mode = Mode::Folder { root, files, query: String::new(), selected: None };
                Task::none()
            }
            Message::FolderOpened(Err(err)) => {
                self.error = Some(err);
                Task::none()
            }
            Message::FileSelected(path) => {
                if let Mode::Folder { selected, .. } = &mut self.mode {
                    match Document::open(path) {
                        Ok(doc) => {
                            *selected = Some(doc);
                            self.error = None;
                        }
                        Err(err) => self.error = Some(err),
                    }
                }
                Task::none()
            }
            Message::SearchChanged(new_query) => {
                if let Mode::Folder { query, .. } = &mut self.mode {
                    *query = new_query;
                }
                Task::none()
            }
            Message::JumpToHeading(position) => iced::widget::operation::snap_to(
                DOC_SCROLL,
                iced::widget::operation::RelativeOffset { x: None, y: Some(position) },
            ),
            Message::LinkClicked(uri) => {
                let _ = open::that(uri);
                Task::none()
            }
            Message::ReloadPoll => {
                match &mut self.mode {
                    Mode::File(doc) => {
                        doc.reload_if_changed();
                    }
                    Mode::Folder { selected: Some(doc), .. } => {
                        doc.reload_if_changed();
                    }
                    _ => {}
                }
                Task::none()
            }
            Message::KeyPressed(key, modifiers) => {
                let is_quit = modifiers.control()
                    && matches!(key.as_ref(), iced::keyboard::Key::Character("q"));
                if is_quit {
                    iced::exit()
                } else {
                    Task::none()
                }
            }
            Message::ToggleSidebar => {
                self.sidebar_visible = !self.sidebar_visible;
                Task::none()
            }
            Message::ToggleInspector => {
                self.inspector_visible = !self.inspector_visible;
                Task::none()
            }
            Message::OpenWith(editor) => {
                if let Some(doc) = self.current_document() {
                    if let Err(err) = open::with(&doc.path, editor.command) {
                        self.error = Some(format!("couldn't open with {}: {err}", editor.name));
                    } else {
                        self.error = None;
                    }
                }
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
                self.sidebar_width = (cursor_x - SIDEBAR_WELL_MARGIN)
                    .clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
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
        .padding(Padding::default().top(SIDEBAR_WELL_MARGIN).left(SIDEBAR_WELL_MARGIN).bottom(SIDEBAR_WELL_MARGIN))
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

    fn view(&self) -> Element<'_, Message> {
        let toolbar = self.toolbar();

        let body: Element<'_, Message> = match &self.mode {
            Mode::Welcome => center(
                column![
                    svg_icon(icons::FILE, theme::colors(self.appearance).text_muted, 40.0),
                    text("Open a Markdown file or folder to get started.").size(18),
                    row![
                        button("Open File…").on_press(Message::OpenFileClicked),
                        button("Open Folder…").on_press(Message::OpenFolderClicked),
                    ]
                    .spacing(12),
                ]
                .spacing(16)
                .align_x(Alignment::Center),
            )
            .into(),
            Mode::File(doc) => {
                let mut panels = row![];
                if self.sidebar_visible {
                    panels = panels.push(self.sidebar_well(outline_sidebar(&doc.outline, self.appearance)));
                    panels = panels.push(self.sidebar_drag_handle());
                }
                panels = panels.push(
                    container(render_markdown(&doc.items, self.appearance))
                        .width(Fill)
                        .padding(12),
                );
                if self.inspector_visible {
                    panels = panels.push(inspector_panel(doc, self.appearance));
                }
                panels.into()
            }
            Mode::Folder { files, query, selected, .. } => {
                let matcher = SkimMatcherV2::default();
                let matches: Vec<&PathBuf> = if query.trim().is_empty() {
                    files.iter().collect()
                } else {
                    let mut scored: Vec<(i64, &PathBuf)> = files
                        .iter()
                        .filter_map(|path| {
                            let name = path.file_name()?.to_string_lossy();
                            matcher.fuzzy_match(&name, query).map(|score| (score, path))
                        })
                        .collect();
                    scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
                    scored.into_iter().map(|(_, path)| path).collect()
                };

                let file_list: Column<'_, Message> = matches.iter().fold(
                    column![].spacing(2),
                    |col, path| {
                        let is_selected = selected
                            .as_ref()
                            .map(|doc| &doc.path == *path)
                            .unwrap_or(false);
                        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                        let label = row![
                            svg_icon(
                                icons::FILE,
                                if is_selected {
                                    theme::colors(self.appearance).on_accent
                                } else {
                                    theme::colors(self.appearance).text_muted
                                },
                                14.0,
                            ),
                            text(name),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center);
                        let btn = button(label)
                            .style(theme::sidebar_row(self.appearance, is_selected))
                            .padding([5, 8])
                            .width(Fill)
                            .on_press(Message::FileSelected((*path).clone()));
                        col.push(btn)
                    },
                );

                let mut panels = row![];
                if self.sidebar_visible {
                    panels = panels.push(self.sidebar_well(scrollable(file_list)));
                    panels = panels.push(self.sidebar_drag_handle());
                }

                let detail: Element<'_, Message> = match selected {
                    Some(doc) => {
                        let mut inner = row![
                            container(outline_sidebar(&doc.outline, self.appearance))
                                .width(200)
                                .padding(12)
                                .style(move |_| theme::sidebar_panel(self.appearance)),
                            container(render_markdown(&doc.items, self.appearance)).width(Fill).padding(12),
                        ];
                        if self.inspector_visible {
                            inner = inner.push(inspector_panel(doc, self.appearance));
                        }
                        inner.into()
                    }
                    None => center(
                        text("Select a file from the sidebar.")
                            .color(theme::colors(self.appearance).text_muted),
                    )
                    .into(),
                };

                panels = panels.push(container(detail).width(Fill));
                panels.into()
            }
        };

        let content: Element<'_, Message> = if let Some(error) = &self.error {
            column![
                container(text(error.clone())).padding(8).style(move |_| theme::error_banner(self.appearance)),
                body,
            ]
            .into()
        } else {
            body
        };

        container(column![toolbar, content])
            .style(move |_| container::Style {
                background: Some(iced::Background::Color(theme::colors(self.appearance).background)),
                ..container::Style::default()
            })
            .into()
    }

    /// The unified toolbar: sidebar toggle, document title, and a cluster
    /// of icon actions (search, Open With, inspector, share) mirroring a
    /// native macOS window's title-bar toolbar.
    fn toolbar(&self) -> Element<'_, Message> {
        let appearance = self.appearance;
        let has_document = self.current_document().is_some();

        let sidebar_toggle = button(svg_icon(icons::SIDEBAR, theme::colors(appearance).text, ICON_SIZE))
            .padding(6)
            .style(move |t, s| theme::icon_button(appearance, self.sidebar_visible)(t, s))
            .on_press(Message::ToggleSidebar);

        let title = text(self.breadcrumb()).size(14).font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..iced::Font::DEFAULT
        });

        let search_widget: Element<'_, Message> = match &self.mode {
            Mode::Folder { query, .. } => search_bar(query, appearance),
            _ => Space::new().into(),
        };

        let open_with: Element<'_, Message> = if has_document {
            row![
                svg_icon(icons::EDIT, theme::colors(appearance).text_muted, 14.0),
                pick_list(EDITORS, Option::<EditorOption>::None, Message::OpenWith)
                    .placeholder("Open With")
                    .text_size(13)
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

        let info_button = button(svg_icon(icons::INFO, theme::colors(appearance).text, ICON_SIZE))
            .padding(6)
            .style(move |t, s| theme::icon_button(appearance, self.inspector_visible)(t, s))
            .on_press_maybe(has_document.then_some(Message::ToggleInspector));

        let share_button = button(svg_icon(icons::SHARE, theme::colors(appearance).text, ICON_SIZE))
            .padding(6)
            .style(move |t, s| theme::icon_button(appearance, false)(t, s))
            .on_press_maybe(has_document.then_some(Message::CopySource));

        container(
            row![
                sidebar_toggle,
                title,
                Space::new().width(Fill),
                search_widget,
                open_with,
                info_button,
                share_button,
            ]
            .align_y(Alignment::Center)
            .spacing(10),
        )
        .padding([10, 16])
        .width(Fill)
        .style(move |_| theme::toolbar_panel(appearance))
        .into()
    }
}

fn search_bar(query: &str, appearance: Appearance) -> Element<'_, Message> {
    container(
        row![
            svg_icon(icons::SEARCH, theme::colors(appearance).text_muted, 14.0),
            text_input("Search files…", query)
                .on_input(Message::SearchChanged)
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
        return text("No headings.").size(13).color(colors.text_muted).into();
    }

    let list = outline.iter().fold(
        column![text("OUTLINE").size(11).color(colors.text_muted)].spacing(2),
        |col, entry| {
            let indent = (entry.level.saturating_sub(1)) as f32 * 12.0;
            col.push(
                row![
                    Space::new().width(indent),
                    button(text(entry.title.clone()).size(13))
                        .style(theme::sidebar_row(appearance, false))
                        .padding([3, 6])
                        .width(Fill)
                        .on_press(Message::JumpToHeading(entry.position)),
                ],
            )
        },
    );

    scrollable(list).into()
}

/// Right-hand metadata panel toggled by the toolbar's info button, mirroring
/// the reference app's "Inspector panel" feature.
fn inspector_panel(doc: &Document, appearance: Appearance) -> Element<'_, Message> {
    let colors = theme::colors(appearance);
    let name = doc.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let location = doc
        .path
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let words = doc.raw.split_whitespace().count();
    let headings = doc.outline.len();

    fn row_label<'a>(label: &'a str, value: String, colors: &theme::Colors) -> Element<'a, Message> {
        column![
            text(label).size(11).color(colors.text_muted),
            text(value).size(13),
        ]
        .spacing(2)
        .into()
    }

    container(
        column![
            text("INSPECTOR").size(11).color(colors.text_muted),
            row_label("Name", name, colors),
            row_label("Location", location, colors),
            row_label("Size", human_size(doc.size), colors),
            row_label("Modified", doc.modified_ago().unwrap_or_else(|| "unknown".to_string()), colors),
            row_label("Headings", headings.to_string(), colors),
            row_label("Words", words.to_string(), colors),
        ]
        .spacing(14),
    )
    .width(200)
    .padding(14)
    .style(move |_| theme::sidebar_panel(appearance))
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

fn render_markdown(items: &[markdown::Item], appearance: Appearance) -> Element<'_, Message> {
    scrollable(
        container(
            markdown::view(
                items,
                markdown::Settings::with_style(markdown::Style::from_palette(theme::palette(
                    appearance,
                ))),
            )
            .map(Message::LinkClicked),
        )
        .padding(16),
    )
    .id(DOC_SCROLL)
    .width(Fill)
    .into()
}

async fn pick_file() -> Result<PathBuf, String> {
    let handle = rfd::AsyncFileDialog::new()
        .add_filter("Markdown", MARKDOWN_EXTENSIONS)
        .pick_file()
        .await
        .ok_or_else(|| "no file selected".to_string())?;

    Ok(handle.path().to_path_buf())
}

async fn pick_folder(config: Config) -> Result<(PathBuf, Vec<PathBuf>), String> {
    let handle = rfd::AsyncFileDialog::new()
        .pick_folder()
        .await
        .ok_or_else(|| "no folder selected".to_string())?;

    let path = handle.path().to_path_buf();
    let files = collect_markdown_files(&path, &config);
    Ok((path, files))
}
