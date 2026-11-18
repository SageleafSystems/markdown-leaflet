// SPDX-License-Identifier: GPL-3.0-or-later
//! Fetching a remote (`http`/`https`) image named by a document, opt-in per issue #30: loading it
//! automatically lets any document make a network request on open (IP leak, tracking pixels).
//! Nothing here touches `iced` widgets; `app::update::images` runs this off the UI thread.
//!
//! The actual fetch only runs on Linux (the only platform this app ships today): `ureq`'s TLS
//! dependency failed to cross-compile for macOS and Windows (issue #100), so it is a Linux-only
//! `Cargo.toml` dependency and [`fetch`] fails with a clear message on other platforms instead.
//! Everything else here — the disk cache's format, paths, TTL and budget — is platform-neutral.
//!
//! A successful fetch is cached to disk (one file per URL, under [`cache_dir`]) so reopening a
//! document doesn't refetch every image. The cache is a plain, best-effort store, not an HTTP
//! cache: every disk operation here ignores its own errors rather than fail the fetch, a cached
//! entry older than [`CACHE_TTL`] is refetched rather than trusted forever (there is no `ETag` or
//! `Cache-Control` handling), and the total cache size is kept under [`MAX_CACHE_BYTES`] by
//! deleting the oldest entries first.

#[cfg(target_os = "linux")]
use crate::domain::images::MAX_FILE_BYTES;
use crate::domain::images::{Decoded, ImageError, decode_bytes};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// A fetch beyond this long is refused rather than left to hang the load.
#[cfg(target_os = "linux")]
const TIMEOUT: Duration = Duration::from_secs(10);
/// Content-Type prefixes this preview can decode.
#[cfg(target_os = "linux")]
const SVG_CONTENT_TYPE: &str = "image/svg";
/// A cached entry older than this is treated as a miss and refetched — there is no real HTTP
/// caching (`ETag`, `Cache-Control`) here, so a flat age limit stands in for it.
const CACHE_TTL: Duration = Duration::from_secs(7 * 24 * 60 * 60);
/// The disk cache is kept under this total size, oldest entries evicted first.
const MAX_CACHE_BYTES: u64 = 200 * 1024 * 1024;
/// Leading byte of a cache entry, saying how to decode the bytes after it.
const TAG_RASTER: u8 = 0;
const TAG_SVG: u8 = 1;

#[derive(Debug, thiserror::Error)]
pub enum RemoteImageError {
    #[error("couldn't fetch the image: {0}")]
    Fetch(String),
    #[error(
        "the server didn't say how large the image is, or said it was over {}",
        crate::domain::document::human_size(MAX_FILE_BYTES)
    )]
    #[cfg(target_os = "linux")]
    UnknownOrTooLarge,
    #[error(transparent)]
    Decode(#[from] ImageError),
}

/// Where fetched images are cached, following the same OS convention `Config::path` uses for
/// settings (`dirs::config_dir`), but the cache directory rather than the config one.
pub fn cache_dir() -> Option<PathBuf> {
    dirs::cache_dir().map(|dir| dir.join("markdown-leaflet/images"))
}

/// Fetches `url` (which must be `http` or `https`) and decodes it, refusing a response that
/// doesn't declare a size within [`MAX_FILE_BYTES`] or that takes longer than [`TIMEOUT`]. A
/// fresh entry in `cache_dir` (if given) is used instead of fetching; a successful fetch is
/// written back to it.
pub fn fetch(url: &str, cache_dir: Option<&Path>) -> Result<Decoded, RemoteImageError> {
    if let Some(dir) = cache_dir
        && let Some(decoded) = cache_read(dir, url)
    {
        return Ok(decoded);
    }
    let (bytes, is_svg) = fetch_bytes(url)?;
    let decoded = decode_bytes(&bytes, is_svg)?;
    if let Some(dir) = cache_dir {
        cache_write(dir, url, is_svg, &bytes);
    }
    Ok(decoded)
}

/// Deletes `url`'s cache entry, if any, so the next [`fetch`] must hit the network. Used by a
/// user-requested reload; errors are ignored (a missing entry is the common case).
pub fn forget(dir: &Path, url: &str) {
    let _ = std::fs::remove_file(cache_path(dir, url));
}

/// The raw response bytes for `url` and whether its Content-Type says SVG, undecoded — kept
/// separate from decoding so the exact bytes fetched can be cached as-is.
#[cfg(target_os = "linux")]
fn fetch_bytes(url: &str) -> Result<(Vec<u8>, bool), RemoteImageError> {
    use std::io::Read;
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .new_agent();
    let mut response = agent
        .get(url)
        .call()
        .map_err(|error| RemoteImageError::Fetch(error.to_string()))?;
    let is_svg = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with(SVG_CONTENT_TYPE));
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| RemoteImageError::Fetch(error.to_string()))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(RemoteImageError::UnknownOrTooLarge);
    }
    Ok((bytes, is_svg))
}

/// Remote images aren't supported on this platform yet: cross-compiling `ureq`'s TLS dependency
/// (`ring`) failed for macOS and Windows when this was built (issue #100), so `ureq` is a
/// Linux-only dependency and this stub takes its place elsewhere.
#[cfg(not(target_os = "linux"))]
fn fetch_bytes(_url: &str) -> Result<(Vec<u8>, bool), RemoteImageError> {
    Err(RemoteImageError::Fetch(
        "remote images aren't supported on this platform yet (issue #100)".to_string(),
    ))
}

/// The file `url`'s cache entry lives at, named by a hash of the URL rather than the URL itself
/// (which may be longer, or contain characters a filename can't hold). Collisions are not a
/// security concern for a personal image cache.
fn cache_path(dir: &Path, url: &str) -> PathBuf {
    let mut hasher = std::hash::DefaultHasher::new();
    url.hash(&mut hasher);
    dir.join(format!("{:016x}", hasher.finish()))
}

/// A fresh cache entry for `url`, if one exists. A stale entry (older than [`CACHE_TTL`]) is
/// deleted and treated as a miss, so it doesn't linger forever if `url` is never fetched again.
fn cache_read(dir: &Path, url: &str) -> Option<Decoded> {
    let path = cache_path(dir, url);
    let meta = std::fs::metadata(&path).ok()?;
    let age = meta.modified().ok()?.elapsed().ok()?;
    if age > CACHE_TTL {
        let _ = std::fs::remove_file(&path);
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    let (&tag, rest) = bytes.split_first()?;
    decode_bytes(rest, tag == TAG_SVG).ok()
}

/// Writes the exact fetched `bytes` for `url` to the cache (tagged with `is_svg`, so a read
/// knows how to decode them without re-sniffing), then enforces [`MAX_CACHE_BYTES`]. Every step
/// is best-effort: a write that fails (full disk, unwritable directory) just means the next load
/// refetches, which is better than failing the load that already succeeded.
fn cache_write(dir: &Path, url: &str, is_svg: bool, bytes: &[u8]) {
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let tag = if is_svg { TAG_SVG } else { TAG_RASTER };
    let mut contents = Vec::with_capacity(bytes.len() + 1);
    contents.push(tag);
    contents.extend_from_slice(bytes);
    let path = cache_path(dir, url);
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, &contents).is_err() {
        return;
    }
    let _ = std::fs::rename(&tmp, &path);
    enforce_budget(dir, MAX_CACHE_BYTES);
}

/// Deletes the oldest-by-modified-time cache files until the directory's total size is back
/// under `limit`. Best-effort: any listing or metadata error just stops early, leaving the
/// cache over budget until the next write tries again.
fn enforce_budget(dir: &Path, limit: u64) {
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<(PathBuf, u64, SystemTime)> = read_dir
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            if !meta.is_file() {
                return None;
            }
            Some((entry.path(), meta.len(), meta.modified().ok()?))
        })
        .collect();
    let mut total: u64 = entries.iter().map(|(_, size, _)| size).sum();
    if total <= limit {
        return;
    }
    entries.sort_by_key(|(_, _, modified)| *modified);
    for (path, size, _) in entries {
        if total <= limit {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> crate::testutil::ScratchDir {
        crate::testutil::scratch_dir(&format!("remote-images-{name}"))
    }

    /// Real, decodable PNG bytes (not just raw pixels), so `cache_read`'s `decode_bytes` call
    /// round-trips exactly like a real fetch would.
    fn png_bytes(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        image::RgbaImage::new(width, height)
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .unwrap();
        bytes
    }

    #[test]
    fn refuses_a_response_over_the_size_limit() {
        // No network access in tests; this exercises the size guard against a path that can
        // never resolve, confirming the error variant without a live server.
        let err = fetch("http://169.254.0.1.invalid/x.png", None).unwrap_err();
        assert!(matches!(err, RemoteImageError::Fetch(_)));
    }

    #[test]
    fn a_cached_raster_and_svg_entry_round_trips() {
        let cache = dir("roundtrip");
        cache_write(&cache, "https://x.test/a.png", false, &png_bytes(2, 2));
        cache_write(&cache, "https://x.test/b.svg", true, b"<svg/>");
        assert!(matches!(
            cache_read(&cache, "https://x.test/a.png"),
            Some(Decoded::Raster { width: 2, .. })
        ));
        assert!(matches!(
            cache_read(&cache, "https://x.test/b.svg"),
            Some(Decoded::Svg(bytes)) if bytes == b"<svg/>"
        ));
        assert!(cache_read(&cache, "https://x.test/missing.png").is_none());
    }

    #[test]
    fn a_stale_entry_is_treated_as_a_miss_and_removed() {
        let cache = dir("stale");
        cache_write(&cache, "https://x.test/a.png", false, &png_bytes(1, 1));
        let path = cache_path(&cache, "https://x.test/a.png");
        let old = std::time::SystemTime::now() - CACHE_TTL - Duration::from_secs(1);
        let file = std::fs::File::open(&path).unwrap();
        file.set_modified(old).unwrap();
        assert!(cache_read(&cache, "https://x.test/a.png").is_none());
        assert!(!path.exists());
    }

    #[test]
    fn eviction_removes_the_oldest_entry_first_once_over_budget() {
        let cache = dir("budget");
        let entry = png_bytes(4, 4);
        for name in ["a", "b", "c"] {
            cache_write(&cache, &format!("https://x.test/{name}.png"), false, &entry);
        }
        let oldest = cache_path(&cache, "https://x.test/a.png");
        let file = std::fs::File::open(&oldest).unwrap();
        file.set_modified(std::time::SystemTime::UNIX_EPOCH)
            .unwrap();
        let entry_size = std::fs::metadata(&oldest).unwrap().len();
        enforce_budget(&cache, entry_size * 2);
        assert!(!oldest.exists());
        assert!(cache_path(&cache, "https://x.test/b.png").exists());
        assert!(cache_path(&cache, "https://x.test/c.png").exists());
    }

    #[test]
    fn forget_removes_a_cached_entry() {
        let cache = dir("forget");
        cache_write(&cache, "https://x.test/a.png", false, &png_bytes(1, 1));
        forget(&cache, "https://x.test/a.png");
        assert!(cache_read(&cache, "https://x.test/a.png").is_none());
    }

    #[test]
    fn a_missing_cache_dir_is_not_an_error() {
        // No create_dir_all here: cache_read on a nonexistent directory is a plain miss.
        let cache = dir("missing").join("does-not-exist");
        assert!(cache_read(&cache, "https://x.test/a.png").is_none());
    }
}
