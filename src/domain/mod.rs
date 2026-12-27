// SPDX-License-Identifier: GPL-3.0-or-later
//! Rules that run without an `iced` window: documents, folders, scanning, and recents.
//! `document` and `outline` use `iced::widget::markdown` item types by decision.

pub mod archive;
pub mod block_lines;
pub mod cli;
pub mod clipboard_image;
pub mod create;
pub mod diagrams;
pub mod document;
pub mod edit;
pub mod editors;
pub mod find;
pub mod focus;
pub mod folder;
pub mod frontmatter;
pub mod git;
pub mod git_clients;
pub mod git_mock;
pub mod history;
pub mod images;
pub mod keymap;
pub mod links;
pub mod minimap;
pub mod nav_git_status;
pub mod outline;
pub mod paragraph;
pub mod path_label;
pub mod print;
pub mod raster;
pub mod recent;
pub mod remote_images;
pub mod selection;
pub mod stats;
pub mod tasks;
pub mod walk;
pub mod workspace;
