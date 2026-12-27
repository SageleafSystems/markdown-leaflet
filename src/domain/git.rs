// SPDX-License-Identifier: GPL-3.0-or-later
//! The open workspace's Git status, for the sidebar footer (TASK-014): branch, upstream
//! divergence, and change counts. Shells out to the `git` binary (`std::process::Command`, same
//! convention as `platform::opener` and `process::launcher`) rather than adding a `git2`
//! dependency — every fact here is one cheap one-shot invocation. Nothing here touches `iced`
//! widgets; the caller runs [`status`] (and the write operations below) off the UI thread.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("couldn't run git: {0}")]
    Spawn(std::io::Error),
    #[error("git {command} failed: {detail}")]
    CommandFailed {
        command: &'static str,
        detail: String,
    },
    #[error("git reported a status this app doesn't understand: {0:?}")]
    UnrecognizedStatus(String),
}

/// A failed `fetch`/`pull_rebase`/`push`, classified from `git`'s stderr text so the UI
/// (TASK-014.09) can show a message that fits the actual cause instead of a raw git error dump.
/// Classification is a best-effort substring match against git's (unstable, locale-dependent)
/// messages, not a stable API `git` promises — `Other` is always a safe fallback.
#[derive(Debug, thiserror::Error)]
pub enum GitWriteError {
    #[error("couldn't run git: {0}")]
    Spawn(std::io::Error),
    #[error("authentication failed: {0}")]
    AuthenticationFailed(String),
    /// A `pull --rebase` stopped on a conflict; the rebase has already been aborted, so the
    /// workspace is back to its pre-pull state, never left mid-rebase.
    #[error("pull stopped on a conflict (aborted, workspace unchanged): {0}")]
    Conflict(String),
    /// A `push` was rejected (usually non-fast-forward: the remote has commits this branch
    /// doesn't).
    #[error("push rejected: {0}")]
    Rejected(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("git {command} failed: {detail}")]
    Other {
        command: &'static str,
        detail: String,
    },
}

impl GitWriteError {
    fn classify(command: &'static str, output: &Output) -> Self {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let detail = if detail.is_empty() {
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        } else {
            detail
        };
        let lower = detail.to_ascii_lowercase();
        if lower.contains("authentication failed")
            || lower.contains("could not read username")
            || lower.contains("permission denied (publickey)")
        {
            Self::AuthenticationFailed(detail)
        } else if lower.contains("conflict") {
            Self::Conflict(detail)
        } else if lower.contains("[rejected]") || lower.contains("non-fast-forward") {
            Self::Rejected(detail)
        } else if lower.contains("could not resolve host")
            || lower.contains("connection timed out")
            || lower.contains("could not connect")
            || lower.contains("network is unreachable")
        {
            Self::Network(detail)
        } else {
            Self::Other { command, detail }
        }
    }
}

/// What `HEAD` names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitHead {
    /// An ordinary checked-out branch with at least one commit.
    Branch(String),
    /// `HEAD` does not point at a branch; carries its short commit hash.
    Detached(String),
    /// A checked-out branch with no commits yet.
    Unborn(String),
}

impl GitHead {
    /// The name to show in the footer: the branch name, or the detached SHA.
    pub fn label(&self) -> &str {
        match self {
            Self::Branch(name) | Self::Unborn(name) => name,
            Self::Detached(sha) => sha,
        }
    }
}

/// How one changed path is categorized, from `git status --porcelain=v1`'s two-letter code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeState {
    Staged,
    Unstaged,
    Untracked,
    Conflicted,
}

/// Which kind of change a path has, from one porcelain letter -- the file nav's per-file git
/// gutter icon (STORY-077). The existing `ChangeState`/counts above stay letter-blind on
/// purpose (the footer and Changed Files dialog don't need this); this is additional, not a
/// replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    /// `M` (modified) or `T` (type changed).
    Modified,
    /// `A` (added) or `C` (copied).
    Added,
    /// `R` (renamed).
    Renamed,
    /// `D` (deleted).
    Deleted,
    /// `??` (untracked).
    Untracked,
}

#[derive(Debug, Clone)]
pub struct ChangedFile {
    pub path: PathBuf,
    pub state: ChangeState,
    /// `None` only for `ChangeState::Conflicted`, which the nav gutter shows as a single
    /// warning glyph rather than a kind-specific one.
    pub kind: Option<ChangeKind>,
}

/// The open workspace's Git status, or `None` when it isn't inside a repository.
#[derive(Debug, Clone)]
pub struct GitWorkspaceStatus {
    pub repo_root: PathBuf,
    /// The folder that was actually opened, which `workspace_prefix` is resolved from (STORY-077
    /// maps `changed_files`' repo-relative paths to nav paths with it); the single-row V1 footer
    /// (TASK-014.03) still shows the repo-relative branch/status only, not this path itself.
    pub workspace_path: PathBuf,
    /// `workspace_path`'s location under `repo_root`, from `git rev-parse --show-prefix` run at
    /// `workspace_path` -- forward-slash-separated with a trailing slash, or empty when
    /// `workspace_path` *is* `repo_root` (STORY-077). Resolved by git's own cwd handling rather
    /// than comparing paths ourselves, so a workspace reached through a symlink, or one that is a
    /// repo subfolder, still maps correctly (see STORY-043). A write op that re-reads status by
    /// re-running it at `repo_root` (`stage_all`/`unstage_all`/`commit`, below) necessarily gets
    /// the empty prefix back, same approximation `workspace_path` itself already made there.
    pub workspace_prefix: String,
    pub branch: GitHead,
    /// `None` means no upstream is configured — used by the git menu (TASK-014.09) to disable
    /// Fetch/Pull/Push, since the name itself isn't shown anywhere yet.
    pub upstream: Option<String>,
    pub ahead: Option<usize>,
    pub behind: Option<usize>,
    /// File counts, not changed-line counts. A file with both staged and unstaged hunks is
    /// counted in both `staged` and `unstaged`.
    pub staged: usize,
    pub unstaged: usize,
    pub untracked: usize,
    pub conflicted: usize,
    pub changed_files: Vec<ChangedFile>,
}

/// The open workspace's Git status, or `Ok(None)` when `workspace_root` isn't inside a Git
/// repository (worktrees included — `git rev-parse --show-toplevel` resolves a worktree's own
/// toplevel, not its main checkout's).
pub fn status(workspace_root: &Path) -> Result<Option<GitWorkspaceStatus>, GitError> {
    let Some(repo_root) = toplevel(workspace_root)? else {
        return Ok(None);
    };
    let branch = head(&repo_root)?;
    let Divergence {
        upstream,
        ahead,
        behind,
    } = match &branch {
        GitHead::Branch(_) => divergence(&repo_root)?,
        GitHead::Detached(_) | GitHead::Unborn(_) => Divergence {
            upstream: None,
            ahead: None,
            behind: None,
        },
    };
    let changed_files = porcelain_status(&repo_root)?;
    let workspace_prefix = show_prefix(workspace_root)?;
    let mut staged = 0;
    let mut unstaged = 0;
    let mut untracked = 0;
    let mut conflicted = 0;
    for file in &changed_files {
        match file.state {
            ChangeState::Staged => staged += 1,
            ChangeState::Unstaged => unstaged += 1,
            ChangeState::Untracked => untracked += 1,
            ChangeState::Conflicted => conflicted += 1,
        }
    }
    Ok(Some(GitWorkspaceStatus {
        repo_root,
        workspace_path: workspace_root.to_path_buf(),
        workspace_prefix,
        branch,
        upstream,
        ahead,
        behind,
        staged,
        unstaged,
        untracked,
        conflicted,
        changed_files,
    }))
}

/// `git fetch`, for the open workspace's remote. No output is parsed; a caller refreshes
/// [`status`] afterward to see any new ahead/behind counts.
pub fn fetch(repo_root: &Path) -> Result<(), GitWriteError> {
    run_write(repo_root, "fetch", &["fetch"])
}

/// `git pull --rebase`. On a conflict, aborts the rebase before returning
/// [`GitWriteError::Conflict`], so the workspace is left exactly as it was, never mid-rebase.
pub fn pull_rebase(repo_root: &Path) -> Result<(), GitWriteError> {
    match run_write(repo_root, "pull --rebase", &["pull", "--rebase"]) {
        Err(GitWriteError::Conflict(detail)) => {
            let _ = run(repo_root, &["rebase", "--abort"]);
            Err(GitWriteError::Conflict(detail))
        }
        other => other,
    }
}

/// `git push`, to the current branch's configured upstream.
pub fn push(repo_root: &Path) -> Result<(), GitWriteError> {
    run_write(repo_root, "push", &["push"])
}

/// `git add -A`, then the resulting [`status`] so the caller sees the new staged/unstaged/changed
/// counts without a second round trip.
pub fn stage_all(repo_root: &Path) -> Result<GitWorkspaceStatus, GitError> {
    run_local(repo_root, "add -A", &["add", "-A"])
}

/// `git reset` (unstages everything, keeps working-tree changes), then the resulting [`status`].
pub fn unstage_all(repo_root: &Path) -> Result<GitWorkspaceStatus, GitError> {
    run_local(repo_root, "reset", &["reset"])
}

/// `git commit -m message`, then the resulting [`status`]. `message` is passed as `git`'s own
/// `-m` argument, never shell-interpolated, so it can contain anything (quotes, newlines) without
/// special handling. Fails (via `status --porcelain`'s exit code, surfaced as
/// `GitError::CommandFailed`) the same way it would from the command line: nothing staged, an
/// empty message, or a rejecting commit hook.
pub fn commit(repo_root: &Path, message: &str) -> Result<GitWorkspaceStatus, GitError> {
    let output = run(repo_root, &["commit", "-m", message])?;
    if !output.status.success() {
        // `git commit` prints "nothing to commit" to stdout, not stderr, unlike most failures.
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let detail = if stderr.is_empty() {
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        } else {
            stderr
        };
        return Err(GitError::CommandFailed {
            command: "commit",
            detail,
        });
    }
    status(repo_root)?.ok_or_else(|| GitError::CommandFailed {
        command: "commit",
        detail: "workspace is no longer a Git repository".to_string(),
    })
}

/// A unified diff of `path`'s on-disk content against `HEAD` (STORY-078's preview-pane Diff
/// view): `git diff --no-color -U3 HEAD -- <path>`, 3 lines of context per hunk, matching `git
/// diff`'s own default. Empty (not an error) for a clean file, and for a purely untracked one --
/// `git diff HEAD` only ever considers paths that exist in `HEAD` or the index, so a path with
/// neither has nothing to compare against; the caller renders that case as the whole file being
/// added instead (`domain::diff::lines_for`), using content it already has in memory rather than
/// a second read here.
pub fn diff(repo_root: &Path, path: &Path) -> Result<String, GitError> {
    let output = run(
        repo_root,
        &[
            "diff",
            "--no-color",
            "-U3",
            "HEAD",
            "--",
            &path.to_string_lossy(),
        ],
    )?;
    if !output.status.success() {
        return Err(GitError::CommandFailed {
            command: "diff",
            detail: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Runs a network write operation (fetch/pull/push): success is `Ok(())`, failure is classified
/// from `git`'s output via [`GitWriteError::classify`].
fn run_write(repo_root: &Path, command: &'static str, args: &[&str]) -> Result<(), GitWriteError> {
    let output = Command::new("git")
        .current_dir(repo_root)
        .args(args)
        .output()
        .map_err(GitWriteError::Spawn)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(GitWriteError::classify(command, &output))
    }
}

/// Runs a local (no-network) write operation, then re-reads [`status`] for the caller.
fn run_local(
    repo_root: &Path,
    command: &'static str,
    args: &[&str],
) -> Result<GitWorkspaceStatus, GitError> {
    let output = run(repo_root, args)?;
    if !output.status.success() {
        return Err(GitError::CommandFailed {
            command,
            detail: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    // `status` re-resolves the toplevel itself; `repo_root` is already a resolved repo root, so
    // `Ok(None)` here would mean the repo vanished mid-operation, not a normal outcome, but is
    // still reported as `None` rather than panicking.
    status(repo_root)?.ok_or_else(|| GitError::CommandFailed {
        command,
        detail: "workspace is no longer a Git repository".to_string(),
    })
}

/// Runs `git` with `args` in `root`, returning its raw output.
fn run(root: &Path, args: &[&str]) -> Result<Output, GitError> {
    Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .map_err(GitError::Spawn)
}

fn stdout_trimmed(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// `git rev-parse --show-toplevel`: `Ok(None)` outside any repository.
fn toplevel(workspace_root: &Path) -> Result<Option<PathBuf>, GitError> {
    let output = run(workspace_root, &["rev-parse", "--show-toplevel"])?;
    if !output.status.success() {
        return Ok(None);
    }
    Ok(Some(PathBuf::from(stdout_trimmed(&output))))
}

/// `git rev-parse --show-prefix`, run at `workspace_root`: the repo-relative path down to it
/// (STORY-077's nav path mapping). Already known to succeed by the time this runs -- `status`
/// only calls it after `toplevel` has confirmed `workspace_root` is inside a repository.
fn show_prefix(workspace_root: &Path) -> Result<String, GitError> {
    let output = run(workspace_root, &["rev-parse", "--show-prefix"])?;
    if !output.status.success() {
        return Err(GitError::CommandFailed {
            command: "rev-parse --show-prefix",
            detail: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(stdout_trimmed(&output))
}

/// What `HEAD` names: a branch (`Branch`/`Unborn`) or a detached commit.
fn head(repo_root: &Path) -> Result<GitHead, GitError> {
    let symbolic = run(repo_root, &["symbolic-ref", "--short", "-q", "HEAD"])?;
    if symbolic.status.success() {
        let name = stdout_trimmed(&symbolic);
        let has_commit = run(repo_root, &["rev-parse", "--verify", "-q", "HEAD"])?
            .status
            .success();
        return Ok(if has_commit {
            GitHead::Branch(name)
        } else {
            GitHead::Unborn(name)
        });
    }
    let sha = run(repo_root, &["rev-parse", "--short", "HEAD"])?;
    if !sha.status.success() {
        return Err(GitError::CommandFailed {
            command: "rev-parse --short HEAD",
            detail: String::from_utf8_lossy(&sha.stderr).trim().to_string(),
        });
    }
    Ok(GitHead::Detached(stdout_trimmed(&sha)))
}

/// Upstream name and ahead/behind counts against it; all `None` when there is no upstream.
/// `divergence`'s result: no upstream (every field `None`), or an upstream with its ahead/behind
/// counts against `HEAD`.
struct Divergence {
    upstream: Option<String>,
    ahead: Option<usize>,
    behind: Option<usize>,
}

fn divergence(repo_root: &Path) -> Result<Divergence, GitError> {
    let upstream = run(
        repo_root,
        &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"],
    )?;
    if !upstream.status.success() {
        return Ok(Divergence {
            upstream: None,
            ahead: None,
            behind: None,
        });
    }
    let upstream_name = stdout_trimmed(&upstream);
    let counts = run(
        repo_root,
        &["rev-list", "--left-right", "--count", "@{u}...HEAD"],
    )?;
    if !counts.status.success() {
        return Err(GitError::CommandFailed {
            command: "rev-list --left-right --count",
            detail: String::from_utf8_lossy(&counts.stderr).trim().to_string(),
        });
    }
    let text = stdout_trimmed(&counts);
    let mut parts = text.split_whitespace();
    let behind = parts.next().and_then(|n| n.parse().ok());
    let ahead = parts.next().and_then(|n| n.parse().ok());
    Ok(Divergence {
        upstream: Some(upstream_name),
        ahead,
        behind,
    })
}

/// `git status --porcelain=v1 -z --untracked-files=all`, parsed into one `ChangedFile` per
/// entry. `-z` NUL-terminates records and leaves paths unquoted/unescaped, so a path with spaces
/// or unusual bytes round-trips exactly instead of depending on `core.quotePath` string escaping.
fn porcelain_status(repo_root: &Path) -> Result<Vec<ChangedFile>, GitError> {
    let output = run(
        repo_root,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    )?;
    if !output.status.success() {
        return Err(GitError::CommandFailed {
            command: "status --porcelain=v1",
            detail: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    let raw = String::from_utf8_lossy(&output.stdout);
    let mut fields = raw.split('\0').filter(|field| !field.is_empty());
    let mut files = Vec::new();
    while let Some(entry) = fields.next() {
        let Some(code) = entry.get(..2) else {
            return Err(GitError::UnrecognizedStatus(entry.to_string()));
        };
        let Some(path) = entry.get(3..) else {
            return Err(GitError::UnrecognizedStatus(entry.to_string()));
        };
        let mut chars = code.chars();
        let (Some(x), Some(y)) = (chars.next(), chars.next()) else {
            return Err(GitError::UnrecognizedStatus(entry.to_string()));
        };
        // A rename/copy entry carries a second NUL-terminated field, the path it was renamed or
        // copied from; this app only tracks the current path, so that field is skipped.
        if x == 'R' || x == 'C' {
            fields.next();
        }
        for (state, kind) in classify(x, y) {
            files.push(ChangedFile {
                path: PathBuf::from(path),
                state,
                kind,
            });
        }
    }
    Ok(files)
}

/// Which `(ChangeState, ChangeKind)` pairs a porcelain `XY` code maps to — usually one, but a
/// partially staged file (e.g. `MM`) is both `Staged` and `Unstaged` at once, independently
/// classified from `x` and `y` (so `MD` is a staged modification and an unstaged deletion, not
/// two modifications; counts are per file, not exclusive categories — see
/// `GitWorkspaceStatus::staged`'s doc).
fn classify(x: char, y: char) -> Vec<(ChangeState, Option<ChangeKind>)> {
    const CONFLICT_PAIRS: [(char, char); 7] = [
        ('D', 'D'),
        ('A', 'A'),
        ('U', 'U'),
        ('A', 'U'),
        ('U', 'A'),
        ('D', 'U'),
        ('U', 'D'),
    ];
    if x == '?' && y == '?' {
        return vec![(ChangeState::Untracked, Some(ChangeKind::Untracked))];
    }
    if CONFLICT_PAIRS.contains(&(x, y)) {
        return vec![(ChangeState::Conflicted, None)];
    }
    let mut states = Vec::with_capacity(2);
    if x != ' ' && x != '?' {
        states.push((ChangeState::Staged, Some(kind_of(x))));
    }
    if y != ' ' && y != '?' {
        states.push((ChangeState::Unstaged, Some(kind_of(y))));
    }
    states
}

/// A porcelain letter (other than `?`, the untracked sentinel `classify` handles itself, and the
/// unmerged letters, caught by `CONFLICT_PAIRS` first) to the kind its gutter icon shows.
fn kind_of(code: char) -> ChangeKind {
    match code {
        'A' | 'C' => ChangeKind::Added,
        'R' => ChangeKind::Renamed,
        'D' => ChangeKind::Deleted,
        // 'M', 'T', and defensively anything else porcelain might ever add.
        _ => ChangeKind::Modified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// A unique scratch directory, deleted on drop. No `tempfile`/`tempdir` dependency: a
    /// counter plus the process id keeps parallel test runs from colliding.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "markdown-leaflet-git-test-{}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A throwaway repo under a fresh [`TempDir`], with `git`'s author identity set so commands
    /// that need one (commit) don't fail in a CI sandbox with no global config.
    struct Repo {
        dir: TempDir,
    }

    impl Repo {
        fn init() -> Self {
            let dir = TempDir::new();
            run_ok(dir.path(), &["init", "-q", "-b", "main"]);
            run_ok(dir.path(), &["config", "user.email", "test@example.com"]);
            run_ok(dir.path(), &["config", "user.name", "Test"]);
            Self { dir }
        }

        fn path(&self) -> &Path {
            self.dir.path()
        }

        fn commit(&self, name: &str, contents: &str) {
            fs::write(self.path().join(name), contents).unwrap();
            run_ok(self.path(), &["add", name]);
            run_ok(self.path(), &["commit", "-q", "-m", "msg"]);
        }
    }

    fn run_ok(dir: &Path, args: &[&str]) {
        let output = Command::new("git")
            .current_dir(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn a_folder_outside_any_repo_has_no_status() {
        let dir = TempDir::new();
        assert!(status(dir.path()).unwrap().is_none());
    }

    #[test]
    fn a_fresh_repo_before_the_first_commit_is_unborn() {
        let repo = Repo::init();
        let status = status(repo.path()).unwrap().unwrap();
        assert_eq!(status.branch, GitHead::Unborn("main".into()));
        assert_eq!(status.upstream, None);
        assert_eq!(status.ahead, None);
        assert_eq!(status.behind, None);
    }

    #[test]
    fn a_committed_branch_with_no_upstream_reports_none_not_an_error() {
        let repo = Repo::init();
        repo.commit("a.md", "hello");
        let status = status(repo.path()).unwrap().unwrap();
        assert_eq!(status.branch, GitHead::Branch("main".into()));
        assert_eq!(status.upstream, None);
        assert_eq!(status.ahead, None);
        assert_eq!(status.behind, None);
    }

    #[test]
    fn ahead_and_behind_are_counted_against_the_upstream() {
        let upstream = Repo::init();
        upstream.commit("a.md", "hello");
        let local = Repo::init();
        run_ok(
            local.path(),
            &["remote", "add", "origin", upstream.path().to_str().unwrap()],
        );
        run_ok(local.path(), &["fetch", "-q", "origin"]);
        run_ok(
            local.path(),
            &["checkout", "-q", "-b", "main", "origin/main"],
        );
        run_ok(
            local.path(),
            &["branch", "-q", "--set-upstream-to=origin/main", "main"],
        );
        local.commit("b.md", "local change");
        upstream.commit("c.md", "upstream change");
        run_ok(local.path(), &["fetch", "-q", "origin"]);

        let status = status(local.path()).unwrap().unwrap();
        assert_eq!(status.upstream.as_deref(), Some("origin/main"));
        assert_eq!(status.ahead, Some(1));
        assert_eq!(status.behind, Some(1));
    }

    #[test]
    fn a_detached_checkout_carries_no_upstream_and_a_short_sha() {
        let repo = Repo::init();
        repo.commit("a.md", "hello");
        let head = run(repo.path(), &["rev-parse", "HEAD"]).unwrap();
        let sha = stdout_trimmed(&head);
        run_ok(repo.path(), &["checkout", "-q", &sha]);

        let status = status(repo.path()).unwrap().unwrap();
        assert!(matches!(status.branch, GitHead::Detached(_)));
        assert_eq!(status.upstream, None);
    }

    #[test]
    fn a_worktree_resolves_its_own_toplevel_not_the_main_checkouts() {
        let repo = Repo::init();
        repo.commit("a.md", "hello");
        run_ok(repo.path(), &["branch", "-q", "feature"]);
        let worktree_dir = TempDir::new();
        // `git worktree add` refuses a target that already exists, even empty; use a path under
        // it instead of the directory `TempDir` already created.
        let target = worktree_dir.path().join("wt");
        run_ok(
            repo.path(),
            &["worktree", "add", "-q", target.to_str().unwrap(), "feature"],
        );
        fs::write(target.join("b.md"), "untracked in the worktree").unwrap();

        let status = status(&target).unwrap().unwrap();
        // `git rev-parse --show-toplevel` (what `repo_root` comes from) always resolves
        // symlinks; canonicalize `target` too so this holds on macOS, where the system temp
        // dir is under `/var`, itself a symlink to `/private/var`.
        assert_eq!(
            status.repo_root.canonicalize().unwrap(),
            target.canonicalize().unwrap()
        );
        assert_eq!(status.branch, GitHead::Branch("feature".into()));
        assert_eq!(status.untracked, 1);
    }

    #[test]
    fn porcelain_categories_are_counted_as_file_counts() {
        let repo = Repo::init();
        repo.commit("staged_and_unstaged.md", "v1");
        fs::write(repo.path().join("staged_and_unstaged.md"), "v2").unwrap();
        run_ok(repo.path(), &["add", "staged_and_unstaged.md"]);
        fs::write(repo.path().join("staged_and_unstaged.md"), "v3").unwrap();
        fs::write(repo.path().join("untracked.md"), "new").unwrap();

        let status = status(repo.path()).unwrap().unwrap();
        assert_eq!(status.staged, 1);
        assert_eq!(status.unstaged, 1);
        assert_eq!(status.untracked, 1);
        assert_eq!(status.conflicted, 0);
        let states: Vec<ChangeState> = status
            .changed_files
            .iter()
            .filter(|f| f.path == Path::new("staged_and_unstaged.md"))
            .map(|f| f.state)
            .collect();
        assert_eq!(states, vec![ChangeState::Staged, ChangeState::Unstaged]);
    }

    #[test]
    fn each_sides_kind_is_classified_independently() {
        let repo = Repo::init();
        repo.commit("renamed.md", "v1");
        repo.commit("mixed.md", "v1");
        run_ok(repo.path(), &["mv", "renamed.md", "renamed-to.md"]);
        fs::write(repo.path().join("mixed.md"), "v2").unwrap();
        run_ok(repo.path(), &["add", "mixed.md"]);
        fs::remove_file(repo.path().join("mixed.md")).unwrap();
        fs::write(repo.path().join("new.md"), "new").unwrap();

        let status = status(repo.path()).unwrap().unwrap();
        let kind_of = |name: &str, state: ChangeState| {
            status
                .changed_files
                .iter()
                .find(|f| f.path == Path::new(name) && f.state == state)
                .and_then(|f| f.kind)
        };
        // `renamed-to.md` is staged (added to the index under its new name); `mixed.md` was
        // staged modified (`add`), then deleted from the working tree -- a staged modification
        // paired with an unstaged deletion at the *same* path, each independently classified.
        assert_eq!(
            kind_of("renamed-to.md", ChangeState::Staged),
            Some(ChangeKind::Renamed)
        );
        assert_eq!(
            kind_of("mixed.md", ChangeState::Staged),
            Some(ChangeKind::Modified)
        );
        assert_eq!(
            kind_of("mixed.md", ChangeState::Unstaged),
            Some(ChangeKind::Deleted)
        );
        assert_eq!(
            kind_of("new.md", ChangeState::Untracked),
            Some(ChangeKind::Untracked)
        );
    }

    #[test]
    fn a_merge_conflict_is_reported_once_as_conflicted() {
        let repo = Repo::init();
        repo.commit("f.md", "base");
        run_ok(repo.path(), &["checkout", "-q", "-b", "feature"]);
        fs::write(repo.path().join("f.md"), "feature change").unwrap();
        run_ok(repo.path(), &["commit", "-qam", "feature"]);
        run_ok(repo.path(), &["checkout", "-q", "main"]);
        fs::write(repo.path().join("f.md"), "main change").unwrap();
        run_ok(repo.path(), &["commit", "-qam", "main"]);
        // A real merge conflict; its nonzero exit is expected here, not an assertion target.
        let _ = Command::new("git")
            .current_dir(repo.path())
            .args(["merge", "-q", "--no-ff", "--no-edit", "feature"])
            .output();

        let status = status(repo.path()).unwrap().unwrap();
        assert_eq!(status.conflicted, 1);
        assert_eq!(status.staged, 0);
        assert_eq!(status.unstaged, 0);
        assert_eq!(status.changed_files[0].kind, None);
    }

    #[test]
    fn workspace_prefix_is_empty_at_the_repo_root_and_set_in_a_subfolder() {
        let repo = Repo::init();
        repo.commit("a.md", "hello");
        fs::create_dir_all(repo.path().join("sub/deeper")).unwrap();

        assert_eq!(status(repo.path()).unwrap().unwrap().workspace_prefix, "");
        assert_eq!(
            status(&repo.path().join("sub/deeper"))
                .unwrap()
                .unwrap()
                .workspace_prefix,
            "sub/deeper/"
        );
    }

    /// `upstream`/`local` pair wired the same way as `ahead_and_behind_are_counted_against_the_
    /// upstream`: `local` tracks `origin/main` in `upstream`, over a `file://`-style local path
    /// (no real network), so fetch/pull/push exercise the real transport without ever leaving
    /// the machine.
    fn upstream_and_tracking_local() -> (Repo, Repo) {
        let upstream = Repo::init();
        upstream.commit("a.md", "hello");
        let local = Repo::init();
        run_ok(
            local.path(),
            &["remote", "add", "origin", upstream.path().to_str().unwrap()],
        );
        run_ok(local.path(), &["fetch", "-q", "origin"]);
        run_ok(
            local.path(),
            &["checkout", "-q", "-b", "main", "origin/main"],
        );
        run_ok(
            local.path(),
            &["branch", "-q", "--set-upstream-to=origin/main", "main"],
        );
        (upstream, local)
    }

    #[test]
    fn fetch_succeeds_and_updates_the_remote_tracking_branch() {
        let (upstream, local) = upstream_and_tracking_local();
        upstream.commit("b.md", "new upstream commit");
        fetch(local.path()).unwrap();
        let tracking = run(local.path(), &["rev-parse", "origin/main"]).unwrap();
        let head = run(upstream.path(), &["rev-parse", "HEAD"]).unwrap();
        assert_eq!(stdout_trimmed(&tracking), stdout_trimmed(&head));
    }

    #[test]
    fn fetch_from_a_nonexistent_remote_path_fails() {
        let repo = Repo::init();
        repo.commit("a.md", "hello");
        run_ok(
            repo.path(),
            &["remote", "add", "origin", "/nonexistent/path/to/a/repo"],
        );
        let error = fetch(repo.path()).unwrap_err();
        assert!(matches!(error, GitWriteError::Other { .. }));
    }

    #[test]
    fn pull_rebase_fast_forwards_cleanly() {
        let (upstream, local) = upstream_and_tracking_local();
        upstream.commit("b.md", "new upstream commit");
        pull_rebase(local.path()).unwrap();
        let head = run(local.path(), &["rev-parse", "HEAD"]).unwrap();
        let upstream_head = run(upstream.path(), &["rev-parse", "HEAD"]).unwrap();
        assert_eq!(stdout_trimmed(&head), stdout_trimmed(&upstream_head));
    }

    #[test]
    fn pull_rebase_on_a_conflict_aborts_and_leaves_the_workspace_unchanged() {
        let (upstream, local) = upstream_and_tracking_local();
        upstream.commit("shared.md", "upstream change");
        local.commit("shared.md", "conflicting local change");
        let local_head_before = stdout_trimmed(&run(local.path(), &["rev-parse", "HEAD"]).unwrap());

        let error = pull_rebase(local.path()).unwrap_err();

        assert!(matches!(error, GitWriteError::Conflict(_)));
        assert!(
            !local.path().join(".git/rebase-merge").exists()
                && !local.path().join(".git/rebase-apply").exists(),
            "a failed pull must leave no rebase in progress"
        );
        let local_head_after = stdout_trimmed(&run(local.path(), &["rev-parse", "HEAD"]).unwrap());
        assert_eq!(
            local_head_before, local_head_after,
            "an aborted rebase must restore the original HEAD"
        );
    }

    /// Configures `main` to push/pull `origin/main` without requiring that ref to already exist
    /// locally — unlike `branch --set-upstream-to`, which refuses when the remote-tracking ref
    /// hasn't been fetched yet.
    fn configure_upstream_to_origin_main(repo: &Path) {
        run_ok(repo, &["config", "branch.main.remote", "origin"]);
        run_ok(repo, &["config", "branch.main.merge", "refs/heads/main"]);
    }

    #[test]
    fn push_succeeds_against_a_bare_remote() {
        let bare = TempDir::new();
        run_ok(bare.path(), &["init", "-q", "--bare", "-b", "main"]);
        let local = Repo::init();
        local.commit("a.md", "hello");
        run_ok(
            local.path(),
            &["remote", "add", "origin", bare.path().to_str().unwrap()],
        );
        configure_upstream_to_origin_main(local.path());

        push(local.path()).unwrap();

        let bare_head = run(bare.path(), &["rev-parse", "main"]).unwrap();
        let local_head = run(local.path(), &["rev-parse", "HEAD"]).unwrap();
        assert_eq!(stdout_trimmed(&bare_head), stdout_trimmed(&local_head));
    }

    #[test]
    fn push_rejected_by_a_diverged_remote_is_classified_as_rejected() {
        let bare = TempDir::new();
        run_ok(bare.path(), &["init", "-q", "--bare", "-b", "main"]);
        let other = Repo::init();
        run_ok(
            other.path(),
            &["remote", "add", "origin", bare.path().to_str().unwrap()],
        );
        other.commit("a.md", "from another clone");
        run_ok(other.path(), &["push", "-q", "origin", "main"]);

        let local = Repo::init();
        run_ok(
            local.path(),
            &["remote", "add", "origin", bare.path().to_str().unwrap()],
        );
        local.commit("b.md", "diverged local commit");
        configure_upstream_to_origin_main(local.path());

        let error = push(local.path()).unwrap_err();
        assert!(matches!(error, GitWriteError::Rejected(_)));
    }

    #[test]
    fn stage_all_stages_every_untracked_and_modified_file() {
        let repo = Repo::init();
        repo.commit("tracked.md", "v1");
        fs::write(repo.path().join("tracked.md"), "v2").unwrap();
        fs::write(repo.path().join("untracked.md"), "new").unwrap();

        let status = stage_all(repo.path()).unwrap();

        assert_eq!(status.staged, 2);
        assert_eq!(status.unstaged, 0);
        assert_eq!(status.untracked, 0);
    }

    #[test]
    fn stage_all_outside_a_repository_fails() {
        let dir = TempDir::new();
        assert!(matches!(
            stage_all(dir.path()),
            Err(GitError::CommandFailed { .. })
        ));
    }

    #[test]
    fn unstage_all_unstages_every_staged_file_without_discarding_changes() {
        let repo = Repo::init();
        repo.commit("tracked.md", "v1");
        fs::write(repo.path().join("tracked.md"), "v2").unwrap();
        run_ok(repo.path(), &["add", "tracked.md"]);

        let status = unstage_all(repo.path()).unwrap();

        assert_eq!(status.staged, 0);
        assert_eq!(status.unstaged, 1);
        assert_eq!(
            fs::read_to_string(repo.path().join("tracked.md")).unwrap(),
            "v2",
            "unstaging must keep the working-tree edit, not discard it"
        );
    }

    #[test]
    fn unstage_all_outside_a_repository_fails() {
        let dir = TempDir::new();
        assert!(matches!(
            unstage_all(dir.path()),
            Err(GitError::CommandFailed { .. })
        ));
    }

    #[test]
    fn commit_commits_every_staged_file_and_reports_the_resulting_status() {
        let repo = Repo::init();
        fs::write(repo.path().join("a.md"), "hello").unwrap();
        run_ok(repo.path(), &["add", "a.md"]);

        let status = commit(repo.path(), "first commit").unwrap();

        assert_eq!(status.staged, 0);
        assert_eq!(status.unstaged, 0);
        let log = run(repo.path(), &["log", "-1", "--format=%s"]).unwrap();
        assert_eq!(stdout_trimmed(&log), "first commit");
    }

    #[test]
    fn commit_with_nothing_staged_fails() {
        let repo = Repo::init();
        repo.commit("a.md", "hello");
        assert!(matches!(
            commit(repo.path(), "nothing to commit"),
            Err(GitError::CommandFailed { .. })
        ));
    }

    #[test]
    fn diff_of_a_clean_file_is_empty() {
        let repo = Repo::init();
        repo.commit("a.md", "hello\n");
        assert_eq!(diff(repo.path(), &repo.path().join("a.md")).unwrap(), "");
    }

    #[test]
    fn diff_of_a_modified_file_contains_a_hunk_header_and_both_sides() {
        let repo = Repo::init();
        repo.commit("a.md", "one\ntwo\nthree\n");
        fs::write(repo.path().join("a.md"), "one\nTWO\nthree\n").unwrap();

        let text = diff(repo.path(), &repo.path().join("a.md")).unwrap();

        assert!(text.contains("@@"), "no hunk header in: {text}");
        assert!(text.contains("-two"));
        assert!(text.contains("+TWO"));
    }

    #[test]
    fn diff_of_an_untracked_path_is_empty_not_an_error() {
        let repo = Repo::init();
        repo.commit("a.md", "hello\n");
        fs::write(repo.path().join("untracked.md"), "new\n").unwrap();

        assert_eq!(
            diff(repo.path(), &repo.path().join("untracked.md")).unwrap(),
            ""
        );
    }
}
