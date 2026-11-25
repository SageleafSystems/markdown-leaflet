// SPDX-License-Identifier: GPL-3.0-or-later
//! Process launch mode: run attached to the terminal, or detach into a new session
//! (`--foreground`/`--detached`, issue #83 §5). `domain::cli::parse` resolves the flags into a
//! `Mode` and wraps the result in `Invocation::Run`/`Detach`; this module owns what the mode
//! itself means for the process that acts on it: the argv a detached parent passes to the child
//! it spawns.

use crate::domain::cli::Launch;
use crate::logging::LogOptions;
use std::ffi::OsString;

/// Explicit execution mode, before the debug/release default is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Foreground,
    Detached,
}

/// The arguments a detached parent passes to the child it spawns: the hidden child marker, the
/// logging flags the user asked for (so the child's logs honor them too), then the launch
/// itself. Never recurses into another `Detach` — the child marker always parses to `Run`.
pub fn detached_child_args(launch: &Launch, log: &LogOptions) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["--__ml-child".into()];
    args.extend(log.to_args());
    args.extend(launch.to_args());
    args
}
