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
                        tracing::warn!(context = "git", %error, "status refresh failed");
                        self.error = Some(crate::app::ErrorNotice::new(
                            format!("Couldn't read git status: {error}"),
                            Some(Message::RefreshGitStatus),
                        ));
                    }
                }
                // Something changed again while this query was in flight (TASK-041) -- start the
                // trailing refresh `maybe_refresh_git_status` deferred instead of stacking.
                if std::mem::take(&mut self.git_refresh_pending) {
                    return self.refresh_git_status();
                }
                Task::none()
            }
            Message::RefreshDiffView => self.refresh_diff_view(),
            Message::DiffLoaded(path, result) => {
                // A reply for a document that's no longer open (closed, or another file opened
                // meanwhile) is stale; only the open document's answer is shown (STORY-078).
                if self.current_document().map(|doc| doc.path.as_path()) != Some(path.as_path()) {
                    return Task::none();
                }
                self.diff_loading = false;
                match result {
                    Ok(raw) => {
                        let content = self
                            .current_document()
                            .map_or_else(String::new, |doc| doc.raw.clone());
                        self.diff_lines = Some(crate::domain::diff::lines_for(&raw, &content));
                        self.diff_path = Some(path);
                    }
                    Err(error) => {
                        tracing::warn!(context = "git", %error, "diff refresh failed");
                        self.error = Some(crate::app::ErrorNotice::new(
                            format!("Couldn't read the diff: {error}"),
                            Some(Message::RefreshDiffView),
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
            Message::ShowGitChangedFiles => self.open_dialog(crate::app::Dialog::GitChangedFiles),
            Message::ShowGitCommit => {
                self.git_commit_message.clear();
                self.git_commit_error = None;
                self.open_dialog(crate::app::Dialog::GitCommit)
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
                        let restore = self.close_dialog();
                        self.git_commit_message.clear();
                        self.git_commit_error = None;
                        Task::batch([restore, self.refresh_git_status()])
                    }
                    Err(error) => {
                        tracing::warn!(context = "git", %error, "commit failed");
                        self.git_commit_error = Some(error.to_string());
                        Task::none()
                    }
                }
            }
            Message::GitFetch => self.start_git_write_op(crate::app::GitOp::Fetch),
            Message::GitFetchFinished(root, result) => {
                self.finish_git_write_op(root, result, "fetch")
            }
            Message::GitPullRebase => self.start_git_write_op(crate::app::GitOp::PullRebase),
            Message::GitPullRebaseFinished(root, result) => {
                self.finish_git_write_op(root, result, "pull")
            }
            Message::GitPush => self.start_git_write_op(crate::app::GitOp::Push),
            Message::GitPushFinished(root, result) => {
                self.finish_git_write_op(root, result, "push")
            }
            Message::GitStageAll => {
                let Some(status) = &self.git else {
                    return Task::none();
                };
                match git::stage_all(&status.repo_root) {
                    Ok(updated) => self.git = Some(updated),
                    Err(error) => {
                        tracing::warn!(context = "git", %error, "stage all failed");
                        self.error = Some(crate::app::ErrorNotice::new(
                            format!("Couldn't stage all: {error}"),
                            None,
                        ));
                    }
                }
                Task::none()
            }
            Message::GitUnstageAll => {
                let Some(status) = &self.git else {
                    return Task::none();
                };
                match git::unstage_all(&status.repo_root) {
                    Ok(updated) => self.git = Some(updated),
                    Err(error) => {
                        tracing::warn!(context = "git", %error, "unstage all failed");
                        self.error = Some(crate::app::ErrorNotice::new(
                            format!("Couldn't unstage all: {error}"),
                            None,
                        ));
                    }
                }
                Task::none()
            }
            Message::OpenGitClient => {
                let Some(status) = &self.git else {
                    return Task::none();
                };
                let Some(client) = self.config.git_client_choice() else {
                    self.error = Some(crate::app::ErrorNotice::new(
                        "No Git client configured".to_string(),
                        None,
                    ));
                    return Task::none();
                };
                let dir = status.repo_root.clone();
                let result = self.opener.open_in_git_client(&dir, client.command);
                self.report_failure(result, "open a Git client in", &dir, Message::OpenGitClient)
            }
            _ => unreachable!("git messages are routed by State::update"),
        }
    }

    /// Like [`Self::refresh_git_status`], for the event-driven triggers added in TASK-041 (a
    /// save, an externally-reloaded document, an externally-changed folder scan): asks for a
    /// fresh status, but coalesces with any query already in flight instead of starting a second
    /// one, so a burst of these events in quick succession collapses to one query plus at most
    /// one trailing query queued by `Message::GitStatusLoaded`. A no-op outside `Mode::Folder`.
    pub(crate) fn maybe_refresh_git_status(&mut self) -> Task<Message> {
        if self.root().is_none() {
            return Task::none();
        }
        if self.git_loading {
            self.git_refresh_pending = true;
            return Task::none();
        }
        Task::batch([self.refresh_git_status(), self.maybe_refresh_diff_view()])
    }

    /// Starts `refresh_diff_view` if the Diff view is open and not already loading (STORY-078).
    /// Piggybacked on every `maybe_refresh_git_status` call site -- open, save, reload, window
    /// focus, manual refresh -- since those are exactly the moments a shown diff could be stale
    /// too, with no new polling of its own (AC7).
    fn maybe_refresh_diff_view(&mut self) -> Task<Message> {
        if self.document_view != crate::app::DocumentView::Diff || self.diff_loading {
            return Task::none();
        }
        self.refresh_diff_view()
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
        if let Some(preset) = self.mock_git_status {
            self.git = Some(preset.status(&root));
            self.git_loading = false;
            return Task::none();
        }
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

    /// Starts a `domain::git::diff` query for the open document, off the UI thread; its result
    /// arrives as `Message::DiffLoaded`, named by the path it was asked about so a reply for a
    /// document that's no longer open is dropped rather than shown (STORY-078). Clears the
    /// cached diff instead of querying when there's no repo or no document open -- the Diff
    /// toggle is already disabled in that case (`State::diff_gutter_status`), so this is a
    /// defensive fallback, not the normal path.
    pub(crate) fn refresh_diff_view(&mut self) -> Task<Message> {
        let (Some(repo_root), Some(doc)) = (
            self.git.as_ref().map(|status| status.repo_root.clone()),
            self.current_document(),
        ) else {
            self.diff_lines = None;
            self.diff_path = None;
            self.diff_loading = false;
            return Task::none();
        };
        let path = doc.path.clone();
        // A purely untracked file (no HEAD blob at all) has nothing for `git diff HEAD` to
        // compare against -- skip the subprocess and render the whole file as additions
        // directly (AC3). A file that's untracked *and* staged-deleted (re-added after its
        // index entry was removed) still has a HEAD blob, so that combination falls through to
        // a real diff below, same as any other change.
        if matches!(
            self.diff_gutter_status(),
            Some(crate::domain::nav_git_status::GutterStatus::Unstaged(
                git::ChangeKind::Untracked
            ))
        ) {
            self.diff_lines = Some(crate::domain::diff::lines_for("", &doc.raw));
            self.diff_path = Some(path);
            self.diff_loading = false;
            return Task::none();
        }
        self.diff_loading = true;
        Task::perform(
            {
                let repo_root = repo_root.clone();
                let path = path.clone();
                async move {
                    tokio::task::spawn_blocking(move || git::diff(&repo_root, &path))
                        .await
                        .map_err(|error| format!("background task failed: {error}"))
                        .and_then(|result| result.map_err(|error| error.to_string()))
                }
            },
            move |result| Message::DiffLoaded(path.clone(), result),
        )
    }

    /// Starts `op` (`fetch`/`pull_rebase`/`push`) off the UI thread; its result arrives as the
    /// matching `...Finished` message, named by the repo root it was asked about.
    fn start_git_write_op(&mut self, op: crate::app::GitOp) -> Task<Message> {
        let Some(status) = &self.git else {
            return Task::none();
        };
        if self.git_op_in_flight.is_some() {
            return Task::none();
        }
        let root = status.repo_root.clone();
        self.git_op_in_flight = Some(op);
        let root_for_task = root.clone();
        // `verb` names the op for the log line below; the typed `GitWriteError` (not yet
        // collapsed to a `String`) carries `classify`'s AuthenticationFailed/Conflict/
        // Rejected/Network/Other kind, worth keeping distinct in the log even though the
        // `Message` the UI sees only needs the rendered text.
        let perform = move |run: fn(&std::path::Path) -> Result<(), git::GitWriteError>,
                            verb: &'static str| {
            Task::perform(
                {
                    let root = root_for_task.clone();
                    async move {
                        tokio::task::spawn_blocking(move || run(&root))
                            .await
                            .map_err(|error| format!("background task failed: {error}"))
                            .and_then(|result| {
                                result
                                    .inspect_err(|error| {
                                        tracing::warn!(context = "git", %error, verb, "write op failed");
                                    })
                                    .map_err(|error| error.to_string())
                            })
                    }
                },
                move |result| (root.clone(), result),
            )
        };
        match op {
            crate::app::GitOp::Fetch => perform(git::fetch, "fetch")
                .map(|(root, result)| Message::GitFetchFinished(root, result)),
            crate::app::GitOp::PullRebase => perform(git::pull_rebase, "pull")
                .map(|(root, result)| Message::GitPullRebaseFinished(root, result)),
            crate::app::GitOp::Push => perform(git::push, "push")
                .map(|(root, result)| Message::GitPushFinished(root, result)),
        }
    }

    /// Applies a finished fetch/pull/push: clears `git_op_in_flight`, discards a reply for a
    /// workspace that is no longer open (same staleness rule as `GitStatusLoaded`), refreshes
    /// status on success, and surfaces the domain-layer error through the app's existing
    /// error/toast path on failure.
    fn finish_git_write_op(
        &mut self,
        root: PathBuf,
        result: Result<(), String>,
        verb: &str,
    ) -> Task<Message> {
        if self.git.as_ref().map(|s| &s.repo_root) != Some(&root) {
            return Task::none();
        }
        self.git_op_in_flight = None;
        match result {
            Ok(()) => self.refresh_git_status(),
            Err(error) => {
                self.error = Some(crate::app::ErrorNotice::new(
                    format!("Couldn't {verb}: {error}"),
                    None,
                ));
                Task::none()
            }
        }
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
            workspace_prefix: String::new(),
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
    fn maybe_refresh_starts_a_query_when_none_is_in_flight() {
        let mut state = open_folder("/a");
        let _ = state.maybe_refresh_git_status();
        assert!(state.git_loading);
        assert!(!state.git_refresh_pending);
    }

    #[test]
    fn maybe_refresh_coalesces_with_a_query_already_in_flight() {
        let mut state = open_folder("/a");
        state.git_loading = true;
        let _ = state.maybe_refresh_git_status();
        // Still just the one query: a second was not started, only queued.
        assert!(state.git_loading);
        assert!(state.git_refresh_pending);
    }

    #[test]
    fn a_pending_refresh_starts_a_trailing_query_once_the_in_flight_one_lands() {
        let mut state = open_folder("/a");
        state.git_loading = true;
        state.git_refresh_pending = true;
        let _ = state.update(Message::GitStatusLoaded(
            PathBuf::from("/a"),
            Ok(Some(Box::new(status_at("/a")))),
        ));
        // The trailing refresh started a fresh query rather than leaving the pending flag set.
        assert!(state.git_loading);
        assert!(!state.git_refresh_pending);
    }

    #[test]
    fn maybe_refresh_outside_a_workspace_does_nothing() {
        let mut state = State::blank();
        let _ = state.maybe_refresh_git_status();
        assert!(!state.git_loading);
        assert!(!state.git_refresh_pending);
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

    /// A throwaway repo with one unstaged change, for `stage_all`/`unstage_all` tests.
    fn repo_with_an_unstaged_change(name: &str) -> crate::testutil::ScratchDir {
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
        run(&["commit", "-q", "-m", "initial"]);
        fs::write(dir.join("a.md"), "hello, changed").unwrap();
        dir
    }

    #[test]
    fn stage_all_applies_the_returned_status_directly() {
        let repo = repo_with_an_unstaged_change("stage-all");
        let mut state = open_folder(repo.path().to_str().unwrap());
        state.git = Some(status_at(repo.path().to_str().unwrap()));
        let _ = state.update(Message::GitStageAll);
        assert_eq!(state.git.as_ref().map(|s| s.staged), Some(1));
        assert_eq!(state.git.as_ref().map(|s| s.unstaged), Some(0));
    }

    #[test]
    fn unstage_all_applies_the_returned_status_directly() {
        let repo = repo_with_an_unstaged_change("unstage-all");
        let run = |args: &[&str]| {
            let output = Command::new("git")
                .current_dir(repo.path())
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "git {args:?} failed");
        };
        run(&["add", "a.md"]);
        let mut state = open_folder(repo.path().to_str().unwrap());
        state.git = Some(GitWorkspaceStatus {
            staged: 1,
            ..status_at(repo.path().to_str().unwrap())
        });
        let _ = state.update(Message::GitUnstageAll);
        assert_eq!(state.git.as_ref().map(|s| s.staged), Some(0));
        assert_eq!(state.git.as_ref().map(|s| s.unstaged), Some(1));
    }

    #[test]
    fn stage_all_without_a_git_status_does_nothing() {
        let mut state = open_folder("/a");
        let _ = state.update(Message::GitStageAll);
        assert!(state.error.is_none());
    }

    #[test]
    fn opening_a_configured_git_client_uses_the_repo_root() {
        let mut state = open_folder("/workspace/subdir");
        state.git = Some(GitWorkspaceStatus {
            repo_root: PathBuf::from("/workspace"),
            ..status_at("/workspace/subdir")
        });
        state.config.git.client = Some("gitkraken".to_string());
        let opener = RecordingOpener::default();
        state.opener = Box::new(opener.clone());
        let _ = state.update(Message::OpenGitClient);
        assert_eq!(
            opener.calls(),
            vec![OpenerCall::GitClient(
                PathBuf::from("/workspace"),
                "gitkraken".to_string()
            )]
        );
    }

    #[test]
    fn opening_a_git_client_with_none_configured_sets_the_error_banner() {
        let mut state = open_folder("/a");
        state.git = Some(status_at("/a"));
        let opener = RecordingOpener::default();
        state.opener = Box::new(opener.clone());
        let _ = state.update(Message::OpenGitClient);
        assert!(state.error.is_some());
        assert!(opener.calls().is_empty());
    }

    #[test]
    fn starting_a_fetch_sets_in_flight_and_a_second_one_is_ignored() {
        let mut state = open_folder("/a");
        state.git = Some(GitWorkspaceStatus {
            upstream: Some("origin/main".into()),
            ..status_at("/a")
        });
        let _ = state.update(Message::GitFetch);
        assert_eq!(state.git_op_in_flight, Some(crate::app::GitOp::Fetch));
        // A second start while one is already running is a no-op (still Fetch, not clobbered).
        let _ = state.update(Message::GitPush);
        assert_eq!(state.git_op_in_flight, Some(crate::app::GitOp::Fetch));
    }

    #[test]
    fn a_successful_fetch_clears_in_flight_and_refreshes_status() {
        let mut state = open_folder("/a");
        state.git = Some(status_at("/a"));
        state.git_op_in_flight = Some(crate::app::GitOp::Fetch);
        let _ = state.update(Message::GitFetchFinished(PathBuf::from("/a"), Ok(())));
        assert!(state.git_op_in_flight.is_none());
        assert!(state.git_loading);
    }

    #[test]
    fn a_failed_push_clears_in_flight_and_sets_the_error_banner() {
        let mut state = open_folder("/a");
        state.git = Some(status_at("/a"));
        state.git_op_in_flight = Some(crate::app::GitOp::Push);
        let _ = state.update(Message::GitPushFinished(
            PathBuf::from("/a"),
            Err("rejected".to_string()),
        ));
        assert!(state.git_op_in_flight.is_none());
        let error = state.error.expect("error banner shown");
        assert!(error.message.contains("rejected"));
    }

    #[test]
    fn a_stale_write_op_reply_leaves_in_flight_alone() {
        let mut state = open_folder("/a");
        state.git = Some(status_at("/a"));
        state.git_op_in_flight = Some(crate::app::GitOp::Fetch);
        let _ = state.update(Message::GitFetchFinished(PathBuf::from("/b"), Ok(())));
        // "/b" is not this workspace's repo root; the reply is stale and ignored, leaving the
        // (now-resetting-elsewhere) in-flight flag as it was.
        assert_eq!(state.git_op_in_flight, Some(crate::app::GitOp::Fetch));
        assert!(!state.git_loading);
    }

    /// A throwaway repo with one committed file and `name` open on disk but not yet committed
    /// or staged (STORY-078's Diff view tests).
    fn repo_with_an_untracked_file(name: &str, content: &str) -> crate::testutil::ScratchDir {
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
        fs::write(dir.join("README.md"), "placeholder").unwrap();
        run(&["add", "README.md"]);
        run(&["commit", "-q", "-m", "initial"]);
        fs::write(dir.join("new.md"), content).unwrap();
        dir
    }

    /// Opens `name` under `root`'s workspace with `status`'s one changed-file entry for it, as
    /// the Diff toggle sees it: `nav_git_status` keys off absolute, repo-relative-joined paths
    /// (`status.workspace_path` + the entry's path), so this mirrors the real `State` the
    /// toolbar button and `refresh_diff_view` run against instead of calling either directly.
    fn open_document_with_status(
        root: &std::path::Path,
        name: &str,
        status: GitWorkspaceStatus,
    ) -> State {
        let doc = crate::domain::document::Document::open(root.join(name)).unwrap();
        let mut state = open_folder(root.to_str().unwrap());
        state.mode = Mode::Folder {
            root: root.to_path_buf(),
            files: Vec::new(),
            query: String::new(),
            selected: Some(doc),
        };
        state.git = Some(status);
        state
    }

    #[test]
    fn an_untracked_open_document_renders_as_additions_without_a_git_diff_call() {
        let repo = repo_with_an_untracked_file("diff-untracked", "one\ntwo\n");
        let mut state = open_document_with_status(
            repo.path(),
            "new.md",
            GitWorkspaceStatus {
                changed_files: vec![crate::domain::git::ChangedFile {
                    path: PathBuf::from("new.md"),
                    state: crate::domain::git::ChangeState::Untracked,
                    kind: Some(crate::domain::git::ChangeKind::Untracked),
                }],
                ..status_at(repo.path().to_str().unwrap())
            },
        );

        let _ = state.update(Message::RefreshDiffView);

        // Resolved synchronously (`Task::none()`), unlike a tracked change: there is no HEAD
        // blob for `git diff` to compare against, so AC3 skips the subprocess entirely.
        assert!(!state.diff_loading);
        assert_eq!(
            state.diff_lines,
            Some(vec![
                crate::domain::diff::DiffLine::Added("one".to_string()),
                crate::domain::diff::DiffLine::Added("two".to_string()),
            ])
        );
    }

    #[test]
    fn the_diff_toggle_is_disabled_on_a_clean_document() {
        let repo = repo_with_an_untracked_file("diff-clean", "placeholder");
        // README.md is the committed, unmodified file -- no entry in `changed_files` at all.
        let state = open_document_with_status(
            repo.path(),
            "README.md",
            status_at(repo.path().to_str().unwrap()),
        );
        assert!(state.diff_gutter_status().is_none());
    }

    #[test]
    fn toggle_diff_view_enters_diff_and_starts_a_refresh_only_when_theres_something_to_diff() {
        let repo = repo_with_an_untracked_file("diff-toggle", "one\n");
        let mut state = open_document_with_status(
            repo.path(),
            "new.md",
            GitWorkspaceStatus {
                changed_files: vec![crate::domain::git::ChangedFile {
                    path: PathBuf::from("new.md"),
                    state: crate::domain::git::ChangeState::Untracked,
                    kind: Some(crate::domain::git::ChangeKind::Untracked),
                }],
                ..status_at(repo.path().to_str().unwrap())
            },
        );

        assert!(state.toggle_diff_view());
        assert_eq!(state.document_view, crate::app::DocumentView::Diff);

        // Toggling again leaves Diff, dropping the cached lines rather than starting a refresh.
        assert!(!state.toggle_diff_view());
        assert_eq!(state.document_view, crate::app::DocumentView::Preview);
        assert!(state.diff_lines.is_none());
    }

    #[test]
    fn toggle_diff_view_does_nothing_on_a_clean_document() {
        let repo = repo_with_an_untracked_file("diff-toggle-clean", "placeholder");
        let mut state = open_document_with_status(
            repo.path(),
            "README.md",
            status_at(repo.path().to_str().unwrap()),
        );
        assert!(!state.toggle_diff_view());
        assert_eq!(state.document_view, crate::app::DocumentView::Preview);
    }
}
