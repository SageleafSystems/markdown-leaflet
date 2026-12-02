---
id: TASK-008
title: >-
  feat(dx): instrument remaining subsystems and add size-based log rotation
  (gitea #120)
status: To Do
assignee: []
created_date: '2026-12-02T12:31:46Z'
updated_date: '2026-12-02T16:57:26Z'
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
- [ ] #1 Remaining subsystems emit structured log instrumentation consistent with #83's foundation
- [ ] #2 Log files rotate based on size
<!-- AC:END -->
