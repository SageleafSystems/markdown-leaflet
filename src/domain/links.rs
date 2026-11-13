// SPDX-License-Identifier: GPL-3.0-or-later
//! Decides whether a clicked link points at a Markdown file inside the open
//! folder, so the app can show it itself instead of handing it to the OS.

use crate::domain::walk::MARKDOWN_EXTENSIONS;
use std::path::{Component, Path, PathBuf};

/// The Markdown file `uri` names, if it is a local path (relative to
/// `doc_dir`, absolute, or `file://`) to an existing Markdown file under
/// `root`. Any `#fragment` or `?query` is ignored. Web, `mailto:` and other
/// scheme links, anchors within the same page, and files outside `root`
/// return `None`.
pub fn local_markdown_target(uri: &str, doc_dir: &Path, root: &Path) -> Option<PathBuf> {
    let uri = uri.trim();
    let local = match uri.strip_prefix("file://") {
        Some(rest) => rest.strip_prefix("localhost").unwrap_or(rest),
        None if has_scheme(uri) => return None,
        None => uri,
    };
    let local = local.split(['#', '?']).next().unwrap_or_default();
    if local.is_empty() {
        return None;
    }
    let decoded = percent_decode(local)?;
    let path = normalize(&doc_dir.join(decoded));
    let is_markdown = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            MARKDOWN_EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(ext))
        });
    (is_markdown && path.starts_with(normalize(root)) && path.is_file()).then_some(path)
}

/// A scheme such as `https:` or `mailto:`. A single letter is a Windows
/// drive (`C:\notes.md`), not a scheme.
pub(crate) fn has_scheme(uri: &str) -> bool {
    let Some((scheme, _)) = uri.split_once(':') else {
        return false;
    };
    scheme.len() > 1
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

pub(crate) fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Resolves `.` and `..` without touching the filesystem.
pub(crate) fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tree() -> tempdir::Dir {
        tempdir::Dir::new()
    }

    /// A throwaway folder under the system temp directory.
    mod tempdir {
        use std::path::{Path, PathBuf};
        pub struct Dir(PathBuf);
        impl Dir {
            pub fn new() -> Self {
                let path = std::env::temp_dir().join(format!(
                    "mdp-links-{}-{:?}",
                    std::process::id(),
                    std::thread::current().id()
                ));
                let _ = std::fs::remove_dir_all(&path);
                std::fs::create_dir_all(&path).unwrap();
                Self(path)
            }
            pub fn path(&self) -> &Path {
                &self.0
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    #[test]
    fn resolves_relative_links_to_markdown_in_the_folder() {
        let dir = tree();
        let root = dir.path();
        fs::create_dir_all(root.join("docs/deep")).unwrap();
        fs::write(root.join("docs/a.md"), "").unwrap();
        fs::write(root.join("docs/deep/b.MD"), "").unwrap();
        fs::write(root.join("docs/my notes.md"), "").unwrap();
        fs::write(root.join("top.md"), "").unwrap();
        let docs = root.join("docs");

        let target = |uri| local_markdown_target(uri, &docs, root);
        assert_eq!(target("a.md"), Some(docs.join("a.md")));
        assert_eq!(target("./a.md#intro"), Some(docs.join("a.md")));
        assert_eq!(target("deep/b.MD?x=1"), Some(docs.join("deep/b.MD")));
        assert_eq!(target("../top.md"), Some(root.join("top.md")));
        assert_eq!(target("my%20notes.md"), Some(docs.join("my notes.md")));
    }

    #[test]
    fn leaves_everything_else_to_the_operating_system() {
        let dir = tree();
        let root = dir.path();
        fs::create_dir_all(root.join("sub")).unwrap();
        fs::write(root.join("sub/a.md"), "").unwrap();
        fs::write(root.join("sub/pic.png"), "").unwrap();
        let sub = root.join("sub");
        let outside = root.parent().unwrap().join("outside.md");

        let target = |uri| local_markdown_target(uri, &sub, &sub);
        assert_eq!(target("https://example.com/a.md"), None);
        assert_eq!(target("mailto:me@example.com"), None);
        assert_eq!(target("#section"), None);
        assert_eq!(target("pic.png"), None);
        assert_eq!(target("missing.md"), None);
        assert_eq!(target("../sub/../outside.md"), None);
        let outside_uri = format!("file://{}", outside.display());
        assert_eq!(target(&outside_uri), None);
        assert_eq!(target("bad%zz.md"), None);
        let inside_uri = format!("file://{}", sub.join("a.md").display());
        assert_eq!(target(&inside_uri), Some(sub.join("a.md")));
    }
}
