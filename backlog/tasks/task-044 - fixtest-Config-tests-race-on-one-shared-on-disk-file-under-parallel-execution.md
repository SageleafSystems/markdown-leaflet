---
id: TASK-044
title: >-
  fix(test): Config tests race on one shared on-disk file under parallel
  execution
status: To Do
assignee: []
created_date: '2026-12-08T07:01:29Z'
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
- [ ] #1 Config-touching tests no longer share one fixed on-disk path across parallel test threads (e.g. a per-test-unique path, following the same pattern domain::git::tests::TempDir already uses, or explicit serialization of the config-touching tests)
- [ ] #2 cargo test --locked passes reliably run after run with default (parallel) test execution; no regression to existing Config test coverage
- [ ] #3 The fix doesn't reintroduce a new file per CI run (the original comment's intent — avoiding directory buildup — still holds, e.g. by cleaning up per-test dirs or keeping one shared parent dir with per-test files/subdirs)
<!-- AC:END -->
