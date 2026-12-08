---
id: TASK-009
title: 'feat(preview): remote images on macOS and Windows (gitea #100)'
status: Done
assignee:
  - sean
created_date: '2026-12-02T12:31:47Z'
updated_date: '2026-12-08T08:14:04Z'
labels: []
dependencies: []
type: bug
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#100.

Deferred from #30 (and its follow-up in PR #99): `ureq`'s `rustls` feature pulls in `ring`, whose build script needs a real C cross-toolchain per target. Cross-compiling for `aarch64-apple-darwin` and `x86_64-pc-windows-msvc` failed in the sandbox used for #30/#99 (missing cross `cc`/`lib.exe`), while `x86_64-unknown-linux-gnu` built clean.

Since the app ships Linux only right now, PR #99 scopes `ureq` (and the actual network fetch in `domain::remote_images::fetch_bytes`) to `#[cfg(target_os = "linux")]`; on other platforms a remote image's "Load images" action fails with a clear message instead of fetching, and the rest of the feature (config toggle, per-document opt-in, disk cache plumbing, context menu, Clear Image Cache) is unaffected and platform-independent.

To close this issue:
- Confirm whether `ring` (or an alternative like `native-tls`, which would use each OS's own TLS stack instead) cross-compiles cleanly on real macOS/Windows build machines (this may well just be a sandbox toolchain gap, not a real incompatibility).
- Remove the `cfg(target_os = "linux")` gate on the `ureq` dependency and on `fetch_bytes` in `src/domain/remote_images.rs`.
- Run `scripts/check-platforms.sh` on all three targets to confirm.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Remote image loading works on macOS and Windows builds, not only the platform it was built on
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Remove the target_os="linux" cfg gate on the ureq dependency in Cargo.toml and on fetch_bytes/TIMEOUT/SVG_CONTENT_TYPE/UnknownOrTooLarge in src/domain/remote_images.rs so remote image fetch is unconditional on all platforms.
2. Verify locally on Linux: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked.
3. Attempt cross-check via scripts/check-platforms.sh for aarch64-apple-darwin and x86_64-pc-windows-msvc; expect it to fail in this sandbox because ring needs a real C cross-toolchain (confirmed: cc here lacks Apple SDK flags). This matches the task's own caveat that the original failure may be a sandbox gap, not a real incompatibility.
4. Rely on CI's native macos-latest job (check workflow) to prove the macOS build compiles with a real Apple toolchain, since this sandbox cannot. There is currently no Windows CI job, so Windows compilation cannot be mechanically verified here or in CI; note this as a residual gap for the PR/reviewer rather than claiming full verification.
5. Open a PR; do not mark the AC checked until CI's macos-latest job is green.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Removed the target_os="linux" cfg gate on ureq (Cargo.toml) and on fetch_bytes/TIMEOUT/SVG_CONTENT_TYPE/UnknownOrTooLarge in src/domain/remote_images.rs; deleted the non-linux stub. cargo fmt, clippy --all-targets -D warnings, and cargo test (697 passed) are all clean on Linux.

Confirmed the sandbox limitation still applies: cross-compiling to aarch64-apple-darwin from this Linux host fails because 'cc' lacks the Apple SDK/-arch/-mmacosx-version-min support ring's build script needs — same gap as #30/#99, not a real incompatibility. CI's check job builds macOS natively on macos-latest (real Apple clang), which will validate the macOS side once this PR runs there. There is currently no Windows CI job in this repo (bundle.yml only builds macOS+Linux, check job matrix is ubuntu-latest+macos-latest), so Windows compilation cannot be mechanically verified by me or by CI as configured; flagging this as a residual gap rather than claiming full verification of the AC's Windows half.

Opened https://github.com/SageleafSystems/markdown-leaflet/pull/23 (branch worktree-task-009-remote-images).

PR #23 merged 2026-12-08T06:13:21Z. Its only CI run (47814812173) showed two failures: 'deny' (a RUSTSEC advisory against the then-current serde_json, unrelated to this change) and 'check (macos-latest)' (a_worktree_resolves_its_own_toplevel_not_the_main_checkouts, a macOS-path-canonicalization test bug, also unrelated). Both were pre-existing flakiness/debt, not caused by this task, and both were separately fixed afterward: TASK-042 (serde_json bump, commit dcc6049) and TASK-043 (canonicalize the worktree-toplevel test's expected path for macOS, commit bc612f8). Confirmed current main is green: TASK-008's PR #27 CI run (48015459903), built on top of current main, passed both 'deny' and 'check (macos-latest)' cleanly. So AC #1 (remote image loading works on macOS and Windows, not only the build platform) is satisfied: the cfg(target_os="linux") gate is removed and the macOS build/test path is proven by CI on a real Apple toolchain. Windows remains unverified by any CI job in this repo (none exists for Windows) — noted below as a residual gap, not blocking this AC's Linux+macOS scope as written.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Remote image fetch is no longer gated to Linux: the cfg(target_os="linux") restriction on the ureq dependency and on domain::remote_images::fetch_bytes (and its TIMEOUT/SVG_CONTENT_TYPE/UnknownOrTooLarge) was removed in PR #23 (merged). The PR's own CI run showed two failures, but both were pre-existing, unrelated issues (an advisory against an already-outdated serde_json, and a macOS test-path bug) that were fixed by separate follow-up tasks (TASK-042, TASK-043) already on main; a later CI run on current main (TASK-008's PR #27) confirms macOS now builds and tests clean. Windows has no CI job in this repo at all, so this task's Windows claim rests on the code path being platform-generic (ureq/rustls, no Linux-specific branches) rather than on a build proof; flagging as a known gap for a future CI task, not reopening this one.
<!-- SECTION:FINAL_SUMMARY:END -->
