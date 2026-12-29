// SPDX-License-Identifier: GPL-3.0-or-later
//! Rendering of the current state; no transitions live here.

use crate::app::view::toolbar::tip;
use crate::app::{Message, Mode, State, chrome_size};
use crate::domain::workspace::OpenRequest;
use crate::layout::spacing;
use crate::ui::icons::{self, svg_icon};
use crate::ui::theme;
#[cfg(not(target_os = "macos"))]
use iced::Padding;
#[cfg(not(target_os = "macos"))]
use iced::widget::mouse_area;
use iced::widget::{
    Column, Space, Stack, button, center, column, container, opaque, row, svg, text, tooltip,
};
use iced::{Alignment, Element, Fill};

mod context_menu;
mod dialog;
mod document;
mod exclude_dialog;
mod external_link;
mod folder_panes;
mod git_footer;
mod gutters;
#[cfg(not(target_os = "macos"))]
mod menu;
mod menu_list;
mod new_item;
mod notifications;
mod panels;
mod recent;
mod tab_strip;
mod toolbar;

pub(crate) use document::{
    PREVIEW_INSET, TextSetting, plugin_leaf_texts, render_markdown, render_plugin_document,
};
pub(crate) use folder_panes::search_bar;
pub(crate) use gutters::{CardMetrics, docked_margin, gutter_card, overlay_margin};
pub(crate) use panels::{inspector_panel, outline_sidebar};

/// Width of the logo on the welcome screen; its height keeps the artwork's 1100 × 300 ratio.
const WELCOME_LOGO_WIDTH: f32 = 320.0;

impl State {
    /// The welcome screen's centered content: the logo, the open buttons and the shortcut hint.
    /// Recent items live in the left panel now (`State::welcome_panes`), not inline here.
    fn welcome_view(&self) -> Element<'_, Message> {
        let logo: &'static [u8] = if theme::is_dark(self.appearance) {
            include_bytes!("../../../assets/brand/markdown-leaflet-logo-dark.svg")
        } else {
            include_bytes!("../../../assets/brand/markdown-leaflet-logo.svg")
        };
        let welcome = column![
            svg(svg::Handle::from_memory(logo))
                .width(WELCOME_LOGO_WIDTH)
                .height(WELCOME_LOGO_WIDTH * 300.0 / 1100.0),
            text("Open a Markdown file or folder to get started.").size(chrome_size(18.0)),
            row![
                button(text("Open File…").size(chrome_size(13.0)))
                    .on_press(Message::OpenFileClicked),
                button(text("Open Folder…").size(chrome_size(13.0)))
                    .on_press(Message::OpenFolderClicked),
            ]
            .spacing(spacing::units(1.5)),
            text("Ctrl/⌘O file · Ctrl/⌘Shift+O folder · Ctrl/⌘F find")
                .size(chrome_size(11.0))
                .color(theme::colors(self.appearance).text_muted),
        ]
        .spacing(spacing::GAP_SECTION)
        .align_x(Alignment::Center);
        center(welcome).into()
    }

    /// A dismissible error banner floating above the whole window, including any open gutter
    /// panel — it used to sit inline above the content, where an open sidebar or inspector card
    /// covered it (issue #102). `None` when there is no error to show.
    fn error_overlay(&self) -> Option<Element<'_, Message>> {
        let error = self.error.as_ref()?;
        let mut banner = row![text(error.message.clone()).width(Fill)]
            .spacing(8)
            .align_y(Alignment::Center);
        if let Some(retry) = &error.retry {
            banner =
                banner.push(button(text("Retry").size(chrome_size(13.0))).on_press(retry.clone()));
        }
        banner = banner
            .push(button(text("Dismiss").size(chrome_size(13.0))).on_press(Message::DismissError));
        Some(
            column![
                container(banner)
                    .padding(8)
                    .width(Fill)
                    .style(move |_| theme::error_banner(self.appearance)),
                Space::new().height(Fill),
            ]
            .width(Fill)
            .height(Fill)
            .into(),
        )
    }

    /// The footer strip: file and heading counts on the left, the version on the right.
    fn footer(&self) -> Element<'_, Message> {
        let status = match &self.mode {
            _ if self.save_status.is_some() => self
                .save_status
                .as_ref()
                .map_or_else(String::new, crate::app::SaveStatus::label),
            // Edit mode's own status (issue #84 §7.2), once there's no save feedback to show
            // instead: whether the viewport shows the editor and whether its buffer is dirty.
            _ if self.editing || self.has_unsaved_edit() => {
                let dirty = self.has_unsaved_edit();
                if self.editing {
                    // Named explicitly, not just implied by the toolbar icons, since the
                    // footer is the one place every reader's eye already goes to for status.
                    let mac = cfg!(target_os = "macos");
                    let save = crate::domain::keymap::label_for(
                        crate::domain::keymap::Command::SaveEdit,
                        mac,
                    )
                    .unwrap_or_default();
                    let exit = crate::domain::keymap::label_for(
                        crate::domain::keymap::Command::ExitEdit,
                        mac,
                    )
                    .unwrap_or_default();
                    let label = if dirty {
                        "Editing · Unsaved"
                    } else {
                        "Editing"
                    };
                    format!("{label} — {save} to save, {exit} to exit")
                } else if self.showing_editor() {
                    "Source · Unsaved".to_string()
                } else {
                    "Preview · Unsaved".to_string()
                }
            }
            _ if self.nav.opening.is_some() => {
                format!(
                    "Opening “{}”…",
                    self.nav
                        .opening
                        .as_ref()
                        .map_or_else(String::new, OpenRequest::label)
                )
            }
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
                        self.visible_matches(root, files, query).len(),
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
        let mut left = row![footer_label(status).width(Fill)];
        if let Some(note) = self.frontmatter_status() {
            left = left.push(note);
        }
        container(column![
            container(Space::new().height(1).width(Fill))
                .style(move |_| theme::footer_divider(self.appearance)),
            row![left.width(Fill), footer_label(self.footer_hints()),]
                .spacing(spacing::units(1.5))
                .align_y(Alignment::Center)
                .padding(spacing::FOOTER_PAD),
        ])
        .width(Fill)
        .style(move |_| theme::footer_panel(self.appearance))
        .into()
    }

    fn footer_hints(&self) -> String {
        use crate::domain::keymap::{Command, label_for};
        if self.current_document().is_none() {
            return format!("Markdown Leaflet · v{}", env!("CARGO_PKG_VERSION"));
        }
        let mac = cfg!(target_os = "macos");
        let key = |command| label_for(command, mac).unwrap_or_default();
        if self.editing {
            return format!(
                "{} Save · {} Exit",
                key(Command::SaveEdit),
                key(Command::ExitEdit)
            );
        }
        if self.fullscreen {
            return format!(
                "{} Exit full screen · ↑↓ Scroll line · PgUp/PgDn Scroll page",
                key(Command::ToggleFullscreen)
            );
        }
        let primary_key = if mac { "⌘" } else { "Ctrl+" };
        let navigation = "↑↓ Select · ←→ Folders · PgUp/Dn Tabs".to_string();
        // Only meaningful with the folder tab strip itself showing (STORY-018.05 AC#3/#5,
        // doc-008): with one folder open, Ctrl+Tab does nothing, so hinting it would mislead.
        let navigation = if self.tabs.len() > 1 {
            format!("{navigation} · {primary_key}Tab Switch folder")
        } else {
            navigation
        };
        let navigation = if self.viewport.width < 950.0 {
            navigation
        } else {
            format!("{navigation} · {primary_key}↑↓ Scroll line · {primary_key}PgUp/Dn Scroll page")
        };
        if self.viewport.width < 1600.0 {
            return format!("{} Edit · {navigation}", key(Command::StartEdit));
        }
        let panel_action = if self.reading_layout.is_some() {
            "Restore panels"
        } else if !self.gutters.sidebar_visible
            && !self.gutters.inspector_visible
            && !self.minimap_visible()
        {
            "Files"
        } else {
            "Hide panels"
        };
        format!(
            "{} Edit · {} {} · {} Full screen · {navigation}",
            key(Command::StartEdit),
            key(Command::ToggleReadingLayout),
            panel_action,
            key(Command::ToggleFullscreen)
        )
    }

    /// A small warning glyph with a tooltip explaining why, shown in the footer's status area
    /// when the open document's frontmatter block failed to parse (issue #65). The document
    /// still renders — this is a note, not an error banner.
    fn frontmatter_status(&self) -> Option<Element<'_, Message>> {
        let doc = self.current_document()?;
        let message = doc.frontmatter_error.as_ref()?;
        Some(
            tooltip(
                svg_icon(icons::WARNING, theme::colors(self.appearance).warning, 12.0),
                tip(
                    format!("Frontmatter couldn't be parsed: {message}"),
                    None,
                    self.appearance,
                ),
                tooltip::Position::Top,
            )
            .gap(spacing::TOOLTIP_GAP)
            .into(),
        )
    }

    pub(crate) fn view(&self) -> Element<'_, Message> {
        let toolbar = self.toolbar();

        let (body, left_overlay, right_overlay): (
            Element<'_, Message>,
            Option<Element<'_, Message>>,
            Option<Element<'_, Message>>,
        ) = match &self.mode {
            Mode::Welcome => {
                let panes = self.welcome_panes();
                (panes.content, panes.left_overlay, panes.right_overlay)
            }
            Mode::Folder {
                root,
                files,
                query,
                selected,
            } => {
                let folder = self.folder_panes(root, files, query, selected.as_ref());
                (folder.content, folder.left_overlay, folder.right_overlay)
            }
        };

        let footer = self.footer();
        // The toolbar and content form the "chrome" block that the open gutters' floating cards
        // are stacked over: this is what lets a card's top reach above the toolbar and bump into
        // it, while its bottom still lands exactly at the content's bottom (flush with the
        // footer), with no separate math for "how tall is the footer." The in-window menu row
        // (non-macOS) sits outside this stack, always visible and clickable, above it — it is
        // chrome in its own right, the same way the native macOS menu bar is, not a surface the
        // nav should visually float over.
        let chrome = column![toolbar, container(body).height(Fill)].height(Fill);
        let mut upper = Stack::new().push(chrome).width(Fill).height(Fill);
        // Always one ghost layer, so the cards after it keep their place in the stack.
        upper = upper.push(self.toolbar_ghost());
        // Each card arrives already pinned at its slid position (`State::slid_card`).
        if let Some(card) = left_overlay {
            upper = upper.push(card);
        }
        if let Some(card) = right_overlay {
            upper = upper.push(card);
        }
        // Above every gutter card, so an open panel never hides it (issue #102).
        if let Some(error) = self.error_overlay() {
            upper = upper.push(error);
        }
        // Stacked over `upper`, not the window-wide `root` below, so toasts stop above the
        // footer instead of covering it (issue #126) — `upper` is exactly the region above it.
        if let Some(toasts) = self.notification_stack() {
            upper = upper.push(toasts);
        }
        // The strip is its own row above `upper` rather than inside `chrome`'s Stack, so the
        // gutter cards and overlays stacked over `chrome` (floated from `docked_margin`/
        // `overlay_margin`, sized by `layout::budget`/`layout::plan`) need no change at all for
        // AC#6: `upper` as a whole simply gets pushed down by the strip's height when it shows,
        // exactly where doc-008 puts it -- below the in-window menu row, above the toolbar.
        let mut layout = Column::new();
        #[cfg(not(target_os = "macos"))]
        {
            layout = layout.push(self.menu_bar());
        }
        if let Some(strip) = self.folder_tab_strip() {
            layout = layout.push(strip);
        }
        let layout = layout.push(upper).push(footer);
        let main = container(layout).style(move |_| container::Style {
            background: Some(iced::Background::Color(
                theme::colors(self.appearance).background,
            )),
            ..container::Style::default()
        });
        // The root is always a `Stack` with `main` first, so opening a menu or dialog adds layers
        // without changing the tree's shape; otherwise iced rebuilds it and the preview's scroll
        // offset is lost.
        let root = Stack::new().push(main);
        #[cfg(not(target_os = "macos"))]
        let root = if self.menus.active.is_some() {
            root.push(
                container(
                    mouse_area(container(Space::new()).width(Fill).height(Fill))
                        .on_press(Message::DismissMenu),
                )
                .width(Fill)
                .height(Fill)
                .padding(Padding {
                    top: menu::MENU_BAR_HEIGHT,
                    right: 0.0,
                    bottom: 0.0,
                    left: 0.0,
                }),
            )
            .push(self.menu_popup())
        } else {
            root
        };
        let root = match &self.menus.context {
            Some(menu) => self.with_context_menu(root, menu),
            None => root,
        };
        if let Some(dialog) = self.active_dialog() {
            let appearance = self.appearance;
            // `opaque` stops clicks reaching whatever is behind the dialog.
            root.push(opaque(
                center(self.dialog_view(dialog))
                    .width(Fill)
                    .height(Fill)
                    .style(move |_| theme::dialog_scrim(appearance)),
            ))
        } else {
            root
        }
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::document::Document;

    /// A folder tab, with a selected document so `footer_hints` doesn't take its early
    /// no-document return -- just enough state to reach the `navigation` string it builds.
    fn state_with_document() -> State {
        let dir = crate::testutil::scratch_dir("footer-hints");
        let path = dir.join("a.md");
        std::fs::write(&path, "# a").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![path.clone()],
            query: String::new(),
            selected: Document::open(path).ok(),
        };
        state
    }

    /// AC#5: the footer hints the new commands only once the folder tab strip itself would show
    /// (doc-008: 2+ folders open) -- with one folder, Ctrl+Tab does nothing (AC#3), so hinting
    /// it would mislead.
    #[test]
    fn footer_hints_the_folder_tab_chord_only_with_two_or_more_tabs_open() {
        let mut state = state_with_document();
        assert!(
            !state.footer_hints().contains("Switch folder"),
            "one tab: no folder-tab hint"
        );
        state.tabs.add(std::path::PathBuf::from("/a"));
        state.tabs.add(std::path::PathBuf::from("/b"));
        assert!(
            state.footer_hints().contains("Switch folder"),
            "two tabs: the footer mentions the new chord"
        );
    }
}
