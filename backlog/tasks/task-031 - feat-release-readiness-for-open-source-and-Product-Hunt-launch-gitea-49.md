---
id: TASK-031
title: 'feat: release readiness for open source and Product Hunt launch (gitea #49)'
status: To Do
assignee: []
created_date: '2026-12-02T12:32:17Z'
updated_date: '2026-12-02T16:57:28Z'
labels:
  - Kind/Feature
  - Priority/High
dependencies:
  - TASK-026
  - TASK-027
  - TASK-028
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#49.

Umbrella for getting this repo open sourced for Sageleaf Systems and launched on Product Hunt. Review dated 2026-11-14 on `main` at c243416; updated 2026-11-15. Work is tracked in the linked issues; this one closes when they do.

## Done
- Audit and code-review fixes: all of #51 and #50 are done and closed (the leftovers that need decisions moved to #58 and #44).
- Public snapshot script now publishes by denylist; a fresh export builds and passes its tests; `.claude/` untracked.
- macOS native menu bar verified working on macOS 26.6 (#52).
- macOS `.app` with `.icns` and a `.dmg`, built and checked in CI (#22).
- Finder open-file support: double-click, Open With, Dock drop (#53).
- `cargo test` no longer overwrites the real Recent list (#54).
- External Markdown link dialog and remembered choice (#32), verified on macOS.

## Remaining
| Area | Issue |
| --- | --- |
| Security and code-quality leftovers | #51, #50 (both closed) |
| Linux package and icon | #55 |
| Signing, notarization, universal build, release workflow | #56 (blocked on an Apple Developer account) |
| Display verification and screenshots | #57 |
| Forge, history, secret scan, repo setup, cleanup | #58 (needs maintainer decisions) |
| Name, Product Hunt kit, landing page | #59 |
| User-visible gaps worth fixing first | #32 (external link dialog: done and verified), #29 (images in paragraphs and badge rows), #45 (keyboard-activatable dialog buttons) |
| Broader refactor | #44 |

## Suggested order
1. #58 decisions (forge, history, name), since they gate everything public.
2. #51 and #50 leftovers; #32.
3. #57 display verification on macOS, then Linux; #55.
4. #56 once the Apple account exists; first CI run on the public forge.
5. #59 kit, then tag `v0.1.0`, then launch about a week later.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Signing/notarization/release workflow (#56), display verification (#57), publication decisions (#58), and the Product Hunt kit (#59) are all done
- [ ] #2 v0.1.0 is tagged and a working release is published
<!-- AC:END -->
