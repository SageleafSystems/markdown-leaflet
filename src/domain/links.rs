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
    (is_markdown && is_inside(&path, root) && path.is_file()).then_some(path)
}

/// Whether `path` really lies inside `root` once symlinks are resolved. The lexical `normalize`
/// check alone lets a symlink inside the folder reach files outside it. Both must exist.
pub(crate) fn is_inside(path: &Path, root: &Path) -> bool {
    match (std::fs::canonicalize(path), std::fs::canonicalize(root)) {
        (Ok(path), Ok(root)) => path.starts_with(root),
        _ => false,
    }
}

/// Link schemes the app hands to the operating system.
const OPENABLE_SCHEMES: &[&str] = &["http", "https", "mailto"];

/// Document types a local link may open with the default application. Everything else (apps,
/// scripts, installers, shortcuts, extensionless files) is refused, so a document cannot launch
/// a program with one click.
const OPENABLE_EXTENSIONS: &[&str] = &[
    "pdf", "png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "txt", "csv", "json", "toml", "yaml",
    "yml", "rtf", "html", "htm", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp",
    "mp3", "wav", "mp4", "mov", "md", "markdown", "mdown", "mdx",
];

/// Whether a clicked link that is not a Markdown page may be passed to the operating system:
/// a web or `mailto:` link, or a local document of a safe type inside `root`.
pub fn may_open_externally(uri: &str, doc_dir: &Path, root: &Path) -> bool {
    let uri = uri.trim();
    if let Some((scheme, _)) = uri.split_once(':')
        && has_scheme(uri)
        && !scheme.eq_ignore_ascii_case("file")
    {
        return OPENABLE_SCHEMES
            .iter()
            .any(|s| s.eq_ignore_ascii_case(scheme));
    }
    let local = match uri.strip_prefix("file://") {
        Some(rest) => rest.strip_prefix("localhost").unwrap_or(rest),
        None => uri,
    };
    let local = local.split(['#', '?']).next().unwrap_or_default();
    let Some(decoded) = percent_decode(local).filter(|d| !d.is_empty()) else {
        return false;
    };
    let path = normalize(&doc_dir.join(decoded));
    let safe_type = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            OPENABLE_EXTENSIONS
                .iter()
                .any(|k| k.eq_ignore_ascii_case(ext))
        });
    safe_type && path.is_file() && is_inside(&path, root)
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
                Self(crate::testutil::scratch_dir("links"))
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

    #[cfg(unix)]
    #[test]
    fn a_symlink_cannot_lead_out_of_the_root() {
        let dir = tree();
        let root = dir.path().join("root");
        let outside = dir.path().join("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.md"), "# s").unwrap();
        std::os::unix::fs::symlink(&outside, root.join("link")).unwrap();
        assert_eq!(local_markdown_target("link/secret.md", &root, &root), None);
        assert!(!is_inside(&root.join("link/secret.md"), &root));
        assert!(is_inside(&root, &root));
    }

    #[test]
    fn only_web_mail_and_safe_local_documents_open_externally() {
        let dir = tree();
        let root = dir.path();
        fs::write(root.join("a.pdf"), "x").unwrap();
        fs::write(root.join("run.command"), "x").unwrap();
        fs::write(root.join("noext"), "x").unwrap();
        let ok = |uri: &str| may_open_externally(uri, root, root);
        assert!(ok("https://example.com"));
        assert!(ok("HTTP://example.com"));
        assert!(ok("mailto:a@b.c"));
        assert!(ok("a.pdf"));
        assert!(ok("a.pdf#page=2"));
        assert!(!ok("run.command"));
        assert!(!ok("noext"));
        assert!(!ok("missing.pdf"));
        assert!(!ok("../outside.pdf"));
        assert!(!ok("ssh://host"));
        assert!(!ok("smb://host/share"));
        assert!(!ok("x-apple.systempreferences:"));
        assert!(!ok("javascript:alert(1)"));
        assert!(!ok(&format!(
            "file://{}",
            root.join("run.command").display()
        )));
        assert!(!ok("%zz"));
    }
}
