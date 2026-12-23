// SPDX-License-Identifier: GPL-3.0-or-later
//! The left gutter's Recent tab. With a folder open, entries inside it sit in the main card,
//! newest first, and entries from every other workspace sit below in their own card, like the
//! Files tab's git-status footer (STORY-069 AC#1); `domain::recent::group` does the splitting, so
//! the keyboard (`app::update::navigation::move_recent_selection`) walks the same order this
//! renders. On the Welcome screen there is no open workspace to split against, so it stays one
//! plain list, as it always has.
use crate::app::{Message, State, chrome_size};
use crate::domain::recent::{self, RecentItem, RecentKind};
use crate::layout::spacing;
use crate::ui::icons::{self, svg_icon};
use crate::ui::nav_scroll::{RECENT_CURSOR, RECENT_SCROLL};
use crate::ui::theme;
use iced::widget::{button, center, column, container, row, scrollable, text};
use iced::{Alignment, Element, Fill, Length};
use std::path::Path;

impl State {
    fn recent_row<'a>(&self, item: &RecentItem) -> Element<'a, Message> {
        let colors = theme::colors(self.appearance);
        let icon = match item.kind {
            RecentKind::File => icons::FILE,
            RecentKind::Folder => icons::FOLDER,
        };
        let name = item
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let parent = item.path.parent().unwrap_or_else(|| Path::new(""));
        let mut label = column![text(name).size(chrome_size(13.0))]
            .spacing(spacing::list::ROW_GAP)
            .width(Fill);
        if !parent.as_os_str().is_empty() {
            label = label.push(
                text(parent.display().to_string())
                    .size(chrome_size(11.0))
                    .color(colors.text_muted),
            );
        }
        let row_icon = container(svg_icon(icon, colors.file_icon, 14.0))
            .width(spacing::list::ICON_SLOT)
            .align_x(Alignment::Center);
        let content = row![row_icon, label]
            .spacing(spacing::GAP)
            .align_y(Alignment::Center);
        let row: Element<'a, Message> = button(content)
            .padding(spacing::list::FILE_ROW_PAD)
            .width(Fill)
            .style(theme::sidebar_row(
                self.appearance,
                self.nav.recent_cursor.as_ref() == Some(&item.path),
            ))
            .on_press(Message::ActivateRecent(item.clone()))
            .into();
        if self.nav.recent_cursor.as_ref() == Some(&item.path) {
            container(row).id(RECENT_CURSOR).into()
        } else {
            row
        }
    }

    /// The left gutter's Recent tab's main card: with a folder open, only the entries inside it
    /// (STORY-069 AC#1/#3); on the Welcome screen, every entry, exactly as before. Either way, a
    /// plain placeholder in place of an empty list, mirroring `file_list`'s "No Markdown files"
    /// treatment.
    pub(crate) fn recent_panel(&self) -> Element<'_, Message> {
        let root = self.root();
        let recents = self.shown_recents();
        let items: Vec<&RecentItem> = match root {
            Some(root) => recent::group(&recents, Some(root)).0,
            None => recents.iter().take(recent::HERE_CAP).collect(),
        };
        if items.is_empty() {
            let message = if root.is_some() {
                "Nothing opened in this workspace yet."
            } else {
                "No recent items"
            };
            let empty = center(text(message).color(theme::colors(self.appearance).text_muted));
            return self.under_heading(empty.into());
        }
        let mut list = column![].spacing(spacing::list::TREE_ROW_GAP);
        for item in items {
            list = list.push(self.recent_row(item));
        }
        let list = scrollable(list).id(RECENT_SCROLL).width(Fill).height(Fill);
        self.under_heading(list.into())
    }

    /// Welcome has no workspace to name, so its list stands alone.
    fn under_heading<'a>(&self, body: Element<'a, Message>) -> Element<'a, Message> {
        match self.root() {
            Some(root) => column![self.workspace_heading(root), body]
                .spacing(spacing::GAP)
                .height(Fill)
                .into(),
            None => body,
        }
    }

    /// The Recent tab's "other workspaces" footer card, a sibling of the main card rather than
    /// nested inside it (`gutters::gutter_card`'s `footer`, the same slot the Files tab's git
    /// status uses) — `None` with no open workspace, or when every entry is inside it (STORY-069
    /// AC#1/#4).
    pub(crate) fn recent_footer(&self) -> Option<Element<'_, Message>> {
        let root = self.root()?;
        let recents = self.shown_recents();
        let elsewhere = recent::group(&recents, Some(root)).1;
        if elsewhere.is_empty() {
            return None;
        }
        let mut list = column![].spacing(spacing::list::TREE_ROW_GAP);
        for item in elsewhere {
            list = list.push(self.recent_row(item));
        }
        Some(
            column![
                text("OTHER WORKSPACES")
                    .size(chrome_size(11.0))
                    .color(theme::colors(self.appearance).text_muted),
                scrollable(list).height(Length::Fixed(spacing::list::RECENT_FOOTER_MAX_HEIGHT)),
            ]
            .spacing(spacing::list::ROW_GAP)
            .into(),
        )
    }
}
