// SPDX-License-Identifier: GPL-3.0-or-later
//! Daily log rotation (via `tracing_appender`) and age-based retention pruning.
//!
//! `tracing_appender`'s `RollingFileAppender` rotates on a schedule (daily, here) but its
//! `max_log_files` only drops the oldest file *past a count*, not by age — issue #83 §4.1 asks
//! for both a day-based rotation and a 7-day retention window, so `prune` below sweeps the
//! directory on `logging::init` as a second, age-based backstop. Size-based rotation (the
//! issue's "or when a file reaches 10 MB") is deferred to the follow-up issue filed for
//! Milestones 3/4 — `tracing_appender` has no size-rotation backend, and a custom one is its own
//! unit of work; see the PR description.

use std::path::Path;
use std::time::{Duration, SystemTime};

/// Rotated log files older than this are deleted on startup.
pub const RETENTION: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Also kept as a count-based backstop on the appender itself (roughly 7 days at one rotation a
/// day), independent of `prune`'s age check.
pub const RETAINED_FILES: usize = 7;

/// A daily-rotating, retention-capped file appender over `dir`.
pub fn appender(
    dir: &Path,
) -> Result<tracing_appender::rolling::RollingFileAppender, tracing_appender::rolling::InitError> {
    tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("markdown-leaflet")
        .filename_suffix("log")
        .max_log_files(RETAINED_FILES)
        .build(dir)
}

/// True when a file last modified at `modified` is older than `retention`, as of `now`. Pure so
/// the retention policy is testable without real files, sleeps, or backdated mtimes.
pub fn is_expired(modified: SystemTime, now: SystemTime, retention: Duration) -> bool {
    now.duration_since(modified)
        .is_ok_and(|age| age > retention)
}

/// Deletes rotated log files in `dir` (non-recursive) older than `retention`. Best-effort: a
/// file that can't be read or removed (locked, permissions) is skipped, never reported as a
/// fatal error — pruning old logs must never stop the application from starting (issue #83 §4.1,
/// §3.1 "logging failures do not crash or freeze the application").
pub fn prune(dir: &Path, now: SystemTime, retention: Duration) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let Ok(modified) = meta.modified() else {
            continue;
        };
        if is_expired(modified, now, retention) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_file_is_not_expired() {
        let now = SystemTime::now();
        assert!(!is_expired(now, now, RETENTION));
    }

    #[test]
    fn a_file_just_under_the_window_is_not_expired() {
        let now = SystemTime::now();
        let modified = now - (RETENTION - Duration::from_secs(1));
        assert!(!is_expired(modified, now, RETENTION));
    }

    #[test]
    fn a_file_past_the_window_is_expired() {
        let now = SystemTime::now();
        let modified = now - (RETENTION + Duration::from_secs(1));
        assert!(is_expired(modified, now, RETENTION));
    }

    #[test]
    fn prune_deletes_only_expired_files_in_the_directory() {
        let dir = std::env::temp_dir().join(format!(
            "mdp-rotation-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let fresh = dir.join("markdown-leaflet.2026-11-25.log");
        let stale = dir.join("markdown-leaflet.2026-11-01.log");
        std::fs::write(&fresh, "fresh").unwrap();
        std::fs::write(&stale, "stale").unwrap();

        let now = SystemTime::now();
        let old = now - (RETENTION + Duration::from_secs(60));
        // `File::set_modified` (stable, no new dependency) backdates the mtime directly,
        // cross-platform, so the test needs no real sleep and no external `touch`.
        std::fs::File::options()
            .write(true)
            .open(&stale)
            .unwrap()
            .set_modified(old)
            .unwrap();

        prune(&dir, now, RETENTION);

        assert!(fresh.exists(), "fresh file should survive pruning");
        assert!(!stale.exists(), "stale file should be pruned");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
