// SPDX-License-Identifier: GPL-3.0-or-later
//! The git footer (issue #77): refreshing its status and its menu's actions. `OpenGitMenu`
//! itself is routed through `update_context_menu`, alongside every other dropdown.

use crate::app::{Message, State};
use crate::domain::git;
use iced::Task;
use std::path::PathBuf;

impl State {
    pub(crate) fn update_git(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::RefreshGitStatus => self.refresh_git_status(),
            Message::GitStatusLoaded(root, result) => {
                // A reply for a workspace that is no longer open (closed, or another folder
                // opened meanwhile) is stale; only the current root's answer is shown.
                if self.root() != Some(root.as_path()) {
                    return Task::none();
                }
                self.git_loading = false;
                match result {
                    Ok(status) => self.git = status.map(|boxed| *boxed),
                    Err(error) => {
                        self.error = Some(crate::app::ErrorNotice::new(
                            format!("Couldn't read git status: {error}"),
                            Some(Message::RefreshGitStatus),
                        ));
                    }
                }
                Task::none()
            }
            Message::CopyGitBranchName => self.git.as_ref().map_or_else(Task::none, |status| {
                iced::clipboard::write(status.branch.label().to_string())
            }),
            Message::OpenGitTerminal => {
                let Some(status) = &self.git else {
                    return Task::none();
                };
                let dir = status.repo_root.clone();
                let result = self.opener.open_in_terminal(&dir);
                self.report_failure(result, "open a terminal in", &dir, Message::OpenGitTerminal)
            }
            Message::ShowGitChangedFiles => {
                self.menus.dialog = Some(crate::app::Dialog::GitChangedFiles);
                Task::none()
            }
            Message::ShowGitCommit => {
                self.git_commit_message.clear();
                self.git_commit_error = None;
                self.menus.dialog = Some(crate::app::Dialog::GitCommit);
                Task::none()
            }
            Message::GitCommitMessageChanged(text) => {
                self.git_commit_message = text;
                Task::none()
            }
            Message::CommitGit => {
                let Some(status) = &self.git else {
                    return Task::none();
                };
                match git::commit(&status.repo_root, &self.git_commit_message) {
                    Ok(_) => {
                        self.menus.dialog = None;
                        self.git_commit_message.clear();
                        self.git_commit_error = None;
                        self.refresh_git_status()
                    }
                    Err(error) => {
                        self.git_commit_error = Some(error.to_string());
                        Task::none()
                    }
                }
            }
            _ => unreachable!("git messages are routed by State::update"),
        }
    }

    /// Starts a `domain::git::status` query for the open workspace, off the UI thread; its result
    /// arrives as `Message::GitStatusLoaded`, named by the root it was asked about so a reply for
    /// a workspace that has since closed or changed is dropped rather than shown.
    pub(crate) fn refresh_git_status(&mut self) -> Task<Message> {
        let Some(root) = self.root().map(PathBuf::from) else {
            self.git = None;
            self.git_loading = false;
            return Task::none();
        };
        self.git_loading = true;
        Task::perform(
            {
                let root = root.clone();
                async move {
                    tokio::task::spawn_blocking(move || git::status(&root))
                        .await
                        .map_err(|error| format!("background task failed: {error}"))
                        .and_then(|result| result.map_err(|error| error.to_string()))
                        .map(|status| status.map(Box::new))
                }
            },
            move |result| Message::GitStatusLoaded(root.clone(), result),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Dialog, Mode, State};
    use crate::domain::git::{GitHead, GitWorkspaceStatus};
    use crate::testutil::{OpenerCall, RecordingOpener};
    use std::fs;
    use std::process::Command;

    fn status_at(repo_root: &str) -> GitWorkspaceStatus {
        GitWorkspaceStatus {
            repo_root: PathBuf::from(repo_root),
            workspace_path: PathBuf::from(repo_root),
            branch: GitHead::Branch("main".into()),
            upstream: None,
            ahead: None,
            behind: None,
            staged: 0,
            unstaged: 0,
            untracked: 0,
            conflicted: 0,
            changed_files: Vec::new(),
        }
    }

    fn open_folder(root: &str) -> State {
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: PathBuf::from(root),
            files: Vec::new(),
            query: String::new(),
            selected: None,
        };
        state
    }

    #[test]
    fn a_status_reply_for_the_open_workspace_is_applied() {
        let mut state = open_folder("/a");
        state.git_loading = true;
        let _ = state.update(Message::GitStatusLoaded(
            PathBuf::from("/a"),
            Ok(Some(Box::new(status_at("/a")))),
        ));
        assert!(!state.git_loading);
        assert_eq!(
            state.git.as_ref().map(|s| &s.repo_root),
            Some(&PathBuf::from("/a"))
        );
    }

    #[test]
    fn a_stale_reply_for_a_workspace_that_is_no_longer_open_is_discarded() {
        let mut state = open_folder("/a");
        state.git_loading = true;
        let _ = state.update(Message::GitStatusLoaded(
            PathBuf::from("/b"),
            Ok(Some(Box::new(status_at("/b")))),
        ));
        // Still loading, and no status stored: the reply named a workspace root this app isn't
        // showing (closed meanwhile, or another folder opened).
        assert!(state.git_loading);
        assert!(state.git.is_none());
    }

    #[test]
    fn a_failed_status_query_sets_the_error_banner_with_a_retry() {
        let mut state = open_folder("/a");
        let _ = state.update(Message::GitStatusLoaded(
            PathBuf::from("/a"),
            Err("git not found".into()),
        ));
        let error = state.error.expect("error banner shown");
        assert!(error.message.contains("git not found"));
        assert!(matches!(error.retry, Some(Message::RefreshGitStatus)));
    }

    #[test]
    fn refresh_outside_a_workspace_clears_any_status() {
        let mut state = State::blank();
        state.git = Some(status_at("/a"));
        state.git_loading = true;
        let _ = state.refresh_git_status();
        assert!(state.git.is_none());
        assert!(!state.git_loading);
    }

    #[test]
    fn refresh_inside_a_workspace_starts_loading() {
        let mut state = open_folder("/a");
        let _ = state.refresh_git_status();
        assert!(state.git_loading);
    }

    #[test]
    fn copy_branch_name_without_a_status_does_not_panic() {
        let mut state = State::blank();
        let _ = state.update(Message::CopyGitBranchName);
    }

    #[test]
    fn opening_a_terminal_uses_the_repo_root_not_the_workspace_path() {
        let mut state = open_folder("/workspace/subdir");
        state.git = Some(GitWorkspaceStatus {
            repo_root: PathBuf::from("/workspace"),
            ..status_at("/workspace/subdir")
        });
        let opener = RecordingOpener::default();
        state.opener = Box::new(opener.clone());
        let _ = state.update(Message::OpenGitTerminal);
        assert_eq!(
            opener.calls(),
            vec![OpenerCall::Terminal(PathBuf::from("/workspace"))]
        );
    }

    #[test]
    fn a_terminal_that_fails_to_open_sets_the_error_banner() {
        let mut state = open_folder("/a");
        state.git = Some(status_at("/a"));
        state.opener = Box::new(RecordingOpener::failing());
        let _ = state.update(Message::OpenGitTerminal);
        assert!(state.error.is_some());
    }

    #[test]
    fn opening_a_terminal_without_a_status_does_nothing() {
        let mut state = open_folder("/a");
        let opener = RecordingOpener::default();
        state.opener = Box::new(opener.clone());
        let _ = state.update(Message::OpenGitTerminal);
        assert!(opener.calls().is_empty());
    }

    #[test]
    fn view_changed_files_opens_its_dialog() {
        let mut state = open_folder("/a");
        let _ = state.update(Message::ShowGitChangedFiles);
        assert_eq!(state.menus.dialog, Some(Dialog::GitChangedFiles));
    }

    #[test]
    fn showing_the_commit_dialog_resets_its_draft_and_error() {
        let mut state = open_folder("/a");
        state.git_commit_message = "leftover from a previous open".to_string();
        state.git_commit_error = Some("leftover error".to_string());
        let _ = state.update(Message::ShowGitCommit);
        assert_eq!(state.menus.dialog, Some(Dialog::GitCommit));
        assert!(state.git_commit_message.is_empty());
        assert!(state.git_commit_error.is_none());
    }

    #[test]
    fn typing_a_commit_message_updates_the_draft() {
        let mut state = open_folder("/a");
        let _ = state.update(Message::GitCommitMessageChanged(
            "fix the thing".to_string(),
        ));
        assert_eq!(state.git_commit_message, "fix the thing");
    }

    /// A throwaway repo with one staged file, for commit tests that need `CommitGit` to run a
    /// real `git commit` against `State::git.repo_root`.
    fn repo_with_a_staged_file(name: &str) -> crate::testutil::ScratchDir {
        let dir = crate::testutil::scratch_dir(name);
        let run = |args: &[&str]| {
            let output = Command::new("git")
                .current_dir(&*dir)
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "git {args:?} failed");
        };
        run(&["init", "-q", "-b", "main"]);
        run(&["config", "user.email", "test@example.com"]);
        run(&["config", "user.name", "Test"]);
        fs::write(dir.join("a.md"), "hello").unwrap();
        run(&["add", "a.md"]);
        dir
    }

    #[test]
    fn committing_with_a_message_closes_the_dialog_and_refreshes_status() {
        let repo = repo_with_a_staged_file("commit-success");
        let mut state = open_folder(repo.path().to_str().unwrap());
        state.menus.dialog = Some(Dialog::GitCommit);
        state.git = Some(GitWorkspaceStatus {
            staged: 1,
            ..status_at(repo.path().to_str().unwrap())
        });
        state.git_commit_message = "a real commit message".to_string();

        let _ = state.update(Message::CommitGit);

        assert_eq!(state.menus.dialog, None);
        assert!(state.git_commit_message.is_empty());
        assert!(state.git_commit_error.is_none());
        let log = Command::new("git")
            .current_dir(repo.path())
            .args(["log", "-1", "--format=%s"])
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&log.stdout).trim(),
            "a real commit message"
        );
    }

    #[test]
    fn committing_with_nothing_staged_keeps_the_dialog_open_with_an_inline_error() {
        let dir = crate::testutil::scratch_dir("commit-nothing-staged");
        let run = |args: &[&str]| {
            let output = Command::new("git")
                .current_dir(&*dir)
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "git {args:?} failed");
        };
        run(&["init", "-q", "-b", "main"]);
        run(&["config", "user.email", "test@example.com"]);
        run(&["config", "user.name", "Test"]);
        fs::write(dir.join("a.md"), "hello").unwrap();
        run(&["add", "a.md"]);
        run(&["commit", "-q", "-m", "initial"]);

        let mut state = open_folder(dir.path().to_str().unwrap());
        state.menus.dialog = Some(Dialog::GitCommit);
        state.git = Some(status_at(dir.path().to_str().unwrap()));
        state.git_commit_message = "nothing to commit".to_string();

        let _ = state.update(Message::CommitGit);

        assert_eq!(state.menus.dialog, Some(Dialog::GitCommit));
        assert!(state.git_commit_error.is_some());
    }

    #[test]
    fn committing_without_a_git_status_does_nothing() {
        let mut state = open_folder("/a");
        state.menus.dialog = Some(Dialog::GitCommit);
        state.git_commit_message = "message".to_string();
        let _ = state.update(Message::CommitGit);
        assert_eq!(state.menus.dialog, Some(Dialog::GitCommit));
    }
}
