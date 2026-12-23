// SPDX-License-Identifier: GPL-3.0-or-later
//! Starting and finishing nav-row thumbnail decodes off the UI thread (STORY-054), bounded by
//! `ui::thumbnails::ThumbnailStore` to a few concurrent decodes.

use crate::app::{Message, State};
use crate::domain::images;
use crate::ui::images::PendingLoad;
use iced::Task;
use std::path::PathBuf;

impl State {
    /// Syncs the thumbnail store to the image files the nav currently lists, starting decodes
    /// for newly-seen (or changed) files up to the concurrency cap.
    pub(crate) fn start_thumbnails(&mut self, image_files: Vec<PathBuf>) -> Task<Message> {
        let to_start = self.thumbnails.sync(&image_files);
        Task::batch(to_start.into_iter().map(load_thumbnail))
    }

    pub(crate) fn update_thumbnails(&mut self, message: Message) -> Task<Message> {
        let Message::ThumbnailLoaded(path, mtime, result) = message else {
            unreachable!("thumbnail messages are routed by State::update");
        };
        match self.thumbnails.finish(&path, mtime, result) {
            Some(next) => load_thumbnail(next),
            None => Task::none(),
        }
    }
}

fn load_thumbnail(PendingLoad { path, mtime }: PendingLoad) -> Task<Message> {
    Task::perform(
        {
            let path = path.clone();
            async move {
                tokio::task::spawn_blocking(move || {
                    images::decode_thumbnail(&path)
                        .map(crate::app::update::images::decoded_to_loaded)
                        .map_err(|error| error.to_string())
                })
                .await
                .unwrap_or_else(|error| Err(error.to_string()))
            }
        },
        move |result| Message::ThumbnailLoaded(path.clone(), mtime, result),
    )
}
