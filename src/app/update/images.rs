// SPDX-License-Identifier: GPL-3.0-or-later
//! Loading the local and, when allowed, remote images of the open document off the UI thread.

use crate::app::{ErrorNotice, Message, Mode, NotificationKind, QUICK_TOAST_DURATION, State};
use crate::config::Config;
use crate::domain::images::{self, Decoded};
use crate::domain::remote_images;
use crate::ui::images::{ImageTarget, Loaded, PendingLoad};
use iced::Task;
use iced::widget::{image, svg};
use std::path::PathBuf;

impl State {
    /// Resolves the open document's images and starts loading the ones not already current.
    /// Called whenever a document is opened or reloaded.
    pub(crate) fn load_images(&mut self) -> Task<Message> {
        let Mode::Folder {
            root,
            selected: Some(doc),
            ..
        } = &self.mode
        else {
            self.images.clear();
            return Task::none();
        };
        let (pending, remote_pending) = self.images.plan(
            &doc.items,
            &doc.path,
            root,
            self.config.preview.load_remote_images,
        );
        Task::batch(
            pending
                .into_iter()
                .map(load_one)
                .chain(remote_pending.into_iter().map(load_remote)),
        )
    }

    pub(crate) fn update_images(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ImageLoaded(path, mtime, result) => {
                self.images.finish(&path, mtime, result);
                Task::none()
            }
            Message::RemoteImageLoaded(url, result) => {
                self.images.finish_remote(&url, result);
                Task::none()
            }
            Message::AllowRemoteImages => {
                let Mode::Folder {
                    selected: Some(doc),
                    ..
                } = &self.mode
                else {
                    return Task::none();
                };
                let started = self.images.allow_remote(&doc.path);
                Task::batch(started.into_iter().map(load_remote))
            }
            Message::ToggleLoadRemoteImages => {
                let enabled = !self.config.preview.load_remote_images;
                match Config::save_load_remote_images(enabled) {
                    Ok(()) => {
                        self.config.preview.load_remote_images = enabled;
                        self.error = None;
                        self.load_images()
                    }
                    Err(error) => {
                        self.error = Some(ErrorNotice::new(error, None));
                        Task::none()
                    }
                }
            }
            Message::OpenImage(path) => {
                if let Err(err) = self.opener.open_link(&path.to_string_lossy()) {
                    self.error = Some(ErrorNotice::new(
                        format!("Couldn't open {}: {err}", path.display()),
                        Some(Message::OpenImage(path)),
                    ));
                }
                Task::none()
            }
            Message::CopyImagePath(path) => iced::clipboard::write(path.display().to_string()),
            Message::CopyImageUrl(url) => iced::clipboard::write(url),
            Message::CopyImage(handle) => copy_image(handle),
            Message::ImageCopied(Ok(())) => self.notify_expiring(
                NotificationKind::Success,
                "Copied image to clipboard.",
                QUICK_TOAST_DURATION,
            ),
            Message::ImageCopied(Err(error)) => {
                self.error = Some(ErrorNotice::new(
                    format!("Couldn't copy the image: {error}"),
                    None,
                ));
                Task::none()
            }
            Message::ReloadImage(target) => self.reload_image(target),
            Message::ReloadAllImages => {
                let (pending, remote_pending) = self.images.force_reload_all();
                Task::batch(
                    pending
                        .into_iter()
                        .map(load_one)
                        .chain(remote_pending.into_iter().map(load_remote)),
                )
            }
            Message::ImagePreviewLoaded(path, result) => {
                if let Some(preview) = &mut self.image_preview
                    && preview.path == path
                {
                    preview.state = match result {
                        Ok(loaded) => crate::ui::images::ImagePreviewState::Ready(loaded),
                        Err(reason) => crate::ui::images::ImagePreviewState::Failed(reason),
                    };
                }
                Task::none()
            }
            _ => unreachable!("image messages are routed by State::update"),
        }
    }

    fn reload_image(&mut self, target: ImageTarget) -> Task<Message> {
        match target {
            ImageTarget::Local(path) => match self.images.force_reload_local(&path) {
                Some(pending) => load_one(pending),
                None => Task::none(),
            },
            ImageTarget::Remote(url) => {
                if let Some(dir) = remote_images::cache_dir() {
                    remote_images::forget(&dir, &url);
                }
                if self.images.force_reload_remote(&url) {
                    load_remote(url)
                } else {
                    Task::none()
                }
            }
        }
    }

    /// Shows `path` in the dedicated nav image-preview pane (STORY-054) instead of trying to
    /// open it as a document, and starts its decode off the UI thread.
    pub(crate) fn open_image_preview(&mut self, path: PathBuf) -> Task<Message> {
        self.image_preview = Some(crate::ui::images::ImagePreview {
            path: path.clone(),
            state: crate::ui::images::ImagePreviewState::Loading,
        });
        load_image_preview(path)
    }

    /// Deletes the on-disk remote-image cache and refetches whatever's currently showing,
    /// without re-asking documents that had already been allowed to load remote images.
    pub(crate) fn clear_image_cache(&mut self) -> Task<Message> {
        if let Some(dir) = remote_images::cache_dir()
            && let Err(error) = std::fs::remove_dir_all(&dir)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            self.error = Some(ErrorNotice::new(
                format!("Couldn't clear the image cache: {error}"),
                Some(Message::MenuAction(
                    crate::actions::MenuAction::ClearImageCache,
                )),
            ));
            return Task::none();
        }
        self.error = None;
        self.images.clear_remote_slots();
        Task::batch([
            self.notify_expiring(
                NotificationKind::Success,
                "Image cache cleared.",
                QUICK_TOAST_DURATION,
            ),
            self.load_images(),
        ])
    }
}

pub(crate) fn decoded_to_loaded(decoded: Decoded) -> Loaded {
    match decoded {
        Decoded::Raster {
            width,
            height,
            rgba,
        } => Loaded::Raster(image::Handle::from_rgba(width, height, rgba)),
        Decoded::Svg(bytes) => Loaded::Svg(svg::Handle::from_memory(bytes)),
    }
}

fn load_one(PendingLoad { path, mtime }: PendingLoad) -> Task<Message> {
    Task::perform(
        {
            let path = path.clone();
            async move {
                tokio::task::spawn_blocking(move || {
                    images::decode(&path)
                        .map(decoded_to_loaded)
                        .map_err(|error| error.to_string())
                })
                .await
                .unwrap_or_else(|error| Err(error.to_string()))
            }
        },
        move |result| Message::ImageLoaded(path.clone(), mtime, result),
    )
}

/// Decodes a nav-selected image for the dedicated preview pane (STORY-054), off the UI thread
/// through the same `domain::images::decode` + size/dimension caps every other image load uses.
fn load_image_preview(path: PathBuf) -> Task<Message> {
    Task::perform(
        {
            let path = path.clone();
            async move {
                tokio::task::spawn_blocking(move || {
                    images::decode(&path)
                        .map(decoded_to_loaded)
                        .map_err(|error| error.to_string())
                })
                .await
                .unwrap_or_else(|error| Err(error.to_string()))
            }
        },
        move |result| Message::ImagePreviewLoaded(path.clone(), result),
    )
}

/// Writes a decoded bitmap (an image's own, or a rendered diagram's) to the system clipboard,
/// off the UI thread — `domain::clipboard_image` talks to the OS clipboard synchronously.
/// `handle` is always the `Rgba` variant here: every caller decodes through `decoded_to_loaded`
/// or `app::update::diagrams::decoded_to_handle`, both of which only ever build that variant.
fn copy_image(handle: image::Handle) -> Task<Message> {
    let image::Handle::Rgba {
        width,
        height,
        pixels,
        ..
    } = handle
    else {
        return Task::none();
    };
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                crate::domain::clipboard_image::write(width, height, &pixels)
            })
            .await
            .unwrap_or_else(|error| Err(error.to_string()))
        },
        Message::ImageCopied,
    )
}

fn load_remote(url: String) -> Task<Message> {
    Task::perform(
        {
            let url = url.clone();
            async move {
                tokio::task::spawn_blocking(move || {
                    let cache_dir = remote_images::cache_dir();
                    remote_images::fetch(&url, cache_dir.as_deref())
                        .map(decoded_to_loaded)
                        .map_err(|error| error.to_string())
                })
                .await
                .unwrap_or_else(|error| Err(error.to_string()))
            }
        },
        move |result| Message::RemoteImageLoaded(url.clone(), result),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clearing_the_image_cache_pops_a_success_toast() {
        let mut state = State::blank();
        let _ = state.clear_image_cache();
        assert_eq!(state.notifications.len(), 1);
        assert!(matches!(
            state.notifications[0].kind,
            NotificationKind::Success
        ));
        assert_eq!(
            state.notifications[0].title_text.text(),
            "Image cache cleared."
        );
    }
}
