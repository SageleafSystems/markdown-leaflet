// SPDX-License-Identifier: GPL-3.0-or-later
//! Log rotation — daily, or sooner once a file reaches [`MAX_FILE_BYTES`] (issue #83 §4.1,
//! Milestone 4) — and age-based retention pruning.
//!
//! `tracing_appender`'s `RollingFileAppender` only rotates on a fixed schedule (no size
//! trigger), so [`SizeRotatingWriter`] below owns the file itself instead of wrapping it.
//! `prune` sweeps the directory on `logging::init` as an age-based backstop, independent of
//! either rotation cause.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Rotated log files older than this are deleted on startup.
pub const RETENTION: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// A file at or past this size rotates to a new one on the next write, even within the same
/// day.
pub const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;

/// A `Write` implementation that rotates `markdown-leaflet.<date>[-<sequence>].log` under `dir`
/// on a calendar-day change or once the open file would exceed `max_bytes`. `sequence` resets to
/// 0 on a new day and only climbs within a day via size rotation, so the plain `<date>.log` name
/// (no suffix) is always the day's first file.
pub struct SizeRotatingWriter {
    dir: PathBuf,
    max_bytes: u64,
    date: String,
    sequence: u32,
    current: Option<(File, u64)>,
}

impl SizeRotatingWriter {
    pub fn new(dir: PathBuf, max_bytes: u64) -> Self {
        Self {
            dir,
            max_bytes,
            date: String::new(),
            sequence: 0,
            current: None,
        }
    }

    fn path_for(&self, date: &str, sequence: u32) -> PathBuf {
        let name = if sequence == 0 {
            format!("markdown-leaflet.{date}.log")
        } else {
            format!("markdown-leaflet.{date}-{sequence}.log")
        };
        self.dir.join(name)
    }

    /// Opens (or resumes) the file for `self.date`/`self.sequence`, seeding the tracked size
    /// from its current length so an existing, still-under-budget file is appended to rather
    /// than silently truncated.
    fn open_current(&mut self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let path = self.path_for(&self.date, self.sequence);
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let size = file.metadata()?.len();
        self.current = Some((file, size));
        Ok(())
    }

    /// Rotates to the file for `today`, by day change (`sequence` resets to 0) or, if `today`
    /// is unchanged, by size (`sequence` climbs by one).
    fn rotate(&mut self, today: String) -> std::io::Result<()> {
        if today == self.date {
            self.sequence += 1;
        } else {
            self.date = today;
            self.sequence = 0;
        }
        self.current = None;
        self.open_current()
    }
}

impl SizeRotatingWriter {
    /// `write`'s actual logic, taking today's date as a parameter — pure with respect to the
    /// clock, so a test can drive a day change without waiting for or faking real time (same
    /// seam `is_expired` uses for `now`).
    fn write_dated(&mut self, buf: &[u8], today: String) -> std::io::Result<usize> {
        match &self.current {
            None => self.rotate(today)?,
            Some(_) if today != self.date => self.rotate(today)?,
            Some((_, size)) if size + buf.len() as u64 > self.max_bytes => self.rotate(today)?,
            Some(_) => {}
        }
        let Some((file, size)) = self.current.as_mut() else {
            // `rotate`/`open_current` just ran above and either opened a file or returned
            // early with its error, so this is unreachable in practice; treated as an error
            // value rather than a panic per this codebase's "logging failures never crash the
            // app" rule.
            return Err(std::io::Error::other("no open log file after rotation"));
        };
        let written = file.write(buf)?;
        *size += written as u64;
        Ok(written)
    }
}

impl Write for SizeRotatingWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        self.write_dated(buf, today)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match &mut self.current {
            Some((file, _)) => file.flush(),
            None => Ok(()),
        }
    }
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

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "mdp-size-rotation-test-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn writes_under_budget_stay_in_one_file() {
        let dir = scratch_dir("under-budget");
        let mut writer = SizeRotatingWriter::new(dir.clone(), 1024);
        writer.write_all(b"small").unwrap();
        writer.write_all(b"still small").unwrap();
        let entries: Vec<_> = std::fs::read_dir(&dir).unwrap().collect();
        assert_eq!(entries.len(), 1, "expected exactly one log file");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_write_that_would_exceed_the_budget_rotates_to_a_new_file() {
        let dir = scratch_dir("over-budget");
        let mut writer = SizeRotatingWriter::new(dir.clone(), 10);
        writer.write_all(b"12345").unwrap(); // fills the first file to 5/10 bytes
        writer.write_all(b"678901").unwrap(); // 5 + 6 > 10: rotates before writing
        let mut names: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(
            names.iter().any(|name| name.contains("-1.log")),
            "{names:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_day_change_rotates_even_under_budget_and_resets_the_sequence() {
        let dir = scratch_dir("day-change");
        let mut writer = SizeRotatingWriter::new(dir.clone(), 1024);
        writer
            .write_dated(b"day one", "2026-01-01".to_string())
            .unwrap();
        writer.sequence = 3; // simulate a prior size rotation within "2026-01-01"
        writer
            .write_dated(b"day two", "2026-01-02".to_string())
            .unwrap();
        assert_eq!(writer.date, "2026-01-02");
        assert_eq!(
            writer.sequence, 0,
            "a new day resets the sequence, not just bumps it"
        );
        let mut names: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(
            names,
            vec![
                "markdown-leaflet.2026-01-01.log",
                "markdown-leaflet.2026-01-02.log",
            ]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resuming_an_existing_file_under_budget_appends_rather_than_truncates() {
        let dir = scratch_dir("resume");
        {
            let mut writer = SizeRotatingWriter::new(dir.clone(), 1024);
            writer.write_all(b"first run").unwrap();
        }
        let mut writer = SizeRotatingWriter::new(dir.clone(), 1024);
        writer.write_all(b"second run").unwrap();
        let entries: Vec<_> = std::fs::read_dir(&dir).unwrap().collect();
        assert_eq!(
            entries.len(),
            1,
            "a fresh writer should resume today's file"
        );
        let contents = std::fs::read_to_string(entries[0].as_ref().unwrap().path()).unwrap();
        assert_eq!(contents, "first runsecond run");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
