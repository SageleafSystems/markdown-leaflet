// SPDX-License-Identifier: GPL-3.0-or-later
//! Spawns the detached window process (issue #83 §5.1/§5.3) and waits for its readiness signal
//! before reporting success — replaces the old `command::spawn_detached`, which reported
//! success as soon as `spawn()` returned.

use super::detached_child_args;
use super::readiness::{self, Outcome};
use crate::domain::cli::Launch;
use crate::logging::LogOptions;

/// A short headline and detail lines, for a toast or the terminal. Mirrors `command::Report`
/// (kept separate: `process` doesn't depend on `command`, `command` depends on `process`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub title: &'static str,
    pub detail: String,
}

/// Starts the window in its own session with no terminal attached, so the shell is free and
/// closing the terminal does not close the window. Blocks for up to `readiness::TIMEOUT` for the
/// child to confirm it actually started — a spawned-but-crashed child is reported as a failure,
/// not a success (issue #83 §5.1).
pub fn spawn_detached(launch: &Launch, log: &LogOptions) -> Result<Report, String> {
    let exe =
        std::env::current_exe().map_err(|error| format!("cannot find this program: {error}"))?;
    let marker = readiness::marker_path();
    let mut command = std::process::Command::new(exe);
    command
        .args(detached_child_args(launch, log))
        .env(readiness::READY_FILE_ENV, &marker)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0000_0008); // DETACHED_PROCESS

    let mut child = command
        .spawn()
        .map_err(|error| format!("could not start a new window: {error}"))?;
    let pid = child.id();

    match readiness::wait_for_child(&mut child, &marker, readiness::TIMEOUT) {
        Outcome::Ready => Ok(Report {
            title: "",
            detail: format!("Started markdown-leaflet ({pid})"),
        }),
        Outcome::ChildExited => {
            let status = child
                .try_wait()
                .ok()
                .flatten()
                .map_or_else(|| "unknown exit status".to_string(), |s| s.to_string());
            Err(format!(
                "markdown-leaflet failed to start: the new process exited immediately ({status})"
            ))
        }
        Outcome::TimedOut => Err(format!(
            "markdown-leaflet failed to start: no response from the new process ({pid}) within {:?}",
            readiness::TIMEOUT
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_detached_launch_relaunches_in_foreground_with_the_hidden_marker() {
        // Guards the one invariant that matters for issue #83 §5.3 ("must not recursively spawn
        // another detached child"): whatever `spawn_detached` passes the child always parses
        // back to a foreground `Run`, never another `Detach`. The parsing itself is covered by
        // `domain::cli`'s own tests; this just checks the argv shape launcher relies on.
        let launch = Launch {
            path: Some("a.md".into()),
            theme: None,
            mock_git_status: None,
        };
        let args = detached_child_args(&launch, &LogOptions::default());
        assert_eq!(
            args.first(),
            Some(&std::ffi::OsString::from("--__ml-child"))
        );
    }
}
