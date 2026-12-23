// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::Control;
use crate::app::{DIALOG_SCROLL, Dialog, GIT_COMMIT_INPUT, Message, State, chrome_size};
use crate::domain::git::ChangeState;
use crate::domain::keymap;
use crate::domain::recent::RecentItem;
use crate::layout::spacing;
use crate::ui::theme;
use iced::Element;
use iced::widget::{button, column, container, row, scrollable, svg, text, text_input};

impl State {
    pub(crate) fn dialog_view(&self, dialog: Dialog) -> Element<'_, Message> {
        match dialog {
            Dialog::NewItem => return self.new_item_dialog(),
            Dialog::ConfirmDelete => return self.confirm_delete_dialog(),
            Dialog::ExternalLink => return self.external_link_dialog(),
            Dialog::DiscardEditChanges => return self.discard_edit_dialog(),
            Dialog::ExcludePatterns => return self.exclude_patterns_dialog(),
            Dialog::GitCommit => return self.git_commit_dialog(),
            Dialog::SwitchWorkspace => return self.switch_workspace_dialog(),
            Dialog::About | Dialog::Shortcuts | Dialog::GitChangedFiles => {}
        }
        let appearance = self.appearance;
        let mac = cfg!(target_os = "macos");
        let mut content = column![].spacing(spacing::units(1.5));
        if matches!(dialog, Dialog::About) {
            content = content.push(
                svg(svg::Handle::from_memory(
                    include_bytes!("../../../assets/brand/markdown-leaflet-icon.svg").as_slice(),
                ))
                .width(72)
                .height(72),
            );
        }
        let (title, width): (&str, f32) = match dialog {
            Dialog::About => ("About Markdown Leaflet", 390.0),
            Dialog::Shortcuts => ("Keyboard Shortcuts", 460.0),
            Dialog::GitChangedFiles => ("Changed Files", 420.0),
            Dialog::NewItem
            | Dialog::ConfirmDelete
            | Dialog::ExternalLink
            | Dialog::DiscardEditChanges
            | Dialog::ExcludePatterns
            | Dialog::GitCommit
            | Dialog::SwitchWorkspace => {
                unreachable!("drawn above")
            }
        };
        content = content.push(text(title).size(chrome_size(19.0)));
        match dialog {
            Dialog::About => {
                content = content
                    .push(
                        text(format!(
                            "Version {} ({})",
                            env!("CARGO_PKG_VERSION"),
                            env!("MP_BUILD_REV")
                        ))
                        .size(chrome_size(13.0)),
                    )
                    .push(
                        text("A desktop viewer for Markdown files and folders.")
                            .size(chrome_size(13.0)),
                    );
            }
            Dialog::NewItem
            | Dialog::ConfirmDelete
            | Dialog::ExternalLink
            | Dialog::DiscardEditChanges
            | Dialog::ExcludePatterns
            | Dialog::GitCommit
            | Dialog::SwitchWorkspace => {
                unreachable!("drawn above")
            }
            Dialog::GitChangedFiles => {
                // Renders directly from `State::git`, live, never a snapshot taken when the
                // dialog opened — and it never re-runs `git` itself (TASK-014.04).
                let mut body = column![].spacing(spacing::units(0.5));
                let files = self.git.as_ref().map_or(&[][..], |s| &s.changed_files[..]);
                if files.is_empty() {
                    body = body.push(text("No changes.").size(chrome_size(13.0)));
                } else {
                    for file in files {
                        body = body.push(
                            text(format!(
                                "{}  {}",
                                changed_file_status_label(file.state),
                                file.path.display()
                            ))
                            .size(chrome_size(13.0)),
                        );
                    }
                }
                content = content.push(
                    container(
                        scrollable(body)
                            .id(DIALOG_SCROLL)
                            .height(iced::Length::Fixed(320.0)),
                    )
                    .width(iced::Length::Fill)
                    .padding(spacing::units(1.5))
                    .style(move |_| theme::dialog_well(appearance)),
                );
            }
            Dialog::Shortcuts => {
                let mut body = column![].spacing(spacing::units(1.0));
                for (group, lines) in keymap::help_sections(mac) {
                    body = body.push(text(group).size(chrome_size(12.0)));
                    for line in lines {
                        body = body.push(text(line).size(chrome_size(13.0)));
                    }
                }
                content = content.push(
                    container(
                        scrollable(body)
                            .id(DIALOG_SCROLL)
                            .height(iced::Length::Fixed(360.0)),
                    )
                    .width(iced::Length::Fill)
                    .padding(spacing::units(1.5))
                    .style(move |_| theme::dialog_well(appearance)),
                );
            }
        }
        content = content.push(
            button(text("Close").size(chrome_size(13.0)))
                .padding([spacing::units(0.75), spacing::units(2.0)])
                .style(theme::with_focus_ring(
                    theme::dialog_button_primary(appearance),
                    appearance,
                    self.dialog_ring(&Control::Close),
                ))
                .on_press(Message::DismissDialog),
        );
        container(content)
            .width(iced::Length::Fixed(width))
            .padding(spacing::units(3.0))
            .style(move |_| theme::dialog_panel(appearance))
            .into()
    }
}

impl State {
    /// The git footer menu's "Commit..." dialog (TASK-014.07): a message field, the current
    /// staged-file count, and Commit/Cancel. `Commit` is disabled (with its reason shown) when
    /// there's nothing to commit — an empty message, or no staged changes to commit at all.
    pub(crate) fn git_commit_dialog(&self) -> Element<'_, Message> {
        let appearance = self.appearance;
        let staged = self.git.as_ref().map_or(0, |status| status.staged);
        let disabled_reason = self.commit_blocker();
        let mut content = column![
            text("Commit").size(chrome_size(19.0)),
            text(format!(
                "{staged} file{} staged",
                if staged == 1 { "" } else { "s" }
            ))
            .size(chrome_size(12.0))
            .color(theme::colors(appearance).text_muted),
            text_input("Commit message...", &self.git_commit_message)
                .id(GIT_COMMIT_INPUT)
                .on_input(Message::GitCommitMessageChanged)
                .on_submit(Message::CommitGit)
                .size(chrome_size(13.0))
                .padding(spacing::units(0.75))
                .style(move |t, s| theme::search_pill_input(appearance)(t, s)),
        ]
        .spacing(spacing::units(1.0));
        if let Some(error) = &self.git_commit_error {
            content = content.push(
                text(error)
                    .size(chrome_size(12.0))
                    .color(theme::colors(appearance).danger),
            );
        }
        let commit = button(text("Commit").size(chrome_size(13.0)))
            .padding([spacing::units(0.75), spacing::units(2.0)])
            .style(theme::with_focus_ring(
                theme::dialog_button_primary(appearance),
                appearance,
                self.dialog_ring(&Control::Confirm),
            ))
            .on_press_maybe(disabled_reason.is_none().then_some(Message::CommitGit));
        let cancel = button(text("Cancel").size(chrome_size(13.0)))
            .padding([spacing::units(0.75), spacing::units(2.0)])
            .style(theme::with_focus_ring(
                theme::dialog_button_secondary(appearance),
                appearance,
                self.dialog_ring(&Control::Cancel),
            ))
            .on_press(Message::DismissDialog);
        content = content.push(row![commit, cancel].spacing(spacing::GAP));
        if let Some(reason) = disabled_reason {
            content = content.push(
                text(reason)
                    .size(chrome_size(11.0))
                    .color(theme::colors(appearance).text_muted),
            );
        }
        container(content)
            .width(iced::Length::Fixed(400.0))
            .padding(spacing::units(3.0))
            .style(move |_| theme::dialog_panel(appearance))
            .into()
    }
}

impl State {
    /// Warns, naming the target folder, before a user-initiated pick of another workspace's
    /// Recent entry switches to it (STORY-069 D6/D7): Switch is the default (Enter, Enter
    /// completes it) since the dirty-edit guard still runs first, on top of this dialog, so
    /// nothing is lost by confirming at once.
    pub(crate) fn switch_workspace_dialog(&self) -> Element<'_, Message> {
        let appearance = self.appearance;
        let name = self
            .nav
            .pending_switch_workspace
            .as_ref()
            .map(RecentItem::workspace_root)
            .and_then(|root| {
                root.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
            .unwrap_or_default();
        let content = column![
            text("Switch Workspace?").size(chrome_size(19.0)),
            text(format!(
                "This entry is in “{name}”, a different folder than the one open now. \
                 Switching to it will close the current workspace."
            ))
            .size(chrome_size(13.0)),
            row![
                button(text("Switch").size(chrome_size(13.0)))
                    .padding([spacing::units(0.75), spacing::units(2.0)])
                    .style(theme::with_focus_ring(
                        theme::dialog_button_primary(appearance),
                        appearance,
                        self.dialog_ring(&Control::Switch),
                    ))
                    .on_press(Message::ConfirmSwitchWorkspace),
                button(text("Cancel").size(chrome_size(13.0)))
                    .padding([spacing::units(0.75), spacing::units(2.0)])
                    .style(theme::with_focus_ring(
                        theme::dialog_button_secondary(appearance),
                        appearance,
                        self.dialog_ring(&Control::Cancel),
                    ))
                    .on_press(Message::CancelSwitchWorkspace),
            ]
            .spacing(spacing::GAP),
        ]
        .spacing(spacing::units(1.5));
        container(content)
            .width(iced::Length::Fixed(400.0))
            .padding(spacing::units(3.0))
            .style(move |_| theme::dialog_panel(appearance))
            .into()
    }
}

/// A plain-language label for the changed-files dialog — spelled out rather than `git status
/// --short`'s terse XY letters, since this dialog is read by anyone, not just git users.
fn changed_file_status_label(state: ChangeState) -> &'static str {
    match state {
        ChangeState::Staged => "Staged",
        ChangeState::Unstaged => "Unstaged",
        ChangeState::Untracked => "Untracked",
        ChangeState::Conflicted => "Conflicted",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_change_state_gets_its_own_plain_language_label() {
        let labels = [
            ChangeState::Staged,
            ChangeState::Unstaged,
            ChangeState::Untracked,
            ChangeState::Conflicted,
        ]
        .map(changed_file_status_label);
        assert_eq!(labels, ["Staged", "Unstaged", "Untracked", "Conflicted"]);
    }
}
