// SPDX-License-Identifier: GPL-3.0-or-later
//! Hands links and files to the operating system or another program.

use std::path::Path;

pub trait Opener {
    /// Opens a link in the default handler.
    fn open_link(&self, uri: &str) -> std::io::Result<()>;
    /// Opens a file with the program launched by `command`.
    fn open_with(&self, path: &Path, command: &str) -> std::io::Result<()>;
    /// Shows `path` in the system file manager, selected where the platform can.
    fn reveal(&self, path: &Path) -> std::io::Result<()>;
    /// Moves `path` to the system Trash, where it can be restored.
    fn trash(&self, path: &Path) -> std::io::Result<()>;
    /// Starts another instance of this app on `path`.
    fn open_new_window(&self, path: &Path) -> std::io::Result<()>;
    /// Opens a terminal with `dir` as its working directory (issue #77's "Open in Terminal").
    fn open_in_terminal(&self, dir: &Path) -> std::io::Result<()>;
    /// Launches `command` (one of `domain::git_clients::GIT_CLIENTS`) with `dir` as its working
    /// directory (TASK-014.08's "Open in Git Client...").
    #[allow(dead_code)] // not wired into any UI yet (TASK-014.09)
    fn open_in_git_client(&self, dir: &Path, command: &str) -> std::io::Result<()>;
}

/// Delegates to the `open` crate.
pub struct SystemOpener;

impl Opener for SystemOpener {
    fn open_link(&self, uri: &str) -> std::io::Result<()> {
        open::that(uri)
    }

    fn open_with(&self, path: &Path, command: &str) -> std::io::Result<()> {
        open::with(path, command)
    }

    fn reveal(&self, path: &Path) -> std::io::Result<()> {
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open")
                .arg("-R")
                .arg(path)
                .spawn()
                .map(drop)
        }
        #[cfg(target_os = "windows")]
        {
            let mut select = std::ffi::OsString::from("/select,");
            select.push(path);
            std::process::Command::new("explorer")
                .arg(select)
                .spawn()
                .map(drop)
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            // No portable "select this file": show its folder (or the folder itself).
            let target = if path.is_dir() {
                Some(path)
            } else {
                path.parent()
            };
            open::that(target.unwrap_or(path))
        }
    }

    fn trash(&self, path: &Path) -> std::io::Result<()> {
        trash::delete(path).map_err(std::io::Error::other)
    }

    fn open_new_window(&self, path: &Path) -> std::io::Result<()> {
        // `--foreground` here, not the bare path: the running app spawning another instance of
        // itself is already the "new window" the user asked for, so that instance must run
        // directly rather than spawn (and wait on the readiness handshake for) yet another
        // detached child underneath it — the installed binary's detached-by-default (issue #83
        // §5.1) would otherwise double the process count for no reason.
        std::process::Command::new(std::env::current_exe()?)
            .arg("--foreground")
            .arg("--")
            .arg(path)
            .spawn()
            .map(drop)
    }

    fn open_in_terminal(&self, dir: &Path) -> std::io::Result<()> {
        #[cfg(target_os = "macos")]
        {
            // `dir` is a distinct argv entry throughout, never interpolated into a shell string,
            // so an unusual path (spaces, quotes, `;`) can't be read as a second command.
            std::process::Command::new("open")
                .arg("-a")
                .arg("Terminal")
                .arg(dir)
                .spawn()
                .map(drop)
        }
        #[cfg(target_os = "windows")]
        {
            // `cmd.exe` is a console app with no console of its own here (this is a GUI app), so
            // spawning it directly already opens a new visible window — no need to go through
            // `start` or build a `cd`-then-run command string. `current_dir` sets its starting
            // directory without ever touching a shell string.
            std::process::Command::new("cmd")
                .arg("/K")
                .current_dir(dir)
                .spawn()
                .map(drop)
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            linux_open_in_terminal(dir)
        }
    }

    fn open_in_git_client(&self, dir: &Path, command: &str) -> std::io::Result<()> {
        // `command` is always one of the fixed `GIT_CLIENTS` entries (never a config string run
        // verbatim); `dir` is its own argv entry, never interpolated into a shell string.
        std::process::Command::new(command)
            .arg(dir)
            .spawn()
            .map(drop)
    }
}

/// Tries a short list of common terminal emulators in order, each with `dir` as its working
/// directory passed as its own argv entry (never interpolated into a shell string). There is no
/// portable "the user's terminal" on Linux, so this is a best-effort fallback chain, same shape
/// as `reveal`'s "no portable select" fallback above; it errors only once every one of them fails
/// to spawn (not found, or refused).
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn linux_open_in_terminal(dir: &Path) -> std::io::Result<()> {
    let attempts: [(&str, &[&str]); 4] = [
        ("x-terminal-emulator", &[]),
        ("gnome-terminal", &[]),
        ("konsole", &["--workdir"]),
        ("xterm", &[]),
    ];
    let mut last_error = None;
    for (program, workdir_flag) in attempts {
        let mut command = std::process::Command::new(program);
        command.current_dir(dir);
        if let [flag] = workdir_flag {
            command.arg(flag).arg(dir);
        }
        match command.spawn() {
            Ok(mut child) => {
                // Don't wait for the terminal to close; just confirm it actually started.
                return match child.try_wait() {
                    Ok(Some(status)) if !status.success() => {
                        last_error = Some(std::io::Error::other(format!("{program}: {status}")));
                        continue;
                    }
                    _ => Ok(()),
                };
            }
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| std::io::Error::other("no terminal emulator found")))
}

#[cfg(test)]
mod tests {
    #[test]
    fn open_in_terminal_never_builds_a_shell_command_string() {
        // `dir` must only ever reach a process as its own argv entry or as `current_dir`, never
        // interpolated into a string handed to a shell (`sh -c "cd {dir} && ..."`), which would
        // let an unusual path (spaces, `;`, `&&`) be read as a second command. This also covers
        // open_in_git_client, which passes `dir` the same way.
        let source = include_str!("opener.rs");
        let production = source.split("#[cfg(test)]").next().unwrap();
        for forbidden in ["\"sh\"", "\"-c\"", "format!(\"cd "] {
            assert!(
                !production.contains(forbidden),
                "opener.rs must not contain {forbidden}"
            );
        }
    }

    #[test]
    fn the_system_opener_never_deletes_files_itself() {
        // Delete goes to the Trash so it can be undone. Guard the production code (the part
        // above the test module) against a direct, permanent delete creeping in.
        let source = include_str!("opener.rs");
        let production = source.split("#[cfg(test)]").next().unwrap();
        for forbidden in [["remove", "_dir_all"], ["remove", "_file"]] {
            let call = forbidden.concat();
            assert!(
                !production.contains(&call),
                "opener.rs must not call {call}"
            );
        }
    }
}
