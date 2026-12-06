// SPDX-License-Identifier: GPL-3.0-or-later
//! The git status footer under the left sidebar's file list (issue #77, TASK-014.09): a row of
//! branch/ahead-behind/changed-count segments divided by thin vertical rules, a second row with
//! the staged/unstaged breakdown when there's anything changed, and a chevron opening the
//! actions menu — matching the reference mock's two-row layout.

use crate::app::{Message, State};
use crate::domain::git::GitHead;
use crate::layout::spacing;
use crate::ui::anchor_area::AnchorArea;
use crate::ui::icons::{self, svg_icon};
use crate::ui::theme::{self, Appearance, CardTint};
use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Element, Fill, Length};

const ICON_SIZE: f32 = 14.0;

/// How strongly the card should lean toward its tint at rest — synced-and-clean is a good
/// state, not a neutral one, so it still carries a whisper of the accent rather than reading as
/// plain as the nav card beside it.
const TINT_CLEAN: f32 = 0.45;
/// Informational: the branch has diverged from its upstream, nothing to act on urgently.
const TINT_DIVERGED: f32 = 0.65;
/// There is uncommitted work in the tree — worth a clearer nudge than divergence alone.
const TINT_DIRTY: f32 = 0.8;
/// A merge conflict: the one state that should be unmistakable at a glance.
const TINT_CONFLICTED: f32 = 1.0;

impl State {
    /// The footer, or `None` when there is nothing to show yet — outside a Git repository, or
    /// before the first `RefreshGitStatus` reply arrives.
    pub(crate) fn git_footer(&self) -> Option<(Element<'_, Message>, CardTint)> {
        let appearance = self.appearance;
        let colors = theme::colors(appearance);
        let (content, tint): (Element<'_, Message>, CardTint) = match &self.git {
            Some(status) => (
                git_rows(status, appearance),
                status_tint(status, colors.accent, colors.warning, colors.danger),
            ),
            None if self.git_loading => (
                text("Checking git status…")
                    .size(12.0)
                    .color(colors.text_muted)
                    .into(),
                CardTint::new(colors.accent, TINT_CLEAN),
            ),
            None => return None,
        };
        // The row is static content, not a button: `gutter_card` gives it its own bordered card
        // (as its `footer`, a sibling of the nav card, not nested inside it), the same way it
        // already gives the nav's content its border — this just needs to fill that card's
        // width. `AnchorArea` alone opens the menu on a press.
        Some((
            container(AnchorArea::new(content, Message::OpenGitMenu))
                .width(Length::Fill)
                .into(),
            tint,
        ))
    }
}

/// The git card's color identity for the current status: danger when there's a conflict to
/// resolve, warning when the tree has uncommitted work, the accent — at a calmer strength — when
/// only ahead/behind, and a quiet baseline accent when fully clean and synced. Ranked in that
/// order (conflicted beats dirty beats diverged) since a repo can be in more than one of these
/// at once and the most actionable state should win.
fn status_tint(
    status: &crate::domain::git::GitWorkspaceStatus,
    accent: iced::Color,
    warning: iced::Color,
    danger: iced::Color,
) -> CardTint {
    if status.conflicted > 0 {
        CardTint::new(danger, TINT_CONFLICTED)
    } else if status.staged > 0 || status.unstaged > 0 || status.untracked > 0 {
        CardTint::new(warning, TINT_DIRTY)
    } else if status.ahead.is_some_and(|n| n > 0) || status.behind.is_some_and(|n| n > 0) {
        CardTint::new(accent, TINT_DIVERGED)
    } else {
        CardTint::new(accent, TINT_CLEAN)
    }
}

/// The pill's content once a status is known: the main segmented row, plus a second row with the
/// staged/unstaged breakdown when the working tree has anything changed.
fn git_rows(
    status: &crate::domain::git::GitWorkspaceStatus,
    appearance: Appearance,
) -> Element<'_, Message> {
    let colors = theme::colors(appearance);
    let changed = status.staged + status.unstaged + status.conflicted;
    let main = git_row(status, changed, appearance);
    if changed == 0 {
        return main;
    }
    let mut breakdown: Vec<Element<'_, Message>> = vec![
        text(format!("{changed} changed"))
            .size(12.0)
            .color(colors.text_muted)
            .into(),
    ];
    if status.staged > 0 {
        breakdown.push(
            text(format!("{} staged", status.staged))
                .size(12.0)
                .color(colors.text_muted)
                .into(),
        );
    }
    if status.unstaged > 0 {
        breakdown.push(
            text(format!("{} unstaged", status.unstaged))
                .size(12.0)
                .color(colors.text_muted)
                .into(),
        );
    }
    column![main, row(breakdown).spacing(spacing::units(1.0))]
        .spacing(spacing::HALF)
        .into()
}

/// The main row: branch, ahead/behind, changed-files dot, untracked count, and the dropdown
/// chevron, as a handful of tight icon+label groups spread across the card's full width — the
/// branch pinned to the left edge, the chevron to the right, and whichever of the
/// ahead/behind and changed-count groups are present distributed evenly between them. The
/// equal-width gaps this produces replace the old fixed-width divider rules as the thing that
/// separates one group from the next, so the row reads as one balanced strip instead of a
/// left-packed cluster with empty space left over on the right.
fn git_row(
    status: &crate::domain::git::GitWorkspaceStatus,
    changed: usize,
    appearance: Appearance,
) -> Element<'_, Message> {
    let colors = theme::colors(appearance);
    let mut groups: Vec<Element<'_, Message>> = vec![
        row![
            svg_icon(icons::GIT_BRANCH, colors.utility_icon, ICON_SIZE),
            text(branch_label(&status.branch))
                .size(13.0)
                .color(colors.text),
        ]
        .spacing(spacing::GAP_TIGHT)
        .align_y(Alignment::Center)
        .into(),
    ];

    let mut divergence: Vec<Element<'_, Message>> = Vec::new();
    if let Some(ahead) = status.ahead.filter(|n| *n > 0) {
        divergence.push(svg_icon(icons::ARROW_UP, colors.text_muted, 12.0));
        divergence.push(
            text(ahead.to_string())
                .size(12.0)
                .color(colors.text_muted)
                .into(),
        );
    }
    if let Some(behind) = status.behind.filter(|n| *n > 0) {
        divergence.push(svg_icon(icons::ARROW_DOWN, colors.text_muted, 12.0));
        divergence.push(
            text(behind.to_string())
                .size(12.0)
                .color(colors.text_muted)
                .into(),
        );
    }
    if !divergence.is_empty() {
        groups.push(
            row(divergence)
                .spacing(spacing::GAP_TIGHT)
                .align_y(Alignment::Center)
                .into(),
        );
    }

    let mut changes: Vec<Element<'_, Message>> = Vec::new();
    if changed > 0 {
        changes.push(changed_dot(colors.warning));
        changes.push(
            text(changed.to_string())
                .size(12.0)
                .color(colors.text)
                .into(),
        );
    }
    if status.untracked > 0 {
        changes.push(
            text(format!("+{}", status.untracked))
                .size(12.0)
                .color(colors.accent)
                .into(),
        );
    }
    if !changes.is_empty() {
        groups.push(
            row(changes)
                .spacing(spacing::GAP_TIGHT)
                .align_y(Alignment::Center)
                .into(),
        );
    }

    let chevron = svg_icon(icons::CHEVRON_DOWN, colors.text_muted, 12.0);
    let group_count = groups.len();
    let mut items: Vec<Element<'_, Message>> = Vec::with_capacity(group_count * 2);
    for (i, group) in groups.into_iter().enumerate() {
        if i > 0 {
            items.push(Space::new().width(Fill).into());
        }
        items.push(group);
    }
    items.push(Space::new().width(Fill).into());
    items.push(chevron);

    row(items).align_y(Alignment::Center).into()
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

fn branch_label(head: &GitHead) -> String {
    match head {
        GitHead::Branch(name) => name.clone(),
        GitHead::Unborn(name) => format!("{name} (no commits)"),
        GitHead::Detached(sha) => format!("detached @ {sha}"),
    }
}
