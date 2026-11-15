// SPDX-License-Identifier: GPL-3.0-or-later
//! Helpers shared by unit tests.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

static NEXT: AtomicU32 = AtomicU32::new(0);

/// A new, empty folder under the system temp directory. Its name is unique to this process and
/// call, so parallel tests and other users' leftovers cannot collide with it or pre-create it.
/// Tests remove it when they finish; a failed test may leave it behind in the temp directory.
pub(crate) fn scratch_dir(prefix: &str) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("mdp-{prefix}-{}-{n}", std::process::id()));
    // `create_dir` (not `_all`) fails if the name already exists, rather than adopting it.
    std::fs::create_dir(&dir).expect("create a unique scratch folder");
    dir
}
