---
id: TASK-008
title: >-
  feat(dx): instrument remaining subsystems and add size-based log rotation
  (gitea #120)
status: Done
assignee: []
created_date: '2026-12-02T12:31:46Z'
updated_date: '2026-12-08T07:54:00Z'
labels: []
dependencies: []
type: enhancement
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#120.

Follow-up to #83, which landed Milestones 1+2 (logging foundation + detached launcher) plus `app`/`cli`/`fs` instrumentation at main.rs/command.rs/app/mod.rs/the open+reload paths. Scoped out of that PR, per its own plan:

## Full subsystem instrumentation (issue #83 Milestone 3 / §7)

Add contextual `tracing` events to the subsystems #83's table lists that weren't touched: `watcher` (watch init, external changes, watcher failures), `render` (parse failures, render duration, unsupported syntax), `git` (repository detection, branch/status failures), `api` (connection failures, retries, recovery — `domain::remote_images`/the ureq-backed fetch path). `ui` beyond what already exists is in scope too, but per #83's own guidance, don't add an INFO log for every UI event, keystroke, or render operation — DEBUG/TRACE for anything high-frequency.

## Size-based log rotation (issue #83 Milestone 4 / §4.1)

`src/logging/rotation.rs` currently rotates daily (via `tracing_appender::rolling::Rotation::DAILY`) with a 7-day age-based prune and a `max_log_files` count backstop. The issue also asks for "rotate daily **or when a file reaches 10 MB**" — `tracing_appender` has no size-rotation backend, so this needs either a custom `Write` wrapper that checks size per write and rolls over, or a different backend. Not attempted in #83 to keep that PR's scope to what its own plan committed to.

## Also noted, not addressed

- Logs currently include third-party crates' own `tracing`/`log` output at `INFO` (observed from `wgpu` during manual verification of #83) with no `context` field, which could be noisy alongside this app's own events. Worth a default `EnvFilter` directive scoping third-party targets down (e.g. `info,wgpu=warn`) once real usage shows which crates are noisy.
- Single-instance behavior: #83 explicitly left this alone (no single-instance support exists today, and #83 didn't introduce it) — still a separate, undecided feature if wanted.

Refs #83
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Remaining subsystems emit structured log instrumentation consistent with #83's foundation
- [x] #2 Log files rotate based on size
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Size rotation: added SizeRotatingWriter (src/logging/rotation.rs), a hand-rolled Write impl replacing tracing_appender's RollingFileAppender (no size-rotation backend exists in tracing-appender 0.2.5). Rotates on calendar-day change or once the open file would exceed MAX_FILE_BYTES (10MB); within a day a size rotation bumps a sequence suffix (markdown-leaflet.<date>-<n>.log). Resumes an existing under-budget file by seeding tracked size from its length. Wired into rolling_file_writer in logging/mod.rs. Added 4 new tests (under-budget stays in one file, over-budget rotates, day-change resets sequence via a write_dated clock seam mirroring is_expired's now parameter, resuming an existing file appends not truncates) plus the 4 pre-existing rotation tests, all passing.

Subsystem instrumentation: added context="watcher" logs at app/update/files.rs::folder_scanned (folder-unavailable warn, files-changed debug) and domain/walk.rs::collect_markdown_files_into (unreadable-dir debug); context="render" at domain/document.rs::parse_markdown (parse duration/item-count debug) and app/update/files.rs::document_loaded's Err arm (couldn't-open-document warn); context="git" at app/update/git.rs's GitStatusLoaded/CommitGit/GitStageAll/GitUnstageAll Err arms and start_git_write_op's perform closure (logs the typed GitWriteError, before it's collapsed to a String, so classify()'s AuthenticationFailed/Conflict/Rejected/Network/Other kind is preserved in the log even though the UI only sees the rendered text); context="api" at domain/remote_images.rs::fetch wrapping fetch_bytes. ui needed nothing new per #83's own guidance against logging high-frequency UI events. Manually confirmed the render log actually emits (via a throwaway test with a real tracing_subscriber::fmt() writer, removed before commit) rather than trusting code presence alone.

Verification: cargo test (701/701 passing, no existing test's assertions touched, including folder_scanned's 'Folder is unavailable' message test and remote_images' size-limit test) and cargo clippy --all-targets (clean after fixing two lints clippy raised in the new SizeRotatingWriter: if-not-else and expect-used, both resolved with no behavior change).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Both ACs implemented. #2 (size-based rotation): replaced tracing_appender's daily-only RollingFileAppender with a hand-rolled SizeRotatingWriter that rotates on a day change or at 10MB, whichever comes first, with its own tests. #1 (remaining subsystem instrumentation): added context="watcher"/"render"/"git"/"api" tracing calls at the error and high-frequency points #83 deferred, following its established context-field convention, with no new error plumbing (every site already had a typed error in scope) and no change to user-facing error text. Verified with the full test suite (701/701), clippy (clean), and a manual confirmation that the new render log actually emits at runtime. No GUI smoke test was possible in this headless environment; the git/api/watcher log sites were verified by reading the call paths and confirming the error values were already available, not by exercising them live.
<!-- SECTION:FINAL_SUMMARY:END -->
