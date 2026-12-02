---
id: TASK-026
title: >-
  build(release): signing, notarization, universal build and release workflow
  (gitea #56)
status: To Do
assignee: []
created_date: '2026-12-02T12:32:00Z'
updated_date: '2026-12-02T16:57:28Z'
labels:
  - Kind/Feature
  - Priority/High
  - Status/Blocked
dependencies: []
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#56.

Part of #49. Turns the tagged source into downloadable, trusted releases.

- [ ] **Developer ID signing and notarization** for the macOS `.dmg`. Needs an Apple Developer account (Developer ID Application certificate, notarytool credentials). `scripts/bundle-macos.sh` already signs with `CODESIGN_IDENTITY` and enables the hardened runtime; run `xcrun notarytool submit ... --wait` and `xcrun stapler staple` (steps are in the script's header).
- [ ] **Universal macOS binary** (arm64 + x86_64): build both targets and combine with `lipo`; the script currently builds only the host architecture or one `TARGET`.
- [ ] **Tag-triggered release workflow** that builds the macOS `.dmg`, the Linux package and SHA-256 checksums, and attaches them to the release. Keep signing secrets in CI secrets, never in the repo.
- [ ] **Release process**: `git cliff -o CHANGELOG.md --tag v0.1.0`, bump the version, tag `v0.1.0`, publish notes. Decide whether Windows is claimed (it is untested; the README says so).
- [ ] Record the bundle identifier decision (`com.sageleafsystems.markdown-preview`) and the final product name (see the launch issue) before the first signed build, since both are hard to change afterwards.

Blocked on: an Apple Developer account, and a forge with CI runners (see the launch-setup issue).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 macOS .dmg is signed with a Developer ID and successfully notarized
- [ ] #2 Release build produces a universal (arm64+x86_64) macOS binary
- [ ] #3 A tag-triggered CI workflow builds macOS .dmg, Linux package, and checksums and attaches them to the GitHub/Gitea release
- [ ] #4 Bundle identifier and final product name are recorded before the first signed build
<!-- AC:END -->
