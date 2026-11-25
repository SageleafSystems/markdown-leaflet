// SPDX-License-Identifier: GPL-3.0-or-later
//! Process lifecycle for the detached launcher (issue #83 Milestone 2): spawning a detached
//! window process and the readiness handshake that makes `spawn_detached` wait for it to
//! actually start, not merely to have been spawned.

pub mod launcher;
mod mode;
pub mod readiness;

pub use launcher::{Report, spawn_detached};
pub use mode::{Mode, detached_child_args};
