// SPDX-License-Identifier: GPL-3.0-or-later
//! Writing a decoded bitmap to the system clipboard as an image.
//!
//! `iced_core::clipboard::Clipboard` only carries text (`write(&mut self, kind, String)`), so a
//! right-click's "Copy Image" goes around it to `arboard`, the cross-platform clipboard crate,
//! kept at this single boundary per S9: every caller already holds decoded RGBA8 pixels, the
//! same data an `image::Handle::Rgba` carries.
//!
//! On Linux the clipboard works by selection ownership: whoever set it must stay reachable to
//! serve a later paste, or the data is gone the moment that connection closes — confirmed here:
//! a fresh `arboard::Clipboard` opened, written to, and dropped right away (the obvious way to
//! write this function) loses the image within milliseconds unless some other clipboard manager
//! happens to grab it first, and arboard's own code warns about exactly this. So one connection
//! is opened on first use and kept open for the rest of the process instead — sound here because
//! this app outlives any paste a user might do, unlike a short-lived CLI.
use std::sync::{Mutex, OnceLock};

static CLIPBOARD: OnceLock<Mutex<Option<arboard::Clipboard>>> = OnceLock::new();

/// Writes `rgba` (`width * height * 4` bytes, row-major, 8 bits a channel) to the system
/// clipboard as an image, replacing whatever it held.
// The `None` branch just set below always fills it with `Some`; a connection that fails to
// open returns early on the line above, so `as_mut()` right after can't observe a `None`.
#[allow(clippy::expect_used)]
pub fn write(width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let slot = CLIPBOARD.get_or_init(|| Mutex::new(None));
    let mut guard = slot
        .lock()
        .map_err(|_| "the clipboard connection panicked earlier".to_string())?;
    if guard.is_none() {
        *guard = Some(arboard::Clipboard::new().map_err(|error| error.to_string())?);
    }
    guard
        .as_mut()
        .expect("just set to Some above")
        .set_image(arboard::ImageData {
            width: width as usize,
            height: height as usize,
            bytes: rgba.into(),
        })
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod manual_verification {
    use super::*;

    /// Not run by `cargo test` or CI: touches the real OS clipboard, which no other test in
    /// this codebase does (see `domain::remote_images`' tests for the same stance on the
    /// network). Run by hand with `cargo test -- --ignored round_trips_through_the_real_clipboard`
    /// after changing this module, to confirm an image actually survives a real paste.
    #[test]
    #[ignore = "touches the real OS clipboard; run manually with --ignored, never in CI"]
    fn round_trips_through_the_real_clipboard() {
        let rgba = vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255,
        ];
        write(2, 2, &rgba).expect("clipboard write");
        // A real paste happens well after this call returns, often seconds later; proves the
        // image is still there once the connection that set it is the only thing keeping it
        // alive, rather than a lucky clipboard-manager handover race.
        std::thread::sleep(std::time::Duration::from_secs(2));
        let mut clipboard = arboard::Clipboard::new().expect("clipboard open");
        let image = clipboard.get_image().expect("clipboard read-back");
        assert_eq!((image.width, image.height), (2, 2));
        assert_eq!(&*image.bytes, rgba.as_slice());
    }
}
