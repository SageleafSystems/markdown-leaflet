// SPDX-License-Identifier: GPL-3.0-or-later
//! Git GUI clients offered by the footer menu's "Open in Git Client..." action (TASK-014.08).

/// A common Git GUI client to offer as a choice in settings.
#[allow(dead_code)] // not wired into any UI yet (TASK-014.09)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitClientOption {
    pub name: &'static str,
    pub command: &'static str,
}

impl std::fmt::Display for GitClientOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

/// The only commands the app will run for "Open in Git Client...". They are fixed here, never
/// read from configuration, so `config.toml` cannot make the app run an arbitrary program — same
/// convention and same reason as `domain::editors::EDITORS`.
#[allow(dead_code)] // not wired into any UI yet (TASK-014.09)
pub const GIT_CLIENTS: &[GitClientOption] = &[
    GitClientOption {
        name: "GitHub Desktop",
        command: "github",
    },
    GitClientOption {
        name: "GitKraken",
        command: "gitkraken",
    },
    GitClientOption {
        name: "Sourcetree",
        command: "stree",
    },
    GitClientOption {
        name: "Fork",
        command: "fork",
    },
    GitClientOption {
        name: "Sublime Merge",
        command: "smerge",
    },
    GitClientOption {
        name: "gitg",
        command: "gitg",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_client_names_and_commands_are_unique() {
        for (i, a) in GIT_CLIENTS.iter().enumerate() {
            for b in &GIT_CLIENTS[i + 1..] {
                assert_ne!(a.name, b.name);
                assert_ne!(a.command, b.command);
            }
        }
    }
}
