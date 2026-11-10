// SPDX-License-Identifier: GPL-3.0-or-later
use crate::outline::{OutlineEntry, extract_outline};
use iced::widget::markdown;
use std::path::PathBuf;

pub struct Document {
    pub path: PathBuf,
    pub items: Vec<markdown::Item>,
    pub outline: Vec<OutlineEntry>,
    /// The raw source text, kept around for the share/copy action and the
    /// inspector's word count rather than re-reading the file for them.
    pub raw: String,
    /// File size at last load/reload, for the inspector panel.
    pub size: u64,
    mtime: Option<std::time::SystemTime>,
}

impl Document {
    pub fn open(path: PathBuf) -> Result<Self, String> {
        let text = std::fs::read_to_string(&path)
            .map_err(|err| format!("couldn't read {}: {err}", path.display()))?;
        let items: Vec<_> = markdown::parse(&text).collect();
        let outline = extract_outline(&items);
        let metadata = std::fs::metadata(&path).ok();
        let mtime = metadata.as_ref().and_then(|m| m.modified().ok());
        let size = metadata.map(|m| m.len()).unwrap_or(0);
        Ok(Self {
            path,
            items,
            outline,
            raw: text,
            size,
            mtime,
        })
    }

    /// Time since this document's last on-disk modification, for the
    /// inspector panel. `None` if the mtime couldn't be read.
    pub fn modified_ago(&self) -> Option<String> {
        let elapsed = self.mtime?.elapsed().ok()?;
        let secs = elapsed.as_secs();
        Some(if secs < 60 {
            "just now".to_string()
        } else if secs < 3600 {
            format!("{}m ago", secs / 60)
        } else if secs < 86400 {
            format!("{}h ago", secs / 3600)
        } else {
            format!("{}d ago", secs / 86400)
        })
    }

    /// Re-reads the file from disk if its mtime has advanced since it was
    /// last loaded. Used by the live-reload poll; silently does nothing if
    /// the file is missing or briefly unreadable (e.g. mid-write by an
    /// editor), since the next tick will just try again.
    pub fn reload_if_changed(&mut self) -> bool {
        let Ok(modified) = std::fs::metadata(&self.path).and_then(|m| m.modified()) else {
            return false;
        };
        if self.mtime == Some(modified) {
            return false;
        }
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return false;
        };
        self.items = markdown::parse(&text).collect();
        self.outline = extract_outline(&self.items);
        self.size = std::fs::metadata(&self.path)
            .map(|m| m.len())
            .unwrap_or(self.size);
        self.raw = text;
        self.mtime = Some(modified);
        true
    }
}
