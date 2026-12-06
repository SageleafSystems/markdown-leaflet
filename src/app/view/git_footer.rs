// SPDX-License-Identifier: GPL-3.0-or-later
//! The single-row git status footer under the left sidebar's file list (issue #77): branch,
//! ahead/behind, changed-files count, untracked count, and a chevron opening the actions menu.

use crate::app::{Message, State};
use crate::domain::git::GitHead;
use crate::layout::spacing;
use crate::ui::anchor_area::AnchorArea;
use crate::ui::icons::{self, svg_icon};
use crate::ui::theme::{self, Appearance};
use iced::widget::{button, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length};

const ICON_SIZE: f32 = 14.0;

impl State {
    /// The footer row, or `None` when there is nothing to show yet — outside a Git repository, or
    /// before the first `RefreshGitStatus` reply arrives.
    pub(crate) fn git_footer(&self) -> Option<Element<'_, Message>> {
        let appearance = self.appearance;
        let content: Element<'_, Message> = match &self.git {
            Some(status) => git_row(status, appearance),
            None if self.git_loading => text("Checking git status…")
                .size(12.0)
                .color(theme::colors(appearance).text_muted)
                .into(),
            None => return None,
        };
        let row = button(content)
            .padding([spacing::HALF, spacing::units(1.0)])
            .style(move |_, status| pill_button_style(appearance, status))
            // The `AnchorArea` opens the menu; this press only gives hover/click feedback, same
            // as every other dropdown button (see `toolbar::open_with_button`).
            .on_press(Message::ContextMenuInert);
        Some(
            container(AnchorArea::new(row, Message::OpenGitMenu))
                .width(Length::Fill)
                .into(),
        )
    }
}

/// The row's content once a status is known: branch, ahead/behind, changed-files dot, untracked
/// count, and the dropdown chevron. Every piece of state is text-and-icon, never color alone.
fn git_row(
    status: &crate::domain::git::GitWorkspaceStatus,
    appearance: Appearance,
) -> Element<'_, Message> {
    let colors = theme::colors(appearance);
    let mut items: Vec<Element<'_, Message>> = vec![
        svg_icon(icons::GIT_BRANCH, colors.utility_icon, ICON_SIZE),
        text(branch_label(&status.branch))
            .size(13.0)
            .color(colors.text)
            .into(),
    ];
    if let Some(ahead) = status.ahead.filter(|n| *n > 0) {
        items.push(svg_icon(icons::ARROW_UP, colors.text_muted, 12.0));
        items.push(
            text(ahead.to_string())
                .size(12.0)
                .color(colors.text_muted)
                .into(),
        );
    }
    if let Some(behind) = status.behind.filter(|n| *n > 0) {
        items.push(svg_icon(icons::ARROW_DOWN, colors.text_muted, 12.0));
        items.push(
            text(behind.to_string())
                .size(12.0)
                .color(colors.text_muted)
                .into(),
        );
    }
    let changed = status.staged + status.unstaged + status.conflicted;
    if changed > 0 {
        items.push(changed_dot(colors.warning));
        items.push(
            text(changed.to_string())
                .size(12.0)
                .color(colors.text)
                .into(),
        );
    }
    if status.staged > 0 {
        items.push(
            text(format!("{} staged", status.staged))
                .size(12.0)
                .color(colors.text_muted)
                .into(),
        );
    }
    if status.unstaged > 0 {
        items.push(
            text(format!("{} unstaged", status.unstaged))
                .size(12.0)
                .color(colors.text_muted)
                .into(),
        );
    }
    if status.untracked > 0 {
        items.push(
            text(format!("+{}", status.untracked))
                .size(12.0)
                .color(colors.accent)
                .into(),
        );
    }
    items.push(svg_icon(icons::CHEVRON_DOWN, colors.text_muted, 12.0));
    row(items)
        .spacing(spacing::GAP_TIGHT)
        .align_y(Alignment::Center)
        .into()
}

/// A small filled circle, for the combined staged/unstaged/conflicted indicator (the yellow dot
/// in the reference screenshot). Paired with the count beside it, not relied on alone.
fn changed_dot(color: iced::Color) -> Element<'static, Message> {
    svg_icon(
        r##"<circle cx="12" cy="12" r="5" fill="#000" stroke="none"/>"##,
        color,
        10.0,
    )
}

/// The row's pill shape as a button: `theme::count_badge`'s rounded fill and border, as a
/// `button::Style` so the row itself is the press target.
fn pill_button_style(appearance: Appearance, _status: button::Status) -> button::Style {
    let c = theme::colors(appearance);
    button::Style {
        background: Some(Background::Color(c.surface_alt)),
        text_color: c.text,
        border: Border {
            color: Color { a: 0.5, ..c.border },
            width: 1.0,
            radius: 999.0.into(),
        },
        ..button::Style::default()
    }
}

fn branch_label(head: &GitHead) -> String {
    match head {
        GitHead::Branch(name) => name.clone(),
        GitHead::Unborn(name) => format!("{name} (no commits)"),
        GitHead::Detached(sha) => format!("detached @ {sha}"),
    }
}
