// SPDX-License-Identifier: GPL-3.0-or-later
//! The detached-launch readiness handshake (issue #83 §5.1): the parent must not report success
//! merely because `spawn()` returned — it waits for the child to signal that it actually started
//! (or notices the child exited first, or gives up after a timeout).
//!
//! The signal is a marker file at a path the parent picks and passes to the child via an
//! environment variable (`READY_FILE_ENV`) — the plan's own cheapest cross-platform option given
//! no new dependency, over a pipe or socket.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The env var naming the marker file path, set on the child's environment by the launcher.
pub const READY_FILE_ENV: &str = "MARKDOWN_LEAFLET_READY_FILE";

/// How long the parent waits for the child to become ready before giving up.
pub const TIMEOUT: Duration = Duration::from_secs(5);

/// A path for this launch's marker file, unique enough that two launches racing in the same temp
/// directory never collide.
pub fn marker_path() -> PathBuf {
    std::env::temp_dir().join(format!(
        "markdown-leaflet-ready-{}-{:?}.marker",
        std::process::id(),
        Instant::now()
    ))
}

/// Called by the child once it's ready (issue #83 §5.4: right before the window's event loop
/// starts — see `app::run`). A no-op if this process wasn't launched as a detached child (the
/// env var is unset), so it's safe to call unconditionally.
pub fn signal_ready() {
    if let Ok(path) = std::env::var(READY_FILE_ENV) {
        let _ = std::fs::write(path, b"ready");
    }
}

/// What the parent saw while waiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Ready,
    ChildExited,
    TimedOut,
}

/// Pure decision step, polled in a loop by `wait_for_child` — kept separate from any real
/// process or filesystem so the handshake's logic is testable without spawning a child or
/// sleeping for the real timeout.
fn evaluate(
    marker_exists: bool,
    child_exited: bool,
    elapsed: Duration,
    timeout: Duration,
) -> Option<Outcome> {
    if marker_exists {
        Some(Outcome::Ready)
    } else if child_exited {
        Some(Outcome::ChildExited)
    } else if elapsed >= timeout {
        Some(Outcome::TimedOut)
    } else {
        None
    }
}

const POLL_INTERVAL: Duration = Duration::from_millis(25);

/// Waits for `child` to signal readiness at `marker`, polling until one of `Outcome`'s terminal
/// states is reached. The marker file is removed on a `Ready` outcome.
pub fn wait_for_child(
    child: &mut std::process::Child,
    marker: &Path,
    timeout: Duration,
) -> Outcome {
    let start = Instant::now();
    loop {
        let marker_exists = marker.exists();
        let child_exited = matches!(child.try_wait(), Ok(Some(_)));
        if let Some(outcome) = evaluate(marker_exists, child_exited, start.elapsed(), timeout) {
            if outcome == Outcome::Ready {
                let _ = std::fs::remove_file(marker);
            }
            return outcome;
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_wins_even_if_the_child_also_exited() {
        assert_eq!(
            evaluate(true, true, Duration::ZERO, TIMEOUT),
            Some(Outcome::Ready)
        );
    }

    #[test]
    fn a_child_exit_before_readiness_is_reported() {
        assert_eq!(
            evaluate(false, true, Duration::ZERO, TIMEOUT),
            Some(Outcome::ChildExited)
        );
    }

    #[test]
    fn neither_signal_yet_and_under_the_timeout_keeps_waiting() {
        assert_eq!(
            evaluate(false, false, Duration::from_secs(1), TIMEOUT),
            None
        );
    }

    #[test]
    fn no_signal_past_the_timeout_gives_up() {
        assert_eq!(
            evaluate(false, false, TIMEOUT, TIMEOUT),
            Some(Outcome::TimedOut)
        );
    }

    #[test]
    fn signal_ready_is_a_no_op_without_the_env_var() {
        // The common case: this process wasn't spawned by our own launcher, so the env var is
        // simply unset. Must not panic.
        signal_ready();
    }
}
