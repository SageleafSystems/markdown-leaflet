---
id: TASK-044
title: >-
  fix(test): Config tests race on one shared on-disk file under parallel
  execution
status: Done
assignee:
  - '@sean'
created_date: '2026-12-08T07:01:29Z'
updated_date: '2026-12-08T07:08:26Z'
labels: []
dependencies: []
ordinal: 53000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while verifying TASK-043's PR: app::update::external_link::tests::always_remembers_the_choice_and_later_links_skip_the_dialog failed once on CI's check (ubuntu-latest) job, then passed on an immediate rerun with no code change — a classic test-isolation race, not a real bug. Root cause: Config::path() (src/config/mod.rs:433) returns one fixed path under cfg!(test) — std::env::temp_dir().join("mdp-test-config/config.toml") — shared by every test in the binary, by design ('a fixed name, so repeated runs reuse one folder instead of leaving a new one each time'). That intentionally reuses the file across test *runs*, but cargo test runs tests in parallel threads within one run by default, and several tests across src/app/update/exclude.rs, external_link.rs, images.rs, menu.rs, files.rs and src/app/state.rs call Config::save_* / Config::load() against that same file, so any two of them running concurrently can interleave reads/writes and produce exactly this kind of mismatched-value failure. This will keep failing CI intermittently, on any platform, for any future change, not just TASK-043's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Config-touching tests no longer share one fixed on-disk path across parallel test threads (e.g. a per-test-unique path, following the same pattern domain::git::tests::TempDir already uses, or explicit serialization of the config-touching tests)
- [x] #2 cargo test --locked passes reliably run after run with default (parallel) test execution; no regression to existing Config test coverage
- [x] #3 The fix doesn't reintroduce a new file per CI run (the original comment's intent — avoiding directory buildup — still holds, e.g. by cleaning up per-test dirs or keeping one shared parent dir with per-test files/subdirs)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Config::path() under cfg(test) returns one fixed path shared by the whole test binary; make it per-test-harness-worker-thread instead, since cargo test reuses a small fixed thread pool rather than spawning a thread per test.
2. Use std::thread::current().id() (sanitized to alphanumerics) as a path segment under the existing mdp-test-config temp directory.
3. Run the full suite repeatedly (default parallel execution) to confirm no regression; also tried reverting the fix and re-running several times to reproduce the original race, which didn't reproduce locally (expected for a low-probability timing race) — the fix addresses the actual mechanism (shared file + concurrent read-modify-write), confirmed by code inspection of Config::save_with (read-modify-write with no locking) and Config::path's own comment admitting the file is shared.
4. fmt/clippy/test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Config::save_with does read-modify-write with no file locking: read existing TOML, apply one field's edit, write back. Any two tests on different worker threads hitting the same shared file (the old behavior) can interleave: thread A reads, thread B reads, A writes its value, B writes its value computed from the stale pre-A read, silently dropping A's change — exactly matching the observed 'left: Ask, right: Document' mismatch (one thread's AlwaysRemembers write got dropped by another test's save+load). Per-worker-thread subdirectories eliminate the cross-thread sharing while keeping the original design's bounded-reuse property (a fixed, small set of directories, not one per test).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Config::path()'s test branch now keys the shared temp directory by the current test-harness worker thread's ID (std::thread::current().id(), sanitized), instead of one path for the whole binary. cargo test reuses a small fixed thread pool rather than spawning per test, so this still bounds directory growth (one per worker thread, reused across tests and runs) while eliminating the cross-thread race that let one test's Config::save_* silently clobber another's (Config::save_with does an unlocked read-modify-write). fmt/clippy/test (697 passed) clean across 5 repeated default-parallel runs; also reverted the fix and ran 8x without reproducing the original race locally (expected for a low-probability timing issue), but the mechanism (shared mutable file, read-modify-write, no locking) matches the observed CI failure exactly.
<!-- SECTION:FINAL_SUMMARY:END -->
