// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::view::toolbar::tip;
use crate::app::view::{
    PREVIEW_INSET, gutter_card, inspector_panel, outline_sidebar, render_markdown,
};
use crate::app::{FIND_INPUT, Message, SEARCH_INPUT, State, chrome_size};
use crate::domain::document::Document;
use crate::domain::folder::{FolderNode, is_highlighted, matching_files, parent_key};
use crate::gutter::{GutterSide, RightTab};
use crate::layout::spacing;
use crate::layout::{Placement, budget};
use crate::ui::ellipsis_text::{ElidedTooltip, EllipsisText};
use crate::ui::icons::svg_icon;
use crate::ui::selectable_text::Drag;
use crate::ui::theme::Appearance;
use crate::ui::{icons, theme};
use iced::widget::{
    Column, Space, Stack, button, center, column, container, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Fill, Length, Padding};
use std::path::{Path, PathBuf};

impl State {
    /// A nav label that ends in an ellipsis when it does not fit, and shows in full on hover.
    fn elided_label(
        &self,
        label: String,
        size: f32,
        color: Option<iced::Color>,
    ) -> Element<'static, Message> {
        let mut text = EllipsisText::new(label.clone()).size(chrome_size(size));
        if let Some(color) = color {
            text = text.color(color);
        }
        ElidedTooltip::new(text, tip(label, self.appearance)).into()
    }

    pub(crate) fn folder_file_row(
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
        let mut label = column![self.elided_label(name, 13.0, None)]
            .spacing(spacing::list::ROW_GAP)
            .width(Fill);
        if show_location {
            let parent = parent_key(root, path);
            if !parent.as_os_str().is_empty() {
                label = label.push(self.elided_label(
                    parent.display().to_string(),
                    11.0,
                    Some(colors.text_muted),
                ));
            }
        }
        let button = press_to_open(
            row![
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
            spacing::list::FILE_ROW_PAD,
            Fill,
            theme::sidebar_row(self.appearance, selected),
            path,
        );
        // The indent sits outside the button so the highlight starts at the row's own content.
        row![
            Space::new().width(depth as f32 * spacing::list::TREE_INDENT),
            button
        ]
        .into()
    }

    pub(crate) fn folder_tree_rows(
        &self,
        root: &Path,
        node: &FolderNode,
        path: &Path,
        depth: usize,
        selected: Option<&Document>,
    ) -> Column<'static, Message> {
        let colors = theme::colors(self.appearance);
        let mut rows = column![].spacing(spacing::list::ROW_GAP);
        for (name, child) in &node.folders {
            let child_path = path.join(name);
            let expanded = self.nav.expanded.contains(&child_path);
            let chevron = if expanded {
                icons::CHEVRON_DOWN
            } else {
                icons::CHEVRON_RIGHT
            };
            let folder_button = button(
                row![
                    svg_icon(chevron, colors.text_muted, 12.0),
                    svg_icon(
                        icons::FOLDER,
                        if self.nav.cursor.as_deref() == Some(child_path.as_path()) {
                            colors.on_accent
                        } else {
                            colors.folder_icon
                        },
                        16.0
                    ),
                    self.elided_label(name.clone(), 13.0, None),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .style(theme::sidebar_row(
                self.appearance,
                self.nav.cursor.as_deref() == Some(child_path.as_path()),
            ))
            .padding(spacing::list::FILE_ROW_PAD)
            .width(Fill)
            .on_press(Message::ToggleFolder(child_path.clone()));
            rows = rows.push(row![
                Space::new().width(depth as f32 * spacing::list::TREE_INDENT),
                folder_button
            ]);
            if expanded {
                rows =
                    rows.push(self.folder_tree_rows(root, child, &child_path, depth + 1, selected));
            }
        }
        for file in &node.files {
            let is_selected = is_highlighted(
                self.nav.cursor.as_deref(),
                selected.map(|doc| doc.path.as_path()),
                file,
            );
            rows = rows.push(self.folder_file_row(root, file, is_selected, false, depth));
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
        let matches = matching_files(root, files, query);
        let mut list: Column<'_, Message> = column![
            text("FILES · ↑ ↓ TO BROWSE")
                .size(chrome_size(11.0))
                .color(theme::colors(self.appearance).text_muted)
        ]
        .spacing(spacing::list::ROW_GAP);
        if query.trim().is_empty() {
            let tree = FolderNode::from_files(root, files);
            list = list.push(self.folder_tree_rows(root, &tree, root, 0, selected));
        } else {
            for path in &matches {
                let is_selected = is_highlighted(
                    self.nav.cursor.as_deref(),
                    selected.map(|doc| doc.path.as_path()),
                    path,
                );
                list = list.push(self.folder_file_row(root, path, is_selected, true, 0));
            }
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
            scrollable(list).height(Fill).into()
        }
    }

    pub(crate) fn folder_panes<'a>(
        &'a self,
        root: &'a Path,
        files: &'a [PathBuf],
        query: &'a str,
        selected: Option<&'a Document>,
    ) -> Element<'a, Message> {
        let plan = self.layout_plan();
        let left = self.file_list(root, files, query, selected);
        let right: Element<'_, Message> = if self.gutters.right_tab == RightTab::Outline {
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
        let right = column![self.gutter_tabs(), right].spacing(spacing::units(1.5));
        let detail: Element<'_, Message> = match selected {
            Some(doc) => {
                let mut preview = column![].height(Fill);
                if self.find.visible {
                    let position = if self.find.matches.is_empty() {
                        0
                    } else {
                        self.find.active + 1
                    };
                    preview = preview.push(
                        container(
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
                        )
                        .padding(Padding {
                            top: 8.0,
                            right: PREVIEW_INSET,
                            bottom: 8.0,
                            left: PREVIEW_INSET,
                        }),
                    );
                }
                preview = preview.push(render_markdown(
                    &doc.items,
                    self.appearance,
                    &self.find,
                    self.selection,
                    Drag {
                        selecting: self.selecting,
                        autoscrolling: self.selecting && self.autoscroll != 0.0,
                    },
                    plan.text_measure(),
                    &self.images,
                ));
                // No padding at all: the scrollbar sits on the pane's edge, and the scrolled text
                // runs under the toolbar and to the window's bottom, so it is cut off cleanly
                // instead of leaving a gap. The text inset lives in the scrolled content (see
                // `render_markdown`).
                container(preview).width(Fill).height(Fill).into()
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
        let overlay = [GutterSide::Right, GutterSide::Left]
            .into_iter()
            .find(|side| plan.placement(*side) == Placement::Overlay);
        let body: Element<'a, Message> = if let Some(side) = overlay {
            let (content, alignment) = match side {
                GutterSide::Left => (left, Alignment::Start),
                GutterSide::Right => (right.into(), Alignment::End),
            };
            let panel = gutter_card(content, self.appearance, plan.width(side), false);
            Stack::new()
                .push(detail)
                .push(container(panel).width(Fill).height(Fill).align_x(alignment))
                .width(Fill)
                .height(Fill)
                .into()
        } else {
            let mut panels = row![];
            if plan.left == Placement::Docked {
                panels =
                    panels.push(self.with_resize_strip(
                        self.sidebar_well(left, plan.left_width),
                        GutterSide::Left,
                    ));
            }
            // Keep the preview's scrollbar off a docked right gutter's card.
            let gap = if plan.right == Placement::Docked {
                budget::RIGHT_GAP
            } else {
                0.0
            };
            panels = panels.push(container(detail).width(Fill).padding(Padding {
                right: gap,
                ..Padding::ZERO
            }));
            if plan.right == Placement::Docked {
                panels = panels.push(self.with_resize_strip(
                    gutter_card(right, self.appearance, plan.right_width, true),
                    GutterSide::Right,
                ));
            }
            panels.into()
        };
        if plan.left == Placement::Strip {
            column![self.mini_nav(root, files, query, selected), body].into()
        } else {
            body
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
        let matches = matching_files(root, files, query);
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
    appearance: Appearance,
    fixed_width: bool,
) -> Element<'_, Message> {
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
    .width(if fixed_width {
        iced::Length::Fixed(220.0)
    } else {
        Fill
    })
    .padding([spacing::CONTROL_PAD_V, spacing::CONTROL_PAD_H])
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
            .on_press(message.clone()),
    )
    .padding(0)
    .width(width)
    .style(style)
    .on_press(message)
    .into()
}
