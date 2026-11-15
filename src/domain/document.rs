// SPDX-License-Identifier: GPL-3.0-or-later
use crate::domain::outline::{OutlineEntry, extract_outline};
use crate::domain::stats::DocumentStats;
use iced::widget::markdown;
use std::path::PathBuf;

/// The file could not be read.
#[derive(Debug, thiserror::Error)]
#[error("couldn't read {}: {source}", path.display())]
pub struct DocumentError {
    pub path: PathBuf,
    pub source: std::io::Error,
}

/// Formats a byte count for the inspector, e.g. `1.5 KB`.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} {}", UNITS[unit])
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

#[derive(Debug)]
pub struct Document {
    pub path: PathBuf,
    pub items: Vec<markdown::Item>,
    pub outline: Vec<OutlineEntry>,
    /// The raw source text, kept around for the share/copy action and the
    /// inspector's word count rather than re-reading the file for them.
    pub raw: String,
    /// File size at last load/reload, for the inspector panel.
    pub size: u64,
    /// Word, character, line, link and image counts of `raw`.
    pub stats: DocumentStats,
    mtime: Option<std::time::SystemTime>,
}

/// Largest Markdown file the viewer will load. Larger files would stall parsing and layout and
/// can exhaust memory, so they are refused with an explanation.
pub const MAX_DOCUMENT_BYTES: u64 = 64 * 1024 * 1024;

impl Document {
    pub fn open(path: PathBuf) -> Result<Self, DocumentError> {
        if let Ok(meta) = std::fs::metadata(&path)
            && meta.len() > MAX_DOCUMENT_BYTES
        {
            let source = std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "file is {} (the viewer opens files up to {})",
                    human_size(meta.len()),
                    human_size(MAX_DOCUMENT_BYTES)
                ),
            );
            return Err(DocumentError { path, source });
        }
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(source) => return Err(DocumentError { path, source }),
        };
        let items: Vec<_> = markdown::parse(&text).collect();
        let outline = extract_outline(&items);
        let metadata = std::fs::metadata(&path).ok();
        let mtime = metadata.as_ref().and_then(|m| m.modified().ok());
        let size = metadata.map(|m| m.len()).unwrap_or(0);
        let stats = DocumentStats::of(&text);
        Ok(Self {
            path,
            items,
            outline,
            raw: text,
            size,
            stats,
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

    /// The last on-disk modification in local time, e.g. `Nov 14, 2026 at 7:33 PM`.
    pub fn modified_label(&self) -> Option<String> {
        let local: chrono::DateTime<chrono::Local> = self.mtime?.into();
        Some(local.format("%b %-d, %Y at %-I:%M %p").to_string())
    }

    /// Whether the file's mtime has moved since it was last loaded, for the live-reload poll.
    /// A missing or briefly unreadable file (e.g. mid-write by an editor) counts as unchanged;
    /// the next tick will just try again.
    pub fn is_stale(&self) -> bool {
        std::fs::metadata(&self.path)
            .and_then(|m| m.modified())
            .is_ok_and(|modified| self.mtime != Some(modified))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_size_scales_units() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(1536), "1.5 KB");
        assert_eq!(human_size(5 * 1024 * 1024), "5.0 MB");
    }

    #[test]
    fn a_file_over_the_cap_is_refused_with_its_size() {
        let dir = crate::testutil::scratch_dir("big");
        let path = dir.join("big.md");
        let file = std::fs::File::create(&path).unwrap();
        file.set_len(MAX_DOCUMENT_BYTES + 1).unwrap();
        let Err(err) = Document::open(path.clone()) else {
            panic!("an oversized file must be refused");
        };
        assert_eq!(err.source.kind(), std::io::ErrorKind::InvalidData);
        assert!(
            err.source
                .to_string()
                .contains("the viewer opens files up to")
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
