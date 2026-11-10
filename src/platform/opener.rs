// SPDX-License-Identifier: GPL-3.0-or-later
//! Hands links and files to the operating system or another program.

use std::path::Path;

pub trait Opener {
    /// Opens a link in the default handler.
    fn open_link(&self, uri: &str) -> std::io::Result<()>;
    /// Opens a file with the program launched by `command`.
    fn open_with(&self, path: &Path, command: &str) -> std::io::Result<()>;
}

/// Delegates to the `open` crate.
pub struct SystemOpener;

impl Opener for SystemOpener {
    fn open_link(&self, uri: &str) -> std::io::Result<()> {
        open::that(uri)
    }

    fn open_with(&self, path: &Path, command: &str) -> std::io::Result<()> {
        open::with(path, command)
    }
}
