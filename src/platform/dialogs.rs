// SPDX-License-Identifier: GPL-3.0-or-later
//! Native file and folder pickers.

use crate::config::Config;
use crate::domain::recent;
use crate::domain::walk::{MARKDOWN_EXTENSIONS, Scan, scan_markdown_files};
use std::path::PathBuf;

pub async fn pick_file() -> Option<PathBuf> {
    let handle = rfd::AsyncFileDialog::new()
        .add_filter("Markdown", MARKDOWN_EXTENSIONS)
        .pick_file()
        .await?;

    Some(handle.path().to_path_buf())
}

pub async fn pick_folder(config: Config) -> Option<(PathBuf, Scan)> {
    let handle = rfd::AsyncFileDialog::new().pick_folder().await?;

    // Canonicalized so the root a folder tab stores matches a file path matched against it
    // later (`TabSet::find`'s `starts_with`, STORY-018.03): the OS can hand back a folder
    // through a symlink (`/var` is `/private/var` on macOS).
    let path = recent::absolute(handle.path());
    let scan = scan_markdown_files(&path, &config.scan_rules());
    Some((path, scan))
}
