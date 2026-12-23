// SPDX-License-Identifier: GPL-3.0-or-later
//! Small, downscaled previews for image rows in the file nav (STORY-054): decoded off the UI
//! thread through the same `domain::images` pipeline the document preview uses
//! (`domain::images::decode_thumbnail`), but bounded to a small number of concurrent decodes so
//! a folder full of images can't spike CPU/memory or saturate the blocking thread pool. The
//! nav's own expand/collapse state is not consulted here: the bound below is what actually
//! keeps this cheap regardless of how many image rows are currently in the tree.

use crate::ui::images::{Loaded, PendingLoad};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// At most this many thumbnail decodes run at once. Plenty to keep a scrolled list filling in
/// quickly without flooding the blocking thread pool when a folder holds hundreds of images.
const MAX_CONCURRENT: usize = 4;

/// What a nav row shows for one image file's thumbnail.
#[derive(Debug, Clone)]
pub enum ThumbnailSlot {
    Loading,
    Ready(Loaded),
    Failed,
}

#[derive(Debug)]
struct Entry {
    /// The file's modification time when its decode began; a different time on the next sync
    /// means a reload rather than a reuse of a stale thumbnail.
    mtime: Option<SystemTime>,
    slot: ThumbnailSlot,
}

#[derive(Debug, Default)]
pub struct ThumbnailStore {
    entries: HashMap<PathBuf, Entry>,
    /// Image files waiting for a decode slot, oldest-requested first (bounded concurrency).
    queued: Vec<PathBuf>,
    in_flight: usize,
}

impl ThumbnailStore {
    /// Keeps entries for files still in `images` (dropping the rest), and queues anything new
    /// or changed, starting decodes up to [`MAX_CONCURRENT`] right away and leaving the rest
    /// queued. Returns the files whose decode should start now.
    pub fn sync(&mut self, images: &[PathBuf]) -> Vec<PendingLoad> {
        let wanted: std::collections::HashSet<&Path> =
            images.iter().map(PathBuf::as_path).collect();
        self.entries
            .retain(|path, _| wanted.contains(path.as_path()));
        self.queued.retain(|path| wanted.contains(path.as_path()));
        let mut to_start = Vec::new();
        for path in images {
            let current_mtime = mtime_of(path);
            let stale = self
                .entries
                .get(path)
                .is_some_and(|entry| entry.mtime != current_mtime);
            if !stale && (self.entries.contains_key(path) || self.queued.contains(path)) {
                continue;
            }
            if self.in_flight < MAX_CONCURRENT {
                self.in_flight += 1;
                self.entries.insert(
                    path.clone(),
                    Entry {
                        mtime: current_mtime,
                        slot: ThumbnailSlot::Loading,
                    },
                );
                to_start.push(PendingLoad {
                    path: path.clone(),
                    mtime: current_mtime,
                });
            } else {
                self.queued.push(path.clone());
            }
        }
        to_start
    }

    /// Records a finished decode (unless the file changed since it began) and starts the next
    /// queued thumbnail, if any, returning the file whose decode should start now.
    pub fn finish(
        &mut self,
        path: &Path,
        mtime: Option<SystemTime>,
        result: Result<Loaded, String>,
    ) -> Option<PendingLoad> {
        self.in_flight = self.in_flight.saturating_sub(1);
        if let Some(entry) = self.entries.get_mut(path)
            && entry.mtime == mtime
        {
            entry.slot = match result {
                Ok(loaded) => ThumbnailSlot::Ready(loaded),
                Err(_) => ThumbnailSlot::Failed,
            };
        }
        let next = self.queued.pop()?;
        self.in_flight += 1;
        let next_mtime = mtime_of(&next);
        self.entries.insert(
            next.clone(),
            Entry {
                mtime: next_mtime,
                slot: ThumbnailSlot::Loading,
            },
        );
        Some(PendingLoad {
            path: next,
            mtime: next_mtime,
        })
    }

    pub fn slot(&self, path: &Path) -> Option<&ThumbnailSlot> {
        self.entries.get(path).map(|entry| &entry.slot)
    }
}

fn mtime_of(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(dir: &Path, name: &str) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, b"stub").unwrap();
        path
    }

    #[test]
    fn starts_up_to_the_concurrency_cap_and_queues_the_rest() {
        let dir = crate::testutil::scratch_dir("thumbnails-cap");
        let files: Vec<PathBuf> = (0..MAX_CONCURRENT + 2)
            .map(|i| png(&dir, &format!("{i}.png")))
            .collect();
        let mut store = ThumbnailStore::default();
        let started = store.sync(&files);
        assert_eq!(started.len(), MAX_CONCURRENT);
        for pending in &started {
            assert!(matches!(
                store.slot(&pending.path),
                Some(ThumbnailSlot::Loading)
            ));
        }
        // The overflow files aren't tracked yet at all -- not even as `Loading`.
        for path in &files[MAX_CONCURRENT..] {
            assert!(store.slot(path).is_none());
        }
    }

    #[test]
    fn finishing_one_decode_starts_the_next_queued_file() {
        let dir = crate::testutil::scratch_dir("thumbnails-next");
        let files: Vec<PathBuf> = (0..MAX_CONCURRENT + 1)
            .map(|i| png(&dir, &format!("{i}.png")))
            .collect();
        let mut store = ThumbnailStore::default();
        let started = store.sync(&files);
        assert_eq!(started.len(), MAX_CONCURRENT);
        let overflow = files[MAX_CONCURRENT].clone();
        assert!(store.slot(&overflow).is_none());
        let first = &started[0];
        let next = store.finish(&first.path, first.mtime, Ok(sample_loaded()));
        assert_eq!(next.map(|pending| pending.path), Some(overflow.clone()));
        assert!(matches!(
            store.slot(&overflow),
            Some(ThumbnailSlot::Loading)
        ));
        assert!(matches!(
            store.slot(&first.path),
            Some(ThumbnailSlot::Ready(_))
        ));
    }

    #[test]
    fn a_file_no_longer_listed_is_dropped_on_the_next_sync() {
        let dir = crate::testutil::scratch_dir("thumbnails-drop");
        let a = png(&dir, "a.png");
        let mut store = ThumbnailStore::default();
        store.sync(std::slice::from_ref(&a));
        assert!(store.slot(&a).is_some());
        store.sync(&[]);
        assert!(store.slot(&a).is_none());
    }

    #[test]
    fn a_stale_result_for_a_changed_file_is_ignored() {
        let dir = crate::testutil::scratch_dir("thumbnails-stale");
        let a = png(&dir, "a.png");
        let mut store = ThumbnailStore::default();
        store.sync(std::slice::from_ref(&a));
        let next = store.finish(
            &a,
            Some(std::time::SystemTime::UNIX_EPOCH),
            Ok(sample_loaded()),
        );
        assert!(next.is_none());
        assert!(matches!(store.slot(&a), Some(ThumbnailSlot::Loading)));
    }

    fn sample_loaded() -> Loaded {
        Loaded::Raster(iced::widget::image::Handle::from_rgba(1, 1, vec![0; 4]))
    }
}
