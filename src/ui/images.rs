// SPDX-License-Identifier: GPL-3.0-or-later
//! The images of the open document: which URL names which local file or remote address, and the
//! load state of each. The preview reads it with [`ImageStore::slot`]; `app::update::images`
//! fills it.

use crate::domain::images;
use iced::widget::{image, markdown, svg};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Which image a right-click or a reload action names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageTarget {
    Local(PathBuf),
    Remote(String),
}

/// A right-click on a drawn image: which image, for the menu the surrounding area opens.
#[derive(Debug, Clone)]
pub struct ImageMenu {
    pub target: ImageTarget,
}

/// The "Load images" button on a `Blocked` remote image was pressed.
#[derive(Debug, Clone, Copy)]
pub struct LoadRemoteImages;

/// A decoded image, ready to draw.
#[derive(Debug, Clone)]
pub enum Loaded {
    Raster(image::Handle),
    Svg(svg::Handle),
}

/// The image a nav selection previews (STORY-054): decoded off the UI thread through the same
/// `domain::images::decode` pipeline an open document's embedded images use, but tracked here
/// on its own since it isn't part of any document — a nav row names a file, not a `Document`.
#[derive(Debug, Clone)]
pub struct ImagePreview {
    pub path: PathBuf,
    pub state: ImagePreviewState,
}

#[derive(Debug, Clone)]
pub enum ImagePreviewState {
    Loading,
    Ready(Loaded),
    Failed(String),
}

/// What the preview shows for one image.
#[derive(Debug, Clone)]
pub enum Slot {
    /// A remote image neither the global setting nor this document's session opt-in allows to
    /// load yet (issue #30).
    Blocked,
    Loading,
    Ready(Loaded),
    Failed(String),
}

#[derive(Debug)]
struct Entry {
    /// The file's modification time when its load began; a different time means a reload.
    mtime: Option<SystemTime>,
    slot: Slot,
}

/// A file whose load must start, with the modification time it was planned under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingLoad {
    pub path: PathBuf,
    pub mtime: Option<SystemTime>,
}

#[derive(Debug, Default)]
pub struct ImageStore {
    /// Each document URL that names a local image, and the file it resolves to.
    urls: HashMap<String, PathBuf>,
    entries: HashMap<PathBuf, Entry>,
    /// Each document URL that names a remote (`http`/`https`) image, and its load state.
    remote: HashMap<String, Slot>,
    /// The document this session's "load images" opt-in applies to, if any (issue #30). Reset
    /// whenever `plan` is called for a different document, so the opt-in doesn't follow the
    /// user to an unrelated document.
    remote_allowed_for: Option<PathBuf>,
}

impl ImageStore {
    /// Resolves every image of `items` against the document at `doc_path` inside `root`, keeps
    /// the entries that are still current, and returns the local files and remote URLs that
    /// need loading. Entries no longer referenced are dropped. Remote images start `Blocked`
    /// unless `allow_remote` (the global setting) or this document's session opt-in already
    /// allows them; the latter resets whenever `doc_path` changes.
    pub fn plan(
        &mut self,
        items: &[markdown::Item],
        doc_path: &Path,
        root: &Path,
        allow_remote: bool,
    ) -> (Vec<PendingLoad>, Vec<String>) {
        if self.remote_allowed_for.as_deref() != Some(doc_path) {
            // A different document: the session opt-in doesn't carry over, and neither does any
            // in-flight or finished state for a URL this new document happens to share with the
            // last one — it must restart `Blocked` unless the new document is itself allowed.
            self.remote_allowed_for = None;
            self.remote.clear();
        }
        let doc_dir = doc_path.parent().unwrap_or(root);
        let mut remote_urls = Vec::new();
        self.urls = images::image_urls(items)
            .into_iter()
            .filter_map(|url| {
                if let Some(path) = images::resolve(url, doc_dir, root) {
                    return Some((url.to_string(), path));
                }
                if images::remote_url(url).is_some() {
                    remote_urls.push(url.to_string());
                }
                None
            })
            .collect();
        let allowed = allow_remote || self.remote_allowed_for.is_some();
        let mut remote = HashMap::new();
        let mut remote_pending = Vec::new();
        for url in remote_urls {
            let slot = match self.remote.remove(&url) {
                Some(slot @ (Slot::Loading | Slot::Ready(_) | Slot::Failed(_))) => slot,
                _ if allowed => {
                    remote_pending.push(url.clone());
                    Slot::Loading
                }
                _ => Slot::Blocked,
            };
            remote.insert(url, slot);
        }
        self.remote = remote;

        let mut kept = HashMap::new();
        let mut pending = Vec::new();
        for path in self.urls.values() {
            if kept.contains_key(path) {
                continue;
            }
            let mtime = std::fs::metadata(path)
                .and_then(|meta| meta.modified())
                .ok();
            let entry = match self.entries.remove(path) {
                Some(entry) if entry.mtime == mtime => entry,
                _ => {
                    pending.push(PendingLoad {
                        path: path.clone(),
                        mtime,
                    });
                    Entry {
                        mtime,
                        slot: Slot::Loading,
                    }
                }
            };
            kept.insert(path.clone(), entry);
        }
        self.entries = kept;
        (pending, remote_pending)
    }

    /// Allows remote images for `doc_path` this session (issue #30's per-document opt-in),
    /// returning the URLs newly moved from `Blocked` to `Loading` and needing a fetch.
    pub fn allow_remote(&mut self, doc_path: &Path) -> Vec<String> {
        self.remote_allowed_for = Some(doc_path.to_path_buf());
        let mut started = Vec::new();
        for (url, slot) in &mut self.remote {
            if matches!(slot, Slot::Blocked) {
                *slot = Slot::Loading;
                started.push(url.clone());
            }
        }
        started
    }

    /// Records a finished local-file load, unless the file changed or left the document since
    /// it began.
    pub fn finish(
        &mut self,
        path: &Path,
        mtime: Option<SystemTime>,
        result: Result<Loaded, String>,
    ) {
        if let Some(entry) = self.entries.get_mut(path)
            && entry.mtime == mtime
        {
            entry.slot = match result {
                Ok(loaded) => Slot::Ready(loaded),
                Err(reason) => Slot::Failed(reason),
            };
        }
    }

    /// Records a finished remote fetch, unless the image left the document since it began.
    pub fn finish_remote(&mut self, url: &str, result: Result<Loaded, String>) {
        if let Some(slot) = self.remote.get_mut(url) {
            *slot = match result {
                Ok(loaded) => Slot::Ready(loaded),
                Err(reason) => Slot::Failed(reason),
            };
        }
    }

    /// The state of the image `url` names, or `None` when it is not an image the document can
    /// show (outside the folder, missing, or an unsupported type).
    pub fn slot(&self, url: &str) -> Option<&Slot> {
        if let Some(path) = self.urls.get(url) {
            return self.entries.get(path).map(|entry| &entry.slot);
        }
        self.remote.get(url)
    }

    /// The file `url` resolves to, if it names a local image.
    pub fn path(&self, url: &str) -> Option<&Path> {
        self.urls.get(url).map(PathBuf::as_path)
    }

    /// Which image `url` names — local file or tracked remote address — or `None` if it is
    /// neither (so no context menu or reload applies to it).
    pub fn target(&self, url: &str) -> Option<ImageTarget> {
        if let Some(path) = self.path(url) {
            return Some(ImageTarget::Local(path.to_path_buf()));
        }
        self.remote
            .contains_key(url)
            .then(|| ImageTarget::Remote(url.to_string()))
    }

    /// `target`'s decoded image, if it has finished loading — `None` while it's still loading,
    /// blocked, failed, or no longer tracked. For a right-click's "Copy Image", which only
    /// applies once there's a bitmap to copy.
    pub fn loaded(&self, target: &ImageTarget) -> Option<&Loaded> {
        let slot = match target {
            ImageTarget::Local(path) => &self.entries.get(path)?.slot,
            ImageTarget::Remote(url) => self.remote.get(url)?,
        };
        match slot {
            Slot::Ready(loaded) => Some(loaded),
            _ => None,
        }
    }

    pub fn clear(&mut self) {
        self.urls.clear();
        self.entries.clear();
        self.remote.clear();
        self.remote_allowed_for = None;
    }

    /// Clears every remote image's load state, keeping the session opt-in (`remote_allowed_for`)
    /// intact, so a document that was already allowed stays allowed and refetches right away
    /// instead of being asked again. Used by "Clear Image Cache".
    pub fn clear_remote_slots(&mut self) {
        self.remote.clear();
    }

    /// Forces `path` to reload, bypassing the modification-time check that otherwise skips an
    /// unchanged file, returning the fresh load to start. `None` if `path` isn't a currently
    /// tracked local image.
    pub fn force_reload_local(&mut self, path: &Path) -> Option<PendingLoad> {
        self.entries.remove(path)?;
        let mtime = std::fs::metadata(path)
            .and_then(|meta| meta.modified())
            .ok();
        self.entries.insert(
            path.to_path_buf(),
            Entry {
                mtime,
                slot: Slot::Loading,
            },
        );
        Some(PendingLoad {
            path: path.to_path_buf(),
            mtime,
        })
    }

    /// Resets `url`'s slot to `Loading`, so it refetches once its disk cache entry is removed
    /// (the caller's job, since this module doesn't know about the cache). `false` if `url`
    /// isn't currently tracked (e.g. the document changed since the right-click).
    pub fn force_reload_remote(&mut self, url: &str) -> bool {
        let Some(slot) = self.remote.get_mut(url) else {
            return false;
        };
        *slot = Slot::Loading;
        true
    }

    /// Forces every currently tracked local image to reload, and every **allowed** (non-
    /// `Blocked`) remote image to refetch — a `Blocked` one is left alone, since reloading it
    /// would silently bypass the opt-in it's waiting on. Returns the same shape as `plan`.
    pub fn force_reload_all(&mut self) -> (Vec<PendingLoad>, Vec<String>) {
        let paths: Vec<PathBuf> = self.entries.keys().cloned().collect();
        let pending = paths
            .into_iter()
            .filter_map(|path| self.force_reload_local(&path))
            .collect();
        let urls: Vec<String> = self
            .remote
            .iter()
            .filter(|(_, slot)| !matches!(slot, Slot::Blocked))
            .map(|(url, _)| url.clone())
            .collect();
        for url in &urls {
            self.force_reload_remote(url);
        }
        (pending, urls)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(source: &str) -> Vec<markdown::Item> {
        markdown::parse(source).collect()
    }

    fn folder(name: &str) -> crate::testutil::ScratchDir {
        crate::testutil::scratch_dir(&format!("store-{name}"))
    }

    #[test]
    fn plans_each_local_image_once_and_keeps_current_entries() {
        let root = folder("plan");
        ::image::RgbaImage::new(1, 1)
            .save(root.join("a.png"))
            .unwrap();
        let doc = root.join("doc.md");
        let items = items("![a](a.png)\n\n![again](a.png)\n\n![r](https://x.test/r.png)");
        let mut store = ImageStore::default();
        let (pending, remote_pending) = store.plan(&items, &doc, &root, false);
        assert_eq!(pending.len(), 1);
        assert!(remote_pending.is_empty());
        assert!(matches!(store.slot("a.png"), Some(Slot::Loading)));
        // Remote, not yet allowed: tracked as Blocked, not absent.
        assert!(matches!(
            store.slot("https://x.test/r.png"),
            Some(Slot::Blocked)
        ));

        let handle = image::Handle::from_rgba(1, 1, vec![0; 4]);
        store.finish(
            &pending[0].path,
            pending[0].mtime,
            Ok(Loaded::Raster(handle)),
        );
        assert!(matches!(store.slot("a.png"), Some(Slot::Ready(_))));
        // A reload with the file unchanged neither reloads nor flickers back to loading.
        assert!(store.plan(&items, &doc, &root, false).0.is_empty());
        assert!(matches!(store.slot("a.png"), Some(Slot::Ready(_))));
    }

    #[test]
    fn ignores_a_result_for_a_changed_file_and_drops_unused_entries() {
        let root = folder("stale");
        ::image::RgbaImage::new(1, 1)
            .save(root.join("a.png"))
            .unwrap();
        let doc = root.join("doc.md");
        let mut store = ImageStore::default();
        let (pending, _) = store.plan(&items("![a](a.png)"), &doc, &root, false);
        store.finish(
            &pending[0].path,
            Some(SystemTime::UNIX_EPOCH),
            Err("old".into()),
        );
        assert!(matches!(store.slot("a.png"), Some(Slot::Loading)));
        store.plan(&items("no images"), &doc, &root, false);
        assert!(store.slot("a.png").is_none());
    }

    #[test]
    fn remote_images_load_automatically_when_the_global_setting_allows_it() {
        let root = folder("remote-global");
        let doc = root.join("doc.md");
        let items = items("![r](https://x.test/r.png)");
        let mut store = ImageStore::default();
        let (_, remote_pending) = store.plan(&items, &doc, &root, false);
        assert!(remote_pending.is_empty());
        assert!(matches!(
            store.slot("https://x.test/r.png"),
            Some(Slot::Blocked)
        ));
        let (_, remote_pending) = store.plan(&items, &doc, &root, true);
        assert_eq!(remote_pending, vec!["https://x.test/r.png".to_string()]);
        assert!(matches!(
            store.slot("https://x.test/r.png"),
            Some(Slot::Loading)
        ));
    }

    #[test]
    fn the_per_document_opt_in_only_applies_to_that_document() {
        let root = folder("remote-session");
        let doc_a = root.join("a.md");
        let doc_b = root.join("b.md");
        let items = items("![r](https://x.test/r.png)");
        let mut store = ImageStore::default();
        store.plan(&items, &doc_a, &root, false);
        let started = store.allow_remote(&doc_a);
        assert_eq!(started, vec!["https://x.test/r.png".to_string()]);
        assert!(matches!(
            store.slot("https://x.test/r.png"),
            Some(Slot::Loading)
        ));
        // Switching documents drops the opt-in; the same URL in a different document is
        // blocked again.
        store.plan(&items, &doc_b, &root, false);
        assert!(matches!(
            store.slot("https://x.test/r.png"),
            Some(Slot::Blocked)
        ));
    }

    #[test]
    fn target_distinguishes_local_remote_and_unknown() {
        let root = folder("target");
        ::image::RgbaImage::new(1, 1)
            .save(root.join("a.png"))
            .unwrap();
        let doc = root.join("doc.md");
        let mut store = ImageStore::default();
        store.plan(
            &items("![a](a.png)\n\n![r](https://x.test/r.png)"),
            &doc,
            &root,
            false,
        );
        assert_eq!(
            store.target("a.png"),
            Some(ImageTarget::Local(root.join("a.png")))
        );
        assert_eq!(
            store.target("https://x.test/r.png"),
            Some(ImageTarget::Remote("https://x.test/r.png".into()))
        );
        assert_eq!(store.target("https://x.test/other.png"), None);
    }

    #[test]
    fn loaded_is_none_until_the_image_actually_decodes() {
        let root = folder("loaded");
        ::image::RgbaImage::new(1, 1)
            .save(root.join("a.png"))
            .unwrap();
        let doc = root.join("doc.md");
        let mut store = ImageStore::default();
        let (pending, _) = store.plan(
            &items("![a](a.png)\n\n![r](https://x.test/r.png)"),
            &doc,
            &root,
            true,
        );
        let local = ImageTarget::Local(root.join("a.png"));
        let remote = ImageTarget::Remote("https://x.test/r.png".into());
        assert!(store.loaded(&local).is_none());
        assert!(store.loaded(&remote).is_none());
        store.finish(
            &pending[0].path,
            pending[0].mtime,
            Ok(Loaded::Raster(image::Handle::from_rgba(1, 1, vec![0; 4]))),
        );
        store.finish_remote(
            "https://x.test/r.png",
            Ok(Loaded::Raster(image::Handle::from_rgba(1, 1, vec![1; 4]))),
        );
        assert!(matches!(store.loaded(&local), Some(Loaded::Raster(_))));
        assert!(matches!(store.loaded(&remote), Some(Loaded::Raster(_))));
    }

    #[test]
    fn force_reload_local_bypasses_the_unchanged_file_skip() {
        let root = folder("reload-local");
        ::image::RgbaImage::new(1, 1)
            .save(root.join("a.png"))
            .unwrap();
        let doc = root.join("doc.md");
        let mut store = ImageStore::default();
        let (pending, _) = store.plan(&items("![a](a.png)"), &doc, &root, false);
        store.finish(
            &pending[0].path,
            pending[0].mtime,
            Ok(Loaded::Raster(image::Handle::from_rgba(1, 1, vec![0; 4]))),
        );
        assert!(matches!(store.slot("a.png"), Some(Slot::Ready(_))));
        let reload = store.force_reload_local(&root.join("a.png")).unwrap();
        assert_eq!(reload.path, root.join("a.png"));
        assert!(matches!(store.slot("a.png"), Some(Slot::Loading)));
        assert!(
            store
                .force_reload_local(&root.join("missing.png"))
                .is_none()
        );
    }

    #[test]
    fn clear_remote_slots_keeps_the_session_opt_in() {
        let root = folder("clear-remote");
        let doc = root.join("doc.md");
        let items = items("![r](https://x.test/r.png)");
        let mut store = ImageStore::default();
        store.plan(&items, &doc, &root, false);
        store.allow_remote(&doc);
        assert!(matches!(
            store.slot("https://x.test/r.png"),
            Some(Slot::Loading)
        ));
        store.clear_remote_slots();
        assert!(store.slot("https://x.test/r.png").is_none());
        // Re-planning the same (still allowed) document goes straight back to Loading, not
        // Blocked: the opt-in itself was not cleared.
        let (_, remote_pending) = store.plan(&items, &doc, &root, false);
        assert_eq!(remote_pending, vec!["https://x.test/r.png".to_string()]);
    }

    #[test]
    fn force_reload_all_skips_blocked_remote_images() {
        let root = folder("reload-all");
        ::image::RgbaImage::new(1, 1)
            .save(root.join("a.png"))
            .unwrap();
        let doc = root.join("doc.md");
        let mut store = ImageStore::default();
        let (pending, _) = store.plan(
            &items("![a](a.png)\n\n![r](https://x.test/r.png)"),
            &doc,
            &root,
            false,
        );
        store.finish(
            &pending[0].path,
            pending[0].mtime,
            Ok(Loaded::Raster(image::Handle::from_rgba(1, 1, vec![0; 4]))),
        );
        // Remote is still Blocked (never allowed), so force_reload_all must leave it alone.
        let (reload_pending, reload_urls) = store.force_reload_all();
        assert_eq!(reload_pending.len(), 1);
        assert!(reload_urls.is_empty());
        assert!(matches!(
            store.slot("https://x.test/r.png"),
            Some(Slot::Blocked)
        ));
    }
}
