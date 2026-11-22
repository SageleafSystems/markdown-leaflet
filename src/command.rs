// SPDX-License-Identifier: GPL-3.0-or-later
//! Runs the non-window command-line invocations, and the PATH install shared with the menu.

use crate::config::Config;
use crate::domain::cli::{self, Invocation, Launch};
use crate::platform::path_install;
use std::path::{Path, PathBuf};

/// Where the PATH link and desktop entry go, and the binary they point at.
fn home_and_exe() -> Result<(PathBuf, PathBuf), String> {
    let home = dirs::home_dir().ok_or("cannot find the home folder")?;
    let exe =
        std::env::current_exe().map_err(|error| format!("cannot find this program: {error}"))?;
    Ok((home, exe))
}

/// True when this binary is already linked on the PATH.
pub fn cli_installed() -> bool {
    home_and_exe().is_ok_and(|(home, exe)| path_install::is_installed(&home, &exe))
}

/// A short headline and detail lines, for a toast or the terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub title: &'static str,
    pub detail: String,
}

/// `path` with the home folder shown as `~`.
fn tilde(path: &Path, home: &Path) -> String {
    path.strip_prefix(home).map_or_else(
        |_| path.display().to_string(),
        |rest| format!("~/{}", rest.display()),
    )
}

/// Adds the running binary to the PATH.
pub fn install_cli() -> Result<Report, String> {
    let (home, exe) = home_and_exe()?;
    let done = path_install::install(&home, &exe)
        .map_err(|error| format!("Add to PATH failed: {error}"))?;
    let bin = path_install::bin_dir(&home);
    let mut detail = tilde(&done.link, &home);
    if !path_install::dir_in_path(&bin, std::env::var_os("PATH").as_deref()) {
        detail.push_str(&format!(
            "\nAdd {} to your PATH to run it by name.",
            tilde(&bin, &home)
        ));
    }
    Ok(Report {
        title: "Added to PATH",
        detail,
    })
}

pub fn uninstall_cli() -> Result<Report, String> {
    let (home, _) = home_and_exe()?;
    let removed = path_install::uninstall(&home)
        .map_err(|error| format!("Remove from PATH failed: {error}"))?;
    Ok(if removed.is_empty() {
        Report {
            title: "Not on PATH",
            detail: "Nothing to remove.".into(),
        }
    } else {
        let lines: Vec<_> = removed.iter().map(|path| tilde(path, &home)).collect();
        Report {
            title: "Removed from PATH",
            detail: lines.join("\n"),
        }
    })
}

/// Starts the window in its own session with no terminal attached, so the shell is free and
/// closing the terminal does not close the window.
fn spawn_detached(launch: &Launch) -> Result<Report, String> {
    let exe =
        std::env::current_exe().map_err(|error| format!("cannot find this program: {error}"))?;
    let mut command = std::process::Command::new(exe);
    command
        .args(launch.to_args())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0000_0008); // DETACHED_PROCESS
    command
        .spawn()
        .map(|child| Report {
            title: "",
            detail: format!("Started markdown-leaflet ({})", child.id()),
        })
        .map_err(|error| format!("could not start a new window: {error}"))
}

/// Runs an invocation that does not open the window and returns the process exit code.
pub fn execute(invocation: &Invocation) -> i32 {
    let report = |result: Result<Report, String>| match result {
        Ok(Report { title, detail }) => {
            if !title.is_empty() {
                println!("{title}");
            }
            println!("{detail}");
            0
        }
        Err(text) => {
            eprintln!("{text}");
            1
        }
    };
    match invocation {
        Invocation::Run(_) => 0,
        Invocation::NewWindow(launch) => report(spawn_detached(launch)),
        Invocation::ConfigPath => report(
            Config::path()
                .map(|path| Report {
                    title: "",
                    detail: path.display().to_string(),
                })
                .map_err(|error| error.to_string()),
        ),
        Invocation::Help => {
            println!("{}", cli::help_text());
            0
        }
        Invocation::Version => {
            println!("{}", cli::version_text());
            0
        }
        Invocation::InstallCli => report(install_cli()),
        Invocation::UninstallCli => report(uninstall_cli()),
        Invocation::Invalid(reason) => {
            eprintln!("{reason}\n\n{}", cli::help_text());
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_under_home_are_shown_with_a_tilde() {
        let home = Path::new("/home/u");
        assert_eq!(
            tilde(Path::new("/home/u/.local/bin/x"), home),
            "~/.local/bin/x"
        );
        assert_eq!(tilde(Path::new("/opt/x"), home), "/opt/x");
    }
}
