// SPDX-License-Identifier: GPL-3.0-or-later
//! Canned [`GitWorkspaceStatus`] values for visually exercising the footer and its menu across
//! every state (clean, ahead/behind, staged/unstaged, detached, …) without hand-building a real
//! repository for each one. Selected only via the hidden `--__ml-mock-git-status=<name>` flag
//! (`domain::cli`) — a dev tool, never a user-facing config option, so it carries no
//! `#[allow(dead_code)]`-style "not read yet" caveat: it's read by `State::refresh_git_status`
//! whenever the flag is set, in every build.
//!
//! `changed_files` is always empty here: these presets drive the footer/menu, not the Changed
//! Files dialog, so its list is left for a real repository.

use super::git::{GitHead, GitWorkspaceStatus};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitStatusPreset {
    Clean,
    Ahead,
    Behind,
    Diverged,
    NoUpstream,
    Staged,
    Unstaged,
    Mixed,
    Untracked,
    Conflicted,
    Detached,
    Unborn,
}

impl GitStatusPreset {
    pub const ALL: &'static [(&'static str, Self)] = &[
        ("clean", Self::Clean),
        ("ahead", Self::Ahead),
        ("behind", Self::Behind),
        ("diverged", Self::Diverged),
        ("no-upstream", Self::NoUpstream),
        ("staged", Self::Staged),
        ("unstaged", Self::Unstaged),
        ("mixed", Self::Mixed),
        ("untracked", Self::Untracked),
        ("conflicted", Self::Conflicted),
        ("detached", Self::Detached),
        ("unborn", Self::Unborn),
    ];

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(preset_name, _)| *preset_name == name)
            .map(|(_, preset)| *preset)
    }

    pub fn names() -> String {
        Self::ALL
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// A status for this preset, rooted at `root` (the open workspace), so menu actions that
    /// need a real path (Open in Terminal, Open in Git Client...) have somewhere to point at.
    pub fn status(self, root: &Path) -> GitWorkspaceStatus {
        let clean = GitWorkspaceStatus {
            repo_root: root.to_path_buf(),
            workspace_path: root.to_path_buf(),
            workspace_prefix: String::new(),
            branch: GitHead::Branch("main".into()),
            upstream: Some("origin/main".into()),
            ahead: Some(0),
            behind: Some(0),
            staged: 0,
            unstaged: 0,
            untracked: 0,
            conflicted: 0,
            changed_files: Vec::new(),
        };
        match self {
            Self::Clean => clean,
            Self::Ahead => GitWorkspaceStatus {
                ahead: Some(2),
                ..clean
            },
            Self::Behind => GitWorkspaceStatus {
                behind: Some(3),
                ..clean
            },
            Self::Diverged => GitWorkspaceStatus {
                ahead: Some(2),
                behind: Some(1),
                ..clean
            },
            Self::NoUpstream => GitWorkspaceStatus {
                upstream: None,
                ahead: None,
                behind: None,
                ..clean
            },
            Self::Staged => GitWorkspaceStatus { staged: 3, ..clean },
            Self::Unstaged => GitWorkspaceStatus {
                unstaged: 2,
                ..clean
            },
            Self::Mixed => GitWorkspaceStatus {
                ahead: Some(2),
                behind: Some(1),
                staged: 1,
                unstaged: 2,
                untracked: 2,
                ..clean
            },
            Self::Untracked => GitWorkspaceStatus {
                untracked: 4,
                ..clean
            },
            Self::Conflicted => GitWorkspaceStatus {
                conflicted: 2,
                unstaged: 1,
                ..clean
            },
            Self::Detached => GitWorkspaceStatus {
                branch: GitHead::Detached("a1b2c3d".into()),
                upstream: None,
                ahead: None,
                behind: None,
                ..clean
            },
            Self::Unborn => GitWorkspaceStatus {
                branch: GitHead::Unborn("main".into()),
                upstream: None,
                ahead: None,
                behind: None,
                ..clean
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_round_trips_through_its_name() {
        for (name, preset) in GitStatusPreset::ALL {
            assert_eq!(GitStatusPreset::from_name(name), Some(*preset));
        }
    }

    #[test]
    fn an_unknown_name_is_rejected() {
        assert_eq!(GitStatusPreset::from_name("not-a-preset"), None);
    }

    #[test]
    fn diverged_has_both_ahead_and_behind() {
        let status = GitStatusPreset::Diverged.status(Path::new("/a"));
        assert_eq!(status.ahead, Some(2));
        assert_eq!(status.behind, Some(1));
    }

    #[test]
    fn no_upstream_has_no_upstream_name_or_divergence() {
        let status = GitStatusPreset::NoUpstream.status(Path::new("/a"));
        assert!(status.upstream.is_none());
        assert!(status.ahead.is_none());
        assert!(status.behind.is_none());
    }
}
