---
id: TASK-009
title: 'feat(preview): remote images on macOS and Windows (gitea #100)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:47Z'
updated_date: '2026-12-02T16:57:26Z'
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
- [ ] #1 Remote image loading works on macOS and Windows builds, not only the platform it was built on
<!-- AC:END -->
