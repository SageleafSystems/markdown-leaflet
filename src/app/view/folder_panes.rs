// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::update::copy_modifier_held;
use crate::app::view::toolbar::{maybe_tooltip, tip};
use crate::app::view::{
    CardMetrics, PREVIEW_INSET, TextSetting, docked_margin, gutter_card, inspector_panel,
    outline_sidebar, overlay_margin, render_markdown, render_plugin_document,
};
use crate::app::{
    ContextTarget, DocumentView, FIND_INPUT, Message, SEARCH_INPUT, State, TOOLBAR_CONTROL_HEIGHT,
    chrome_size,
};
use crate::domain::create::is_valid_drop_target;
use crate::domain::document::Document;
use crate::domain::document::DocumentKind;
use crate::domain::folder::{FolderNode, FolderStats, is_highlighted, parent_key};
use crate::domain::git::ChangeKind;
use crate::domain::minimap::Marks;
use crate::domain::nav_git_status::{GutterStatus, NavGitStatus};
use crate::domain::path_label;
use crate::gutter::{GutterSide, LeftTab, RightTab};
use crate::layout::spacing;
use crate::layout::{LayoutPlan, Placement, budget, typography};
use crate::ui::context_area::ContextArea;
use crate::ui::ellipsis_text::{ElidedTooltip, EllipsisText};
use crate::ui::icons::{svg_icon, svg_icon_bold};
use crate::ui::locate_heading::DOC_SCROLL;
use crate::ui::minimap::{self, Minimap};
use crate::ui::nav_drag::{NavDragZone, NavDropOutcome, NavPressState};
use crate::ui::nav_scroll::{NAV_CURSOR, NAV_SCROLL};
use crate::ui::selectable_text::Drag;
use crate::ui::selection_area::SelectionArea;
use crate::ui::slide::{Edge, SlideLayer};
use crate::ui::source_gutter;
use crate::ui::source_highlighter::{self, SourceHighlighter};
use crate::ui::theme::{Appearance, Ends};
use crate::ui::{icons, theme};
use iced::advanced::text::LineHeight;
use iced::widget::{
    Column, Space, button, center, column, container, image, row, scrollable, stack, svg, text,
    text_editor, text_input, tooltip,
};
use iced::{Alignment, Color, ContentFit, Element, Fill, Length, Padding, Pixels};
use std::path::{Path, PathBuf};

/// A mode's body plus, when a gutter is open and would otherwise sit in a
/// row below the toolbar, the floating card for it. Returned separately so
/// [`State::view`] can stack those cards over the toolbar and menu row too,
/// instead of just over the content below them. Built by both
/// [`State::folder_panes`] and [`State::welcome_panes`].
pub(crate) struct PanelBody<'a> {
    pub content: Element<'a, Message>,
    pub left_overlay: Option<Element<'a, Message>>,
    pub right_overlay: Option<Element<'a, Message>>,
}

/// The left gutter's git status card content, when there is one.
type GitFooter<'a> = Element<'a, Message>;

/// How a gutter card is drawn this frame: where, and at what width.
#[derive(Clone, Copy)]
pub(crate) struct CardSlot {
    pub placement: Placement,
    pub width: f32,
}

/// The left/right sidebars, each already wrapped in its floating card where the plan docks or
/// overlays it, plus what `folder_panes` needs to reserve room for a docked one.
struct FolderOverlays<'a> {
    left: Option<Element<'a, Message>>,
    right: Option<Element<'a, Message>>,
    left_docked: bool,
    right_docked: bool,
    left_width: Option<f32>,
    right_width: Option<f32>,
}

impl State {
    /// The card to draw for `side`: the plan's, or the one still sliding out after the plan
    /// hid it. `None` when there is nothing to draw.
    pub(crate) fn card_slot(&self, plan: &LayoutPlan, side: GutterSide) -> Option<CardSlot> {
        match plan.placement(side) {
            Placement::Hidden => self.gutters.slide_held(side).map(|held| CardSlot {
                placement: held.placement,
                width: held.width,
            }),
            placement => Some(CardSlot {
                placement,
                width: plan.width(side),
            }),
        }
    }

    /// Puts `card` at its slid position in a full-size layer. The layer is the same widget at
    /// rest as mid-slide (a different shape would rebuild the card and reset the nav list's
    /// scroll offset), and the card is always laid out at its natural width, so it is moved,
    /// never squeezed, as it nears an edge.
    fn slid_card<'a>(&self, card: Element<'a, Message>, side: GutterSide) -> Element<'a, Message> {
        let edge = match side {
            GutterSide::Left => Edge::Start,
            GutterSide::Right => Edge::End,
        };
        SlideLayer::new(card, edge, self.gutters.slide_progress(side)).into()
    }

    /// A nav label that ends in an ellipsis when it does not fit, and shows in full on hover.
    /// Fills its row by default, for the nav tree's own single-label rows; `shrink` takes only
    /// the room the text needs instead, for a row with something else alongside it to lay out
    /// (the folder tab strip's name-and-hint pair, STORY-018.04).
    pub(super) fn elided_label(
        &self,
        label: String,
        size: f32,
        color: Option<iced::Color>,
        shrink: bool,
    ) -> Element<'static, Message> {
        let mut text = EllipsisText::new(label.clone()).size(chrome_size(size));
        if shrink {
            text = text.shrink();
        }
        if let Some(color) = color {
            text = text.color(color);
        }
        ElidedTooltip::new(text, tip(label, None, self.appearance)).into()
    }

    /// The open workspace's path, pinned above the Files and Recent lists so either one says
    /// where it is. Shortened from the middle to fit, and shown whole on hover.
    pub(crate) fn workspace_heading(&self, root: &Path) -> Element<'static, Message> {
        let mut forms = path_label::forms(root, dirs::home_dir().as_deref()).into_iter();
        let whole = forms.next().unwrap_or_default();
        let text = EllipsisText::new(whole.clone())
            .shorter_forms(forms.collect())
            .size(chrome_size(11.0))
            .color(theme::colors(self.appearance).text_muted);
        ElidedTooltip::new(text, tip(whole, None, self.appearance)).into()
    }

    /// A nav row's leading icon: the decoded, downscaled thumbnail for an image file whose
    /// thumbnail has finished decoding (STORY-054), or the plain file icon otherwise -- while
    /// it's still decoding, failed, or the file isn't an image at all.
    fn nav_file_icon(&self, path: &Path, selected: bool) -> Element<'static, Message> {
        use crate::ui::images::Loaded;
        use crate::ui::thumbnails::ThumbnailSlot;
        let colors = theme::colors(self.appearance);
        if crate::domain::walk::is_image_path(path)
            && let Some(ThumbnailSlot::Ready(loaded)) = self.thumbnails.slot(path)
        {
            let thumb: Element<'static, Message> = match loaded {
                Loaded::Raster(handle) => image(handle.clone())
                    .width(spacing::list::ICON_SLOT)
                    .height(spacing::list::ICON_SLOT)
                    .content_fit(ContentFit::Contain)
                    .into(),
                Loaded::Svg(handle) => svg(handle.clone())
                    .width(spacing::list::ICON_SLOT)
                    .height(spacing::list::ICON_SLOT)
                    .content_fit(ContentFit::Contain)
                    .into(),
            };
            return container(thumb)
                .width(spacing::list::ICON_SLOT)
                .align_x(Alignment::Center)
                .into();
        }
        container(svg_icon(
            icons::FILE,
            if selected {
                colors.on_accent
            } else {
                colors.file_icon
            },
            14.0,
        ))
        .width(spacing::list::ICON_SLOT)
        .align_x(Alignment::Center)
        .into()
    }

    /// What `candidate` resolves to as a drop target for the drag currently underway, if any:
    /// `is_folder` gates whether `candidate` can be one at all (a file row never is).
    fn nav_drop_outcome(&self, candidate: &Path, is_folder: bool) -> NavDropOutcome<Message> {
        match self.nav.drag.as_ref() {
            Some(drag) if is_folder && is_valid_drop_target(&drag.source, candidate) => {
                let destination = candidate.to_path_buf();
                NavDropOutcome {
                    valid: true,
                    on_hover: Message::NavDragHover(Some(destination.clone())),
                    on_drop: Message::NavDropped {
                        source: drag.source.clone(),
                        destination,
                        copy: copy_modifier_held(self.modifiers),
                    },
                }
            }
            _ => NavDropOutcome {
                valid: false,
                on_hover: Message::NavDragHover(None),
                on_drop: Message::NavDragCancelled,
            },
        }
    }

    /// This zone's press/drag state, shared by every row and the root wrapper (STORY-074).
    /// `source` is `None` for the root wrapper, which is a drop target but never a drag source.
    fn nav_press_state(&self, source: Option<&Path>) -> NavPressState {
        NavPressState {
            origin: source.and_then(|source| {
                self.nav
                    .press
                    .as_ref()
                    .filter(|press| press.source == source)
                    .map(|press| press.origin)
            }),
            dragging: self.nav.drag.is_some(),
            copy_held: copy_modifier_held(self.modifiers),
        }
    }

    /// Wraps a nav row's already-built content in the drag gesture for `source` (STORY-074): a
    /// press watched for the drag threshold, and — while any row's drag is underway — whether
    /// `source` is itself a legal destination (`is_folder` gates this; a file is never one).
    fn nav_drag_zone<'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        source: &Path,
        is_folder: bool,
    ) -> Element<'a, Message> {
        let press_source = source.to_path_buf();
        NavDragZone::row(
            content,
            self.nav_press_state(Some(source)),
            move |point| Message::NavPressStarted(press_source.clone(), point),
            Message::NavDragStarted,
            Message::NavDragCancelled,
            self.nav_drop_outcome(source, is_folder),
        )
        .into()
    }

    /// Wraps the nav list's scrollable background in the drag gesture's root/blank-area target
    /// (STORY-074): the only zone that answers a release landing on no row at all, or outside
    /// the nav entirely.
    fn nav_drag_root<'a>(
        &self,
        content: impl Into<Element<'a, Message>>,
        root: &Path,
    ) -> Element<'a, Message> {
        NavDragZone::root(
            content,
            self.nav_press_state(None),
            self.nav_drop_outcome(root, true),
            Message::NavDragCancelled,
            Message::NavDragHover(None),
            self.nav_drag_ghost(),
        )
        .into()
    }

    /// The small floating preview shown beside the cursor while dragging (STORY-075): the
    /// dragged item's icon and name, so the user always sees what's being moved mid-gesture.
    /// Empty while no drag is underway — harmless, since `NavDragZone` only turns this into an
    /// overlay while `dragging` is true.
    fn nav_drag_ghost(&self) -> Element<'static, Message> {
        let Some(drag) = self.nav.drag.as_ref() else {
            return Space::new().into();
        };
        let appearance = self.appearance;
        let colors = theme::colors(appearance);
        let name = drag
            .source
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let (icon, icon_color) = if drag.source.is_dir() {
            (icons::FOLDER, colors.folder_icon)
        } else {
            (icons::FILE, colors.file_icon)
        };
        container(
            row![
                svg_icon(icon, icon_color, 14.0),
                text(name).size(chrome_size(13.0))
            ]
            .spacing(spacing::GAP)
            .align_y(Alignment::Center),
        )
        .padding([spacing::HALF, spacing::UNIT])
        .style(move |_| theme::drag_ghost_panel(appearance))
        .into()
    }

    /// Whether `path`'s row should show the drop-target highlight: already selected, or
    /// currently hovered by a drag (STORY-074). `nav.drag.hover` only ever holds a path that
    /// already passed `is_valid_drop_target`, so an invalid target is never eligible here either.
    fn nav_drop_highlighted(&self, path: &Path, selected: bool) -> bool {
        selected
            || self
                .nav
                .drag
                .as_ref()
                .is_some_and(|drag| drag.hover.as_deref() == Some(path))
    }

    /// This frame's per-file/per-folder git gutter state (STORY-077), built once from `self.git`
    /// rather than per row -- `None` outside a repository, when the gutter column is skipped
    /// entirely (AC4). `pub(crate)` so `State::diff_gutter_status` (STORY-078) can reuse the same
    /// map for the open document instead of re-deriving it.
    pub(crate) fn nav_git_status(&self) -> Option<NavGitStatus> {
        self.git
            .as_ref()
            .map(|status| NavGitStatus::build(status, &self.config.scan_rules()))
    }

    /// The far-right per-file git-status gutter (STORY-077): two fixed slots, left staged
    /// (green), right unstaged (red), sitting outside the row's own highlight button. Reserved
    /// (as empty slots) whenever the workspace is a repository, so a row's width never jumps as
    /// status changes; the column itself only exists when `nav_git_status` is `Some` (no repo,
    /// no column -- AC4).
    fn file_gutter(
        &self,
        nav_git_status: Option<&NavGitStatus>,
        path: &Path,
    ) -> Element<'static, Message> {
        let Some(nav_git_status) = nav_git_status else {
            return Space::new().into();
        };
        let colors = theme::colors(self.appearance);
        let (staged_icon, unstaged_icon, hint) = match nav_git_status.file(path) {
            None => (None, None, None),
            Some(GutterStatus::Conflicted) => {
                (None, Some(icons::WARNING), Some("Conflicted".to_string()))
            }
            Some(GutterStatus::Staged(kind)) => (
                Some(kind_icon(kind)),
                None,
                Some(format!("Staged: {}", kind_label(kind))),
            ),
            Some(GutterStatus::Unstaged(kind)) => (
                None,
                Some(kind_icon(kind)),
                Some(format!("Unstaged: {}", kind_label(kind))),
            ),
            Some(GutterStatus::Both { staged, unstaged }) => (
                Some(kind_icon(staged)),
                Some(kind_icon(unstaged)),
                Some(format!(
                    "Staged: {} / Unstaged: {}",
                    kind_label(staged),
                    kind_label(unstaged)
                )),
            ),
        };
        let gutter = gutter_row(
            staged_icon,
            unstaged_icon,
            colors.git_staged,
            colors.git_unstaged,
        );
        self.with_gutter_hint(gutter, hint)
    }

    /// A folder row's git-status rollup dot (STORY-077 AC#11): green and/or red, whether the
    /// folder is expanded or collapsed. Same reserved-column rule as [`Self::file_gutter`].
    fn folder_gutter(
        &self,
        nav_git_status: Option<&NavGitStatus>,
        path: &Path,
    ) -> Element<'static, Message> {
        let Some(nav_git_status) = nav_git_status else {
            return Space::new().into();
        };
        let colors = theme::colors(self.appearance);
        let rollup = nav_git_status.folder(path);
        let staged = rollup.is_some_and(|r| r.staged);
        let unstaged = rollup.is_some_and(|r| r.unstaged);
        let dot = |present: bool| present.then_some(icons::GIT_FOLDER_DOT);
        let gutter = gutter_row(
            dot(staged),
            dot(unstaged),
            colors.git_staged,
            colors.git_unstaged,
        );
        let sides: Vec<&str> = [staged.then_some("staged"), unstaged.then_some("unstaged")]
            .into_iter()
            .flatten()
            .collect();
        let hint = (!sides.is_empty()).then(|| format!("Contains {} changes", sides.join(" and ")));
        self.with_gutter_hint(gutter, hint)
    }

    /// Wraps a built gutter in its tooltip, when there is one to show (a clean/ignored file or
    /// folder has nothing to hover).
    fn with_gutter_hint(
        &self,
        gutter: Element<'static, Message>,
        hint: Option<String>,
    ) -> Element<'static, Message> {
        match hint {
            Some(hint) => maybe_tooltip(
                gutter,
                tip(hint, None, self.appearance),
                tooltip::Position::Left,
                self.menu_open(),
            ),
            None => gutter,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn folder_file_row(
        &self,
        root: &Path,
        path: &Path,
        selected: bool,
        show_location: bool,
        has_folders: bool,
        depth: usize,
        nav_git_status: Option<&NavGitStatus>,
    ) -> Element<'static, Message> {
        let colors = theme::colors(self.appearance);
        // Being renamed: the field takes the row's place, at the row's own indent.
        if let Some(draft) = self.rename_draft_for(path) {
            let slot = if show_location || !has_folders {
                0.0
            } else {
                spacing::list::CHEVRON_SLOT + spacing::GAP
            };
            return self.rename_row(draft, depth as f32 * spacing::list::TREE_INDENT + slot);
        }
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let mut label = column![self.elided_label(name, 13.0, None, false)]
            .spacing(spacing::list::ROW_GAP)
            .width(Fill);
        if show_location {
            let parent = parent_key(root, path);
            if !parent.as_os_str().is_empty() {
                label = label.push(self.elided_label(
                    parent.display().to_string(),
                    11.0,
                    Some(colors.text_muted),
                    false,
                ));
            }
        }
        let file_icon = self.nav_file_icon(path, selected);
        // In the tree, the chevron's slot stays empty so file icons line up with folder icons. It
        // sits outside the highlight, with the indent, so a file's highlight hugs its own icon
        // and text at every depth, root included. Flat search results have no tree and no slot,
        // and neither does a tree with no folders anywhere: there is no chevron to line up with.
        let slot = if show_location || !has_folders {
            0.0
        } else {
            spacing::list::CHEVRON_SLOT + spacing::GAP
        };
        let content = row![file_icon, label]
            .spacing(spacing::GAP)
            .align_y(Alignment::Center);
        let button = press_to_open(
            content,
            spacing::list::FILE_ROW_PAD,
            Fill,
            theme::sidebar_row(self.appearance, self.nav_drop_highlighted(path, selected)),
            path,
        );
        let button = self.nav_drag_zone(button, path, false);
        // The indent and gutter sit outside the button so the highlight starts at the row's own
        // content and stays flush with its trailing edge.
        let row = row![
            Space::new().width(depth as f32 * spacing::list::TREE_INDENT + slot),
            button,
            self.file_gutter(nav_git_status, path),
        ]
        .align_y(Alignment::Center);
        let target = ContextTarget::NavFile(path.to_path_buf());
        mark_cursor(
            ContextArea::new(row, move |at| Message::OpenContextMenu(target.clone(), at)).into(),
            selected,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn folder_tree_rows(
        &self,
        root: &Path,
        node: &FolderNode,
        path: &Path,
        depth: usize,
        selected: Option<&Document>,
        has_folders: bool,
        nav_git_status: Option<&NavGitStatus>,
    ) -> Column<'static, Message> {
        let colors = theme::colors(self.appearance);
        let mut rows = column![].spacing(spacing::list::TREE_ROW_GAP);
        for (name, child) in node.sorted_folders() {
            let child_path = path.join(name);
            let expanded = self.nav.expanded.contains(&child_path);
            let chevron = if expanded {
                icons::CHEVRON_DOWN
            } else {
                icons::CHEVRON_RIGHT
            };
            let folder_button = button(
                row![
                    svg_icon(chevron, colors.text_muted, spacing::list::CHEVRON_SLOT),
                    svg_icon(
                        icons::FOLDER,
                        if self.nav.cursor.as_deref() == Some(child_path.as_path()) {
                            colors.on_accent
                        } else {
                            colors.folder_icon
                        },
                        16.0
                    ),
                    self.elided_label(name.clone(), 13.0, None, false),
                ]
                .spacing(spacing::GAP)
                .align_y(Alignment::Center),
            )
            .style(theme::sidebar_row(
                self.appearance,
                self.nav_drop_highlighted(
                    &child_path,
                    self.nav.cursor.as_deref() == Some(child_path.as_path()),
                ),
            ))
            .padding(spacing::list::FILE_ROW_PAD)
            .width(Fill)
            .on_press(Message::ToggleFolder(child_path.clone()));
            let folder_button = self.nav_drag_zone(folder_button, &child_path, true);
            let target = ContextTarget::NavFolder(child_path.clone());
            rows = rows.push(match self.rename_draft_for(&child_path) {
                Some(draft) => self.rename_row(draft, depth as f32 * spacing::list::TREE_INDENT),
                None => mark_cursor(
                    ContextArea::new(
                        row![
                            Space::new().width(depth as f32 * spacing::list::TREE_INDENT),
                            folder_button,
                            self.folder_gutter(nav_git_status, &child_path),
                        ]
                        .align_y(Alignment::Center),
                        move |at| Message::OpenContextMenu(target.clone(), at),
                    )
                    .into(),
                    self.nav.cursor.as_deref() == Some(child_path.as_path()),
                ),
            });
            if expanded {
                rows = rows.push(self.folder_tree_rows(
                    root,
                    child,
                    &child_path,
                    depth + 1,
                    selected,
                    has_folders,
                    nav_git_status,
                ));
            }
        }
        for file in &node.files {
            let is_selected = is_highlighted(
                self.nav.cursor.as_deref(),
                selected.map(|doc| doc.path.as_path()),
                file,
            );
            rows = rows.push(self.folder_file_row(
                root,
                file,
                is_selected,
                false,
                has_folders,
                depth,
                nav_git_status,
            ));
        }
        rows
    }

    pub(crate) fn file_list<'a>(
        &'a self,
        root: &'a Path,
        files: &'a [PathBuf],
        query: &'a str,
        selected: Option<&'a Document>,
    ) -> Element<'a, Message> {
        let nav_git_status = self.nav_git_status();
        let nav_git_status = nav_git_status.as_ref();
        let matches = self.visible_matches(root, files, query);
        let mut list: Column<'_, Message> = column![].spacing(spacing::list::TREE_ROW_GAP);
        if self.nav.layout.is_flat(query) {
            for path in &matches {
                let is_selected = is_highlighted(
                    self.nav.cursor.as_deref(),
                    selected.map(|doc| doc.path.as_path()),
                    path,
                );
                list = list.push(self.folder_file_row(
                    root,
                    path,
                    is_selected,
                    true,
                    false,
                    0,
                    nav_git_status,
                ));
            }
        } else {
            let tree = FolderNode::from_files(root, files);
            let has_folders = !tree.folders.is_empty();
            list = list.push(self.folder_tree_rows(
                root,
                &tree,
                root,
                0,
                selected,
                has_folders,
                nav_git_status,
            ));
        }
        if files.is_empty() {
            column![
                text("No Markdown files").size(chrome_size(14.0)),
                text("This folder has no Markdown files to preview.").size(chrome_size(12.0))
            ]
            .spacing(spacing::GAP)
            .into()
        } else if matches.is_empty() {
            column![
                text("No matches").size(chrome_size(14.0)),
                text("Try another file or folder name.").size(chrome_size(12.0))
            ]
            .spacing(spacing::GAP)
            .into()
        } else {
            // Rows claim their own right-clicks; whatever is left, the list's padding and the
            // empty space below the last row, opens the menu for the root.
            // The right gutter leaves the scrollbar its own strip instead of letting it draw
            // over a row's rounded right edge; the scrollbar's own width fits inside it.
            let scroll = scrollable(
                container(list)
                    .width(Fill)
                    .padding(Padding::default().right(spacing::list::SCROLL_GUTTER)),
            )
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new()
                    .width(spacing::list::SCROLLBAR_WIDTH)
                    .margin(spacing::list::SCROLLBAR_MARGIN)
                    .scroller_width(spacing::list::SCROLLBAR_WIDTH),
            ))
            .id(NAV_SCROLL)
            .width(Fill)
            .height(Fill);
            ContextArea::new(self.nav_drag_root(scroll, root), |at| {
                Message::OpenContextMenu(ContextTarget::NavBlank, at)
            })
            .into()
        }
    }

    /// The name field while a new item is being named, pinned to the top of the nav so it's never
    /// scrolled out of view by a long tree. The New button that used to sit here lives in the nav
    /// header now (`State::new_item_button`).
    fn nav_new_item_field(&self) -> Element<'static, Message> {
        self.nav
            .draft
            .as_ref()
            .filter(|draft| draft.rename.is_none() && self.draft_inline())
            .map_or_else(|| Space::new().into(), |draft| self.draft_footer(draft))
    }

    /// The Find bar above the preview: the query, the match counter and the step and close buttons.
    fn find_bar(&self) -> Element<'_, Message> {
        let position = if self.find.matches.is_empty() {
            0
        } else {
            self.find.active + 1
        };
        container(
            row![
                // No `.on_submit`: Enter and Shift+Enter are
                // keymap bindings (`Scope::Find`), so the
                // global key handler tells them apart.
                text_input("Find in document", &self.find.query)
                    .id(FIND_INPUT)
                    .on_input(Message::FindChanged)
                    .width(Fill),
                text(format!("{position}/{}", self.find.matches.len())).size(chrome_size(12.0)),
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
        )
        .padding(Padding {
            top: 8.0,
            right: PREVIEW_INSET,
            bottom: 8.0,
            left: PREVIEW_INSET,
        })
        .into()
    }

    /// The source editor, shown in place of the preview/source view while in Edit mode (issue
    /// #84): a row of Markdown-formatting buttons above the editable text. Returns an empty
    /// space if there is no open session — `view`'s caller only takes this branch when there
    /// is, but a defensive fallback avoids a panic if that ever drifts.
    /// The source editor, on the same scroll frame, padding and (for Markdown) line-number
    /// gutter as View Source (STORY-072.07): a `Shrink`-height `text_editor` inside our own
    /// `scrollable`, since the widget keeps its own scroll offset private and a gutter cannot
    /// follow it otherwise (STORY-072.06's spike). The gutter's row heights are measured with
    /// `ui::source_gutter`, a throwaway `Paragraph` per line built from the same font, size,
    /// line height and width the editor itself wraps at, so the two agree exactly.
    fn source_editor<'a>(
        &'a self,
        measure: f32,
        plain: bool,
        // Marked when the Find bar is closed: the folder search's content query.
        highlight: &str,
    ) -> Element<'a, Message> {
        let Some(edit) = &self.edit else {
            return Space::new().into();
        };
        let appearance = self.appearance;
        let size = typography::SOURCE_TEXT_SIZE * self.zoom;
        let font = crate::ui::fonts::mono();
        let colors = theme::colors(appearance);
        let line_height = LineHeight::Relative(typography::source_ratio(size, measure));
        let highlighting = source_highlighter::Settings {
            syntax: (!plain).then(|| iced::highlighter::Settings {
                theme: crate::ui::syntax::theme_for(appearance),
                token: "md".to_string(),
            }),
            query: if self.find.visible {
                self.find.query.clone()
            } else {
                highlight.to_string()
            },
            active: self.active_match().filter(|_| self.find.visible),
            font,
            match_color: colors.accent,
            active_color: colors.warning,
        };
        // Plain text keeps no gutter (STORY-072.02's rule carried over from View Source), so
        // its editor keeps the full measure instead of giving width to an empty column.
        let source_gutter::Layout {
            gutter_width,
            heights,
            ..
        } = source_gutter::layout(
            &edit.content,
            measure,
            plain,
            font,
            Pixels(size),
            line_height,
        );
        let editor = text_editor(&edit.content)
            .id(crate::app::DOCUMENT_EDITOR)
            .font(font)
            .size(size)
            .line_height(line_height)
            .highlight_with::<SourceHighlighter>(highlighting, |format, _theme| *format)
            .height(Length::Shrink)
            // The outer container carries all the padding, so this must be zero: `text_editor` defaults to `Padding::new(5.0)`,
            // which would otherwise narrow its wrap width below what the gutter measures.
            .padding(0)
            .style(move |theme, status| theme::source_editor(appearance)(theme, status))
            .on_action(Message::EditorAction);
        // A focused editor claims every key it binds. Read-only, it must leave `E`, the
        // arrows and the rest to the app.
        let editor = if self.editing {
            editor
        } else {
            editor.key_binding(|press| {
                text_editor::Binding::from_key_press(press).filter(|binding| {
                    matches!(
                        binding,
                        text_editor::Binding::Copy
                            | text_editor::Binding::SelectAll
                            | text_editor::Binding::Select(_)
                    )
                })
            })
        };
        let body: Element<'_, Message> = match gutter_width {
            Some(gutter_width) => {
                let number_width = heights.len().max(1).to_string().len();
                let mut numbers = Column::new().spacing(0).width(Length::Fixed(gutter_width));
                for (index, row_height) in heights.into_iter().enumerate() {
                    numbers = numbers.push(
                        container(
                            text(format!("{:>number_width$}", index + 1))
                                .font(font)
                                .size(size)
                                .line_height(line_height)
                                .color(colors.text_muted),
                        )
                        .height(Length::Fixed(row_height)),
                    );
                }
                row![numbers, editor]
                    .spacing(spacing::UNIT)
                    .width(Fill)
                    .into()
            }
            None => editor.into(),
        };
        let scrolled = scrollable(container(body).padding(Padding {
            top: spacing::units(2.0),
            right: budget::SCROLLBAR_CLEARANCE,
            bottom: spacing::units(2.0),
            left: budget::TEXT_INSET,
        }))
        .id(DOC_SCROLL)
        .on_scroll(Message::PreviewScrolled)
        .width(Fill)
        .height(Fill);
        // Drag-past-the-edge auto-scroll, as over the preview:
        // `SelectionArea` only needs raw mouse events over this frame, so it does not care
        // that the editor keeps its own selection internally rather than through
        // `domain::selection::Selection` — `editor_action` sets `self.selecting` the same way
        // a `SelectableText` leaf would, and `SelectionArea` itself sees every button release
        // no matter which widget underneath captured it, so this needs no editor-specific
        // release handling of its own.
        let scrolled = SelectionArea::new(
            scrolled,
            self.selecting,
            Message::SelectionPressedBlank,
            Message::SelectionEnded,
            Message::SelectionAutoScroll,
        );
        let bar = if self.editing {
            self.markdown_toolbar()
        } else {
            self.read_only_strip()
        };
        // Wrapped in both states: a change of shape would reset the scroll position.
        let scrolled = ContextArea::new(scrolled, |at| {
            Message::OpenContextMenu(ContextTarget::Preview, at)
        });
        column![bar, scrolled].height(Fill).into()
    }

    /// The preview pane's read-only Diff view (STORY-078): a unified diff of the open file
    /// against `HEAD`, additions/removals tinted with the same `git_staged`/`git_unstaged`
    /// colors as the file-nav gutter (STORY-077) -- no new palette roles. Static rows, not the
    /// `text_editor` surface: there is nothing to edit, select, or find here in v1 (see the spec
    /// doc's Out of scope), so unlike `source_editor` this has no gutter, no `DOC_SCROLL` id, and
    /// no scroll-position continuity with Preview/Source.
    fn diff_pane(&self, measure: f32) -> Element<'_, Message> {
        let colors = theme::colors(self.appearance);
        let size = typography::SOURCE_TEXT_SIZE * self.zoom;
        let font = crate::ui::fonts::mono();
        let line_height = LineHeight::Relative(typography::source_ratio(size, measure));
        let Some(lines) = &self.diff_lines else {
            let label = if self.diff_loading {
                "Loading diff…"
            } else {
                ""
            };
            return container(text(label).font(font).size(size).color(colors.text_muted))
                .padding(spacing::CARD_PAD)
                .into();
        };
        let mut rows = Column::new();
        for line in lines {
            rows = rows.push(diff_row(line, colors, font, size, line_height));
        }
        scrollable(container(rows).padding(Padding {
            top: spacing::units(2.0),
            right: budget::SCROLLBAR_CLEARANCE,
            bottom: spacing::units(2.0),
            left: budget::TEXT_INSET,
        }))
        .width(Fill)
        .height(Fill)
        .into()
    }

    /// Stands where the toolbar does while read-only, at the same height, so that starting to
    /// edit moves no text.
    fn read_only_strip(&self) -> Element<'_, Message> {
        let key = crate::domain::keymap::label_for(
            crate::domain::keymap::Command::StartEdit,
            cfg!(target_os = "macos"),
        )
        .unwrap_or_default();
        let color = theme::colors(self.appearance).text_muted;
        row![
            button(
                text(format!("Read-only · {key} to edit"))
                    .size(chrome_size(12.0))
                    .color(color)
            )
            .padding([spacing::HALF, spacing::UNIT])
            .style(button::text)
        ]
        .padding([spacing::HALF, PREVIEW_INSET])
        .into()
    }

    /// The formatting toolbar above the editor (issue #84 follow-up): plain text buttons, since
    /// this is meant as a simple, low-ceremony set of common insertions rather than a full
    /// Markdown-editing ribbon.
    fn markdown_toolbar(&self) -> Element<'_, Message> {
        use crate::domain::edit::MarkdownInsert;
        let appearance = self.appearance;
        let button = |label: &'static str, kind: MarkdownInsert| {
            button(text(label).size(chrome_size(12.0)))
                .padding([spacing::HALF, spacing::UNIT])
                .style(move |t, s| {
                    theme::icon_button_ends(appearance, false, Ends::Both, 4.0)(t, s)
                })
                .on_press(Message::InsertMarkdown(kind))
        };
        row![
            button("B", MarkdownInsert::Bold),
            button("I", MarkdownInsert::Italic),
            button("Code", MarkdownInsert::Code),
            button("H", MarkdownInsert::Heading),
            button("List", MarkdownInsert::BulletList),
            button("Quote", MarkdownInsert::Quote),
            button("Link", MarkdownInsert::Link),
        ]
        .spacing(spacing::GAP_TIGHT)
        .padding([spacing::HALF, PREVIEW_INSET])
        .into()
    }

    /// Whether the minimap strip actually has something to show right now: the setting is on,
    /// the document overflows its viewport, and there are blocks to draw bars for. The text's
    /// right inset must track this exactly (see `reserve_right` below), or the strip's hidden
    /// space becomes a gap the text doesn't fill (issue #136).
    pub(crate) fn minimap_visible(&self) -> bool {
        self.reading_layout.is_none()
            && self.config.preview.minimap
            && self.minimap.geometry.content_height > self.minimap.geometry.viewport_height
            && !self.minimap.blocks.is_empty()
    }

    /// The preview's scrolled content, with the minimap strip laid over it when it has
    /// something to show.
    fn with_minimap<'a>(&'a self, scroller: Element<'a, Message>) -> Element<'a, Message> {
        if !self.minimap_visible() {
            return scroller;
        }
        let geometry = self.minimap.geometry;
        let searching: &[usize] = if self.find.visible {
            &self.find.matches
        } else {
            &[]
        };
        let marks = Marks::new(
            &self.minimap.blocks,
            geometry.offset,
            searching,
            self.find.active,
        );
        let (bars, slider) = (geometry.bars(&self.minimap.blocks), geometry.slider());
        // The scrollbar stays on the preview's right edge; the strip is laid over
        // the scrollable just inside it, and the text keeps clear of it.
        let strip = row![
            Space::new().width(Fill),
            Minimap::new(
                bars,
                slider,
                theme::colors(self.appearance),
                Message::MinimapSeek,
            )
            .with_marks(marks),
            Space::new().width(minimap::SCROLLBAR_WIDTH),
        ];
        // Only the scrollable is stacked, so the find bar above it stays clear.
        stack![scroller, strip].width(Fill).height(Fill).into()
    }

    /// The left (files/recent) and right (outline/inspector) sidebar contents, before either is
    /// wrapped in a floating card.
    fn folder_sidebars<'a>(
        &'a self,
        root: &'a Path,
        files: &'a [PathBuf],
        query: &'a str,
        selected: Option<&'a Document>,
    ) -> (
        Element<'a, Message>,
        Element<'a, Message>,
        Option<GitFooter<'a>>,
    ) {
        let (left, left_footer): (Element<'a, Message>, Option<GitFooter<'a>>) =
            if self.gutters.left_tab == LeftTab::Recent {
                // The "other workspaces" card is a sibling of the Recent card, not nested inside
                // it, the same `footer` slot the Files tab's git status uses below (STORY-069
                // AC#1).
                (self.recent_panel(), self.recent_footer())
            } else {
                let nav = column![
                    self.workspace_heading(root),
                    self.nav_new_item_field(),
                    self.file_list(root, files, query, selected),
                ]
                .spacing(spacing::GAP)
                .height(Fill)
                .into();
                // Only the Files tab carries the git status card — the Recent tab's entries are
                // external documents outside the open workspace, so a repo status there would be
                // either wrong (another repo) or meaningless (no repo). It is a sibling card at
                // the gutter's own root, not nested inside the nav's card (see `gutter_card`'s
                // `footer` parameter).
                (nav, self.git_footer())
            };
        let right: Element<'_, Message> = if self.gutters.right_tab == RightTab::Outline {
            selected.map_or_else(
                || text("Select a file to see its outline.").into(),
                |doc| outline_sidebar(&doc.outline, self.appearance),
            )
        } else {
            selected.map_or_else(
                || text("Select a file to see its details.").into(),
                |doc| {
                    inspector_panel(
                        doc,
                        self.menus.stats_format,
                        &self.copy_flash,
                        self.appearance,
                    )
                },
            )
        };
        (left, right, left_footer)
    }

    /// The selected document's preview or source, a "No matches" placeholder while a folder
    /// search comes up empty (issue #98), a loading indicator while a file is opening (or
    /// `MARKDOWN_LEAFLET_DEMO_LOADING` forces it on, debug builds only), the highlighted folder's
    /// stats when the nav cursor sits on a folder rather than a file (issue #103), or the usual
    /// placeholder otherwise.
    fn folder_detail<'a>(
        &'a self,
        root: &Path,
        files: &[PathBuf],
        query: &str,
        selected: Option<&'a Document>,
    ) -> Element<'a, Message> {
        #[cfg(debug_assertions)]
        if State::demo_loading() {
            return self.loading_indicator();
        }
        if let Some(preview) = &self.image_preview {
            return self.image_preview_pane(preview);
        }
        let searching_blank =
            !query.trim().is_empty() && self.visible_matches(root, files, query).is_empty();
        if selected.is_none() && !searching_blank {
            // A file load is in flight, or the nav cursor already sits on a file and is only
            // waiting out the keyboard debounce before one starts (`move_nav_selection`): either
            // way there is no older document left to keep showing, so the leaf mark stands in
            // rather than flashing "Select a file" first (issue #103).
            let cursor_targets_file = self
                .nav
                .cursor
                .as_deref()
                .is_some_and(|cursor| files.iter().any(|file| file.as_path() == cursor));
            if self.nav.loading || cursor_targets_file {
                return self.loading_indicator();
            }
            let cursor_folder = self.nav.cursor.as_deref().and_then(|cursor| {
                let stats = FolderNode::from_files(root, files)
                    .find(root, cursor)?
                    .stats();
                Some((cursor, stats))
            });
            if let Some((cursor, stats)) = cursor_folder {
                return self.folder_stats_panel(cursor, stats);
            }
        }
        match selected.filter(|_| !searching_blank) {
            Some(doc) => {
                let text_measure = self.source_text_measure();
                let mut preview = column![].height(Fill);
                if self.find.visible {
                    preview = preview.push(self.find_bar());
                }
                let drag = Drag {
                    selecting: self.selecting,
                    autoscrolling: self.selecting && self.autoscroll != 0.0,
                };
                // No padding at all: the scrollbar sits on the pane's edge, and the scrolled text
                // runs under the toolbar and to the window's bottom, so it is cut off cleanly
                // instead of leaving a gap. The text inset lives in the scrolled content (see
                // `render_markdown`).
                let highlight = self.content_highlight(&doc.path, query);
                preview = preview.push(if self.showing_editor() && self.edit.is_some() {
                    self.source_editor(text_measure, doc.kind == DocumentKind::Text, highlight)
                } else {
                    match self.document_view {
                        DocumentView::Preview if doc.kind == DocumentKind::Plugin => {
                            let elements = doc.plugin.as_ref().map_or(&[][..], |p| &p.elements[..]);
                            render_plugin_document(
                                elements,
                                self.appearance,
                                self.zoom,
                                self.selection,
                                drag,
                            )
                        }
                        DocumentView::Preview => {
                            let (items, raw): (&[iced::widget::markdown::Item], &str) = self
                                .edit
                                .as_ref()
                                .and_then(crate::domain::edit::EditSession::rendered)
                                .map_or((&doc.items, doc.raw.as_str()), |(raw, items, _)| {
                                    (items, raw)
                                });
                            let markdown_file = doc.kind == DocumentKind::Markdown;
                            let scroller = render_markdown(
                                (items, raw),
                                self.appearance,
                                (&self.find, highlight),
                                self.selection,
                                drag,
                                TextSetting {
                                    measure: text_measure,
                                    font: self.config.preview.font,
                                    reserve_right: if self.minimap_visible() {
                                        minimap::WIDTH
                                    } else {
                                        0.0
                                    },
                                    zoom: self.zoom,
                                    focused: self
                                        .focused
                                        .and_then(|index| self.focus_targets.get(index))
                                        .copied(),
                                    frontmatter: markdown_file && self.config.preview.frontmatter,
                                    line_numbers: markdown_file && self.config.preview.line_numbers,
                                },
                                (&self.images, &self.diagrams, &self.diagrams_shown_as_source),
                            );
                            self.with_minimap(scroller)
                        }
                        // Shown by `source_editor` above.
                        DocumentView::Source => Space::new().into(),
                        DocumentView::Diff => self.diff_pane(text_measure),
                    }
                });
                let alpha = self.edit_border.value();
                let appearance = self.appearance;
                let pane: Element<'_, Message> = if self.fullscreen {
                    center(container(preview).width(Fill).max_width(860.0))
                        .width(Fill)
                        .height(Fill)
                        .into()
                } else {
                    container(preview).width(Fill).height(Fill).into()
                };
                // The border is a layer over the pane, always present (clear at alpha 0), so
                // entering Edit mode moves no pixels and the widget tree keeps one shape
                // (issue #122). It takes no events.
                iced::widget::Stack::new()
                    .push(pane)
                    .push(
                        container(Space::new())
                            .width(Fill)
                            .height(Fill)
                            .style(move |_| theme::edit_border_style(appearance, alpha)),
                    )
                    .into()
            }
            None => center(
                text(if searching_blank {
                    "No matches"
                } else if files.is_empty() {
                    "Choose another folder with Markdown files."
                } else {
                    "Select a file from the sidebar."
                })
                .color(theme::colors(self.appearance).text_muted),
            )
            .into(),
        }
    }

    /// What the preview shows for a folder highlighted in the nav instead of an open file
    /// (issue #103): its name and how much is inside it, so the pane isn't simply blank.
    fn folder_stats_panel<'a>(&'a self, path: &Path, stats: FolderStats) -> Element<'a, Message> {
        let colors = theme::colors(self.appearance);
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        let plural = |count: usize, word: &str| {
            format!("{count} {word}{}", if count == 1 { "" } else { "s" })
        };
        center(
            column![
                svg_icon(icons::FOLDER, colors.folder_icon, 32.0),
                text(name).size(chrome_size(15.0)).color(colors.text),
                text(plural(stats.direct_folders, "subfolder"))
                    .size(chrome_size(12.0))
                    .color(colors.text_muted),
                text(plural(stats.direct_files, "file"))
                    .size(chrome_size(12.0))
                    .color(colors.text_muted),
                text(format!(
                    "{} total, {} Markdown",
                    plural(stats.total_files, "file"),
                    stats.markdown_files
                ))
                .size(chrome_size(12.0))
                .color(colors.text_muted),
            ]
            .spacing(spacing::GAP)
            .align_x(Alignment::Center),
        )
        .into()
    }

    /// The app's own leaf mark, shown while a file loads with nothing older left to display
    /// (issue #103), instead of the "Select a file" placeholder flashing for an instant.
    fn loading_indicator(&self) -> Element<'_, Message> {
        let handle = svg::Handle::from_memory(
            include_bytes!("../../../assets/brand/markdown-leaflet-icon-small.svg").as_slice(),
        );
        center(
            column![
                svg(handle).width(40).height(40),
                text("Loading…")
                    .size(chrome_size(12.0))
                    .color(theme::colors(self.appearance).text_muted),
            ]
            .spacing(spacing::GAP)
            .align_x(Alignment::Center),
        )
        .into()
    }

    /// The dedicated, read-only pane for a nav-selected image (STORY-054): the decoded image
    /// scaled to fit, or a loading/error state while it decodes off the UI thread. Never part
    /// of the editable document pipeline — find-in-document, selection and Edit mode all stay
    /// text-only; this is just a picture and its name.
    fn image_preview_pane<'a>(
        &'a self,
        preview: &'a crate::ui::images::ImagePreview,
    ) -> Element<'a, Message> {
        use crate::ui::images::{ImagePreviewState, Loaded};
        let colors = theme::colors(self.appearance);
        let name = preview.path.file_name().map_or_else(
            || preview.path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        match &preview.state {
            ImagePreviewState::Loading => self.loading_indicator(),
            ImagePreviewState::Failed(reason) => center(
                column![
                    text(name).size(chrome_size(15.0)).color(colors.text),
                    text(reason.clone())
                        .size(chrome_size(12.0))
                        .color(colors.text_muted),
                ]
                .spacing(spacing::GAP)
                .align_x(Alignment::Center),
            )
            .into(),
            ImagePreviewState::Ready(loaded) => {
                let picture: Element<'a, Message> = match loaded {
                    Loaded::Raster(handle) => image(handle.clone())
                        .content_fit(ContentFit::Contain)
                        .into(),
                    Loaded::Svg(handle) => {
                        svg(handle.clone()).content_fit(ContentFit::Contain).into()
                    }
                };
                column![
                    container(picture)
                        .width(Fill)
                        .height(Fill)
                        .padding(spacing::units(2.0)),
                    text(name).size(chrome_size(12.0)).color(colors.text_muted),
                ]
                .spacing(spacing::GAP)
                .align_x(Alignment::Center)
                .width(Fill)
                .height(Fill)
                .into()
            }
        }
    }

    /// Wraps `left`/`right` in a floating gutter card wherever the plan docks or overlays them.
    /// Only Files (left) ever takes `Strip`, and only the right gutter ever takes `Overlay` (see
    /// `layout::plan`), so each side needs its own card logic rather than a shared "the one
    /// overlay side" branch. A side the plan has already hidden is still drawn, sliding out,
    /// until it is gone.
    fn folder_overlays<'a>(
        &'a self,
        plan: &LayoutPlan,
        left: Element<'a, Message>,
        left_footer: Option<GitFooter<'a>>,
        right: Element<'a, Message>,
    ) -> FolderOverlays<'a> {
        let left_slot = self.card_slot(plan, GutterSide::Left);
        let right_slot = self.card_slot(plan, GutterSide::Right);
        let left_overlay = left_slot
            .filter(|slot| slot.placement == Placement::Docked)
            .map(|slot| {
                self.slid_card(
                    self.with_resize_strip(
                        gutter_card(
                            left,
                            Some(self.left_nav_header()),
                            left_footer,
                            CardMetrics {
                                appearance: self.appearance,
                                width: slot.width,
                                side: GutterSide::Left,
                                content_pad: spacing::list::CARD_PAD,
                            },
                            docked_margin(GutterSide::Left),
                        ),
                        GutterSide::Left,
                        slot.width,
                    ),
                    GutterSide::Left,
                )
            });
        let right_overlay = right_slot.and_then(|slot| match slot.placement {
            Placement::Docked => Some(self.with_resize_strip(
                gutter_card(
                    right,
                    Some(self.right_gutter_header()),
                    None,
                    CardMetrics {
                        appearance: self.appearance,
                        width: slot.width,
                        side: GutterSide::Right,
                        content_pad: spacing::CARD_PAD,
                    },
                    docked_margin(GutterSide::Right),
                ),
                GutterSide::Right,
                slot.width,
            )),
            Placement::Overlay => Some(gutter_card(
                right,
                Some(self.right_gutter_header()),
                None,
                CardMetrics {
                    appearance: self.appearance,
                    width: slot.width,
                    side: GutterSide::Right,
                    content_pad: spacing::CARD_PAD,
                },
                overlay_margin(),
            )),
            Placement::Hidden | Placement::Strip => None,
        });
        let right_overlay = right_slot
            .zip(right_overlay)
            .map(|(_, card)| self.slid_card(card, GutterSide::Right));
        FolderOverlays {
            left: left_overlay,
            right: right_overlay,
            left_docked: left_slot.is_some_and(|slot| slot.placement == Placement::Docked),
            right_docked: right_slot.is_some_and(|slot| slot.placement == Placement::Docked),
            left_width: left_slot.map(|slot| slot.width),
            right_width: right_slot.map(|slot| slot.width),
        }
    }

    pub(crate) fn folder_panes<'a>(
        &'a self,
        root: &'a Path,
        files: &'a [PathBuf],
        query: &'a str,
        selected: Option<&'a Document>,
    ) -> PanelBody<'a> {
        let plan = self.layout_plan();
        let (left, right, left_footer) = self.folder_sidebars(root, files, query, selected);
        let detail = self.folder_detail(root, files, query, selected);
        let overlays = self.folder_overlays(&plan, left, left_footer, right);

        let mut panels = row![];
        if overlays.left_docked {
            let progress = self.gutters.slide_progress(GutterSide::Left);
            let width = overlays.left_width.unwrap_or_default();
            panels =
                panels.push(Space::new().width((width + budget::gutter_overhead()) * progress));
        }
        panels = panels.push(container(detail).width(Fill));
        if overlays.right_docked {
            let progress = self.gutters.slide_progress(GutterSide::Right);
            let width = overlays.right_width.unwrap_or_default();
            panels =
                panels.push(Space::new().width((width + budget::gutter_overhead()) * progress));
        }
        let content: Element<'a, Message> = if plan.left == Placement::Strip {
            column![self.mini_nav(root, files, query, selected), panels].into()
        } else {
            panels.into()
        };
        PanelBody {
            content,
            left_overlay: overlays.left,
            right_overlay: overlays.right,
        }
    }

    /// The welcome screen's body plus its left panel's floating card, the same
    /// `layout_plan`/`gutter_card`/`with_resize_strip`/`slid_card` path `folder_panes` uses.
    /// Welcome has no Files tab and no right gutter: the panel's content is always
    /// `recent_panel`, and it never docks/overlays the right side.
    pub(crate) fn welcome_panes(&self) -> PanelBody<'_> {
        let plan = self.layout_plan();
        let left = self.recent_panel();
        let left_slot = self.card_slot(&plan, GutterSide::Left);
        let left_overlay = left_slot
            .filter(|slot| slot.placement == Placement::Docked)
            .map(|slot| {
                self.slid_card(
                    self.with_resize_strip(
                        gutter_card(
                            left,
                            Some(self.welcome_panel_header()),
                            None,
                            CardMetrics {
                                appearance: self.appearance,
                                width: slot.width,
                                side: GutterSide::Left,
                                content_pad: spacing::list::CARD_PAD,
                            },
                            docked_margin(GutterSide::Left),
                        ),
                        GutterSide::Left,
                        slot.width,
                    ),
                    GutterSide::Left,
                )
            });
        let left_docked = left_slot.is_some_and(|slot| slot.placement == Placement::Docked);
        let mut panels = row![];
        if let Some(slot) = left_slot.filter(|_| left_docked) {
            let progress = self.gutters.slide_progress(GutterSide::Left);
            panels = panels
                .push(Space::new().width((slot.width + budget::gutter_overhead()) * progress));
        }
        panels = panels.push(container(self.welcome_view()).width(Fill).height(Fill));
        PanelBody {
            content: panels.into(),
            left_overlay,
            right_overlay: None,
        }
    }

    /// Files as one horizontally scrolling row of chips, shown above the
    /// preview in compact windows. It follows the toolbar search filter.
    pub(crate) fn mini_nav<'a>(
        &'a self,
        root: &'a Path,
        files: &'a [PathBuf],
        query: &'a str,
        selected: Option<&'a Document>,
    ) -> Element<'a, Message> {
        let appearance = self.appearance;
        let matches = self.visible_matches(root, files, query);
        let content: Element<'a, Message> = if matches.is_empty() {
            text(if files.is_empty() {
                "No Markdown files"
            } else {
                "No matches"
            })
            .size(chrome_size(12.0))
            .color(theme::colors(appearance).text_muted)
            .into()
        } else {
            let mut chips = row![]
                .spacing(spacing::GAP_TIGHT)
                .align_y(Alignment::Center);
            for path in matches {
                let active = is_highlighted(
                    self.nav.cursor.as_deref(),
                    selected.map(|doc| doc.path.as_path()),
                    path,
                );
                let label = path
                    .strip_prefix(root)
                    .unwrap_or(path)
                    .display()
                    .to_string();
                chips = chips.push(press_to_open(
                    text(label).size(chrome_size(12.0)),
                    spacing::list::CHIP_PAD,
                    Length::Shrink,
                    theme::sidebar_row(appearance, active),
                    path,
                ));
            }
            scrollable(chips)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(4).scroller_width(4),
                ))
                .into()
        };
        column![
            container(content)
                .width(Fill)
                .padding(spacing::list::STRIP_PAD)
                .style(move |_| theme::mini_nav_panel(appearance)),
            container(Space::new().height(1).width(Fill))
                .style(move |_| theme::footer_divider(appearance)),
        ]
        .into()
    }
}

pub(crate) fn search_bar(
    query: &str,
    scope: crate::domain::folder::SearchScope,
    appearance: Appearance,
) -> Element<'_, Message> {
    use crate::domain::folder::SearchScope;

    let colors = theme::colors(appearance);
    let placeholder = match scope {
        SearchScope::Titles => "Search files…",
        SearchScope::Content => "Search file contents…",
        SearchScope::Both => "Search names and contents…",
    };
    let mut field = row![
        svg_icon(icons::SEARCH, colors.text_muted, 14.0),
        // No padding of its own, and the pill fixes its own height below: a text field's
        // default padding, left alone, makes it taller than its toolbar siblings — enough to
        // poke past the toolbar's own border — and vertical centering here is what keeps it
        // looking centered despite that removed padding, rather than hugging the pill's top.
        text_input(placeholder, query)
            .id(SEARCH_INPUT)
            .on_input(Message::SearchChanged)
            .size(chrome_size(13.0))
            .padding(0)
            .style(move |t, s| theme::search_pill_input(appearance)(t, s))
            .width(Fill),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    // The scope toggle (task #33): file names/paths, or file contents. Always shown, so it's
    // discoverable before the user has typed anything, unlike the clear button below.
    field = field.push(
        tooltip(
            button(svg_icon(icons::FILE, colors.text_muted, 13.0))
                .padding(spacing::HALF)
                .style(move |t, s| {
                    theme::icon_button(appearance, scope != SearchScope::Titles)(t, s)
                })
                .on_press(Message::SearchScopeToggled),
            tip(
                match scope {
                    SearchScope::Titles => "Also search file contents",
                    SearchScope::Content => "Also search file names",
                    SearchScope::Both => "Search file names only",
                },
                None,
                appearance,
            ),
            tooltip::Position::Bottom,
        )
        .gap(spacing::TOOLTIP_GAP),
    );
    // The clear button is the far right of the pill, and only there when there is text to clear.
    if !query.is_empty() {
        field = field.push(
            tooltip(
                button(svg_icon(icons::CLOSE, colors.text_muted, 12.0))
                    .padding(spacing::HALF)
                    .style(move |t, s| theme::search_clear_button(appearance)(t, s))
                    .on_press(Message::SearchCleared),
                tip("Clear search", None, appearance),
                tooltip::Position::Bottom,
            )
            .gap(spacing::TOOLTIP_GAP),
        );
    }
    container(field)
        .width(Fill)
        .height(TOOLBAR_CONTROL_HEIGHT)
        .padding(Padding {
            // A little less on the right when the clear button is there, so it sits close to the
            // pill's curve.
            right: if query.is_empty() {
                spacing::CONTROL_PAD_H
            } else {
                spacing::CONTROL_PAD_H - spacing::HALF
            },
            left: spacing::CONTROL_PAD_H,
            ..Padding::ZERO
        })
        .align_y(Alignment::Center)
        .style(move |_| theme::search_pill(appearance))
        .into()
}

/// A sidebar row that opens `path` on mouse-down instead of on release, so the file renders
/// without waiting for the click to finish. The inner `mouse_area` publishes and captures the
/// press, so the button keeps its hover styling but never reaches its own release action.
fn press_to_open<'a>(
    content: impl Into<Element<'a, Message>>,
    padding: [f32; 2],
    width: Length,
    style: impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style + 'a,
    path: &Path,
) -> Element<'a, Message> {
    let message = Message::FileSelected(path.to_path_buf());
    button(
        iced::widget::mouse_area(container(content).padding(padding).width(width))
            .on_press(message.clone())
            .on_double_click(Message::FileDoubleClicked(path.to_path_buf())),
    )
    .padding(0)
    .width(width)
    .style(style)
    .on_press(message)
    .into()
}

/// Tags the highlighted row so the nav can scroll it into view.
fn mark_cursor(row: Element<'static, Message>, highlighted: bool) -> Element<'static, Message> {
    if highlighted {
        container(row).id(NAV_CURSOR).into()
    } else {
        row
    }
}

/// The nav's git-status gutter (STORY-077): two fixed slots, staged then unstaged, each either
/// an icon recolored to that slot's color or empty, so the gutter's own width never depends on
/// which side (if either) has something to show.
fn gutter_row(
    staged_icon: Option<&'static str>,
    unstaged_icon: Option<&'static str>,
    staged_color: Color,
    unstaged_color: Color,
) -> Element<'static, Message> {
    let slot = |icon: Option<&'static str>, color: Color| -> Element<'static, Message> {
        let content: Element<'static, Message> = icon.map_or_else(
            || Space::new().into(),
            |icon| svg_icon_bold(icon, color, 13.0),
        );
        container(content)
            .width(spacing::list::GUTTER_SLOT)
            .height(spacing::list::GUTTER_SLOT)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into()
    };
    container(
        row![
            slot(staged_icon, staged_color),
            slot(unstaged_icon, unstaged_color)
        ]
        .spacing(spacing::list::GUTTER_GAP),
    )
    .padding(Padding::default().left(spacing::list::GUTTER_MARGIN))
    .into()
}

/// The icon a [`ChangeKind`] shows in the gutter: `M`/`T` (pencil), `A`/`C` (plus), `R` (arrow),
/// `D` (minus), `??` (question mark) -- the spec's icon table.
fn kind_icon(kind: ChangeKind) -> &'static str {
    match kind {
        ChangeKind::Modified => icons::EDIT,
        ChangeKind::Added => icons::ADD,
        ChangeKind::Renamed => icons::GIT_RENAMED,
        ChangeKind::Deleted => icons::GIT_DELETED,
        ChangeKind::Untracked => icons::GIT_UNTRACKED,
    }
}

/// The word a [`ChangeKind`] uses in the gutter's hover tooltip, e.g. "Staged: modified".
fn kind_label(kind: ChangeKind) -> &'static str {
    match kind {
        ChangeKind::Modified => "modified",
        ChangeKind::Added => "added",
        ChangeKind::Renamed => "renamed",
        ChangeKind::Deleted => "deleted",
        ChangeKind::Untracked => "untracked",
    }
}

/// How wide `diff_pane`'s marker column is: one character plus a little breathing room.
const DIFF_MARKER_WIDTH: f32 = 20.0;

/// One row of `diff_pane` (STORY-078): a +/-/blank marker column, then the line's text, with a
/// low-alpha tint on added/removed rows matching `git_staged`/`git_unstaged` (reused, not a new
/// palette role, per the spec doc's Scope decision). A `CollapsedContext` gap renders as a
/// centered label instead of a two-column row.
fn diff_row<'a>(
    line: &crate::domain::diff::DiffLine,
    colors: theme::Colors,
    font: iced::Font,
    size: f32,
    line_height: LineHeight,
) -> Element<'a, Message> {
    use crate::domain::diff::DiffLine;

    let side_row = |marker: &'static str, marker_color: Color, body: String, text_color: Color| {
        row![
            text(marker)
                .font(font)
                .size(size)
                .line_height(line_height)
                .color(marker_color)
                .width(Length::Fixed(DIFF_MARKER_WIDTH)),
            text(body)
                .font(font)
                .size(size)
                .line_height(line_height)
                .color(text_color),
        ]
        .width(Fill)
    };

    match line {
        DiffLine::Context(body) => {
            side_row(" ", colors.text_muted, body.clone(), colors.text).into()
        }
        DiffLine::Added(body) => {
            container(side_row("+", colors.git_staged, body.clone(), colors.text))
                .width(Fill)
                .style(move |_theme| container::Style {
                    background: Some(iced::Background::Color(Color {
                        a: 0.14,
                        ..colors.git_staged
                    })),
                    ..container::Style::default()
                })
                .into()
        }
        DiffLine::Removed(body) => container(side_row(
            "-",
            colors.git_unstaged,
            body.clone(),
            colors.text,
        ))
        .width(Fill)
        .style(move |_theme| container::Style {
            background: Some(iced::Background::Color(Color {
                a: 0.14,
                ..colors.git_unstaged
            })),
            ..container::Style::default()
        })
        .into(),
        DiffLine::CollapsedContext(count) => container(
            text(format!("⋯ {count} unchanged lines ⋯"))
                .font(font)
                .size(size * 0.9)
                .color(colors.text_muted),
        )
        .width(Fill)
        .center_x(Fill)
        .padding(spacing::HALF)
        .into(),
    }
}

#[cfg(test)]
mod nav_drag_tests {
    use super::*;
    use crate::app::NavDrag;

    fn dragging(source: &str) -> State {
        let mut state = State::blank();
        state.nav.drag = Some(NavDrag {
            source: source.into(),
            hover: None,
            hover_since: None,
        });
        state
    }

    #[test]
    fn a_file_is_never_a_drop_target() {
        let state = dragging("/notes/a.md");
        let outcome = state.nav_drop_outcome(Path::new("/notes/b.md"), false);
        assert!(!outcome.valid);
        assert!(matches!(outcome.on_hover, Message::NavDragHover(None)));
        assert!(matches!(outcome.on_drop, Message::NavDragCancelled));
    }

    #[test]
    fn a_folder_that_is_not_the_source_its_descendant_or_its_parent_is_a_valid_target() {
        let state = dragging("/notes/a.md");
        let outcome = state.nav_drop_outcome(Path::new("/notes/sub"), true);
        assert!(outcome.valid);
        assert!(matches!(outcome.on_hover, Message::NavDragHover(Some(_))));
        assert!(matches!(
            outcome.on_drop,
            Message::NavDropped {
                ref destination, ..
            } if destination == Path::new("/notes/sub")
        ));
    }

    #[test]
    fn the_folder_already_holding_the_source_is_not_a_valid_target() {
        let state = dragging("/notes/a.md");
        let outcome = state.nav_drop_outcome(Path::new("/notes"), true);
        assert!(!outcome.valid);
        assert!(matches!(outcome.on_hover, Message::NavDragHover(None)));
        assert!(matches!(outcome.on_drop, Message::NavDragCancelled));
    }

    #[test]
    fn with_no_drag_underway_nothing_is_a_target() {
        let state = State::blank();
        let outcome = state.nav_drop_outcome(Path::new("/notes/sub"), true);
        assert!(!outcome.valid);
    }

    #[test]
    fn only_the_row_actually_pressed_reports_a_press_origin() {
        let mut state = State::blank();
        state.nav.press = Some(crate::app::NavPress {
            source: "/notes/a.md".into(),
            origin: iced::Point::new(3.0, 4.0),
        });
        assert_eq!(
            state.nav_press_state(Some(Path::new("/notes/a.md"))).origin,
            Some(iced::Point::new(3.0, 4.0))
        );
        assert_eq!(
            state.nav_press_state(Some(Path::new("/notes/b.md"))).origin,
            None
        );
        assert_eq!(state.nav_press_state(None).origin, None);
    }
}
