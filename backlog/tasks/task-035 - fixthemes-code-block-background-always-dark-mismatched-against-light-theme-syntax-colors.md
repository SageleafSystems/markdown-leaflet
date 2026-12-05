---
id: TASK-035
title: >-
  fix(themes): code block background always dark, mismatched against light-theme
  syntax colors
status: Done
assignee:
  - sean@gravener.net
created_date: '2026-12-03T20:10:13Z'
updated_date: '2026-12-05T10:16:54Z'
labels: []
dependencies: []
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reported in gitea #138: in a light theme, code blocks (and the image loading/blocked placeholders, which reuse the same style) look too dark and the syntax-highlighted text has too much contrast against the panel behind it. iced's markdown::Catalog::code_block() for iced::Theme always returns a fixed dark container style regardless of the app's own light/dark appearance, so the panel stays dark even while ui::syntax picks a light-appropriate highlighter theme (InspiredGitHub) for the text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A code block's background and border use the app's own appearance colors (matching the panel it sits in), not iced's fixed dark default, in every theme
- [x] #2 In a light theme, code block text keeps adequate but not excessive contrast against its background
- [x] #3 The image loading/blocked placeholders, which reuse the same container style, are also appearance-matched
- [x] #4 cargo fmt, clippy -D warnings, and cargo test all pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add theme::code_block(appearance) in src/ui/theme.rs, mirroring the existing recessed-panel style (dialog_well/mini_nav_panel): surface_alt background, faint border, small radius, appearance-matched text color.
2. Replace the 4 uses of <iced::Theme as markdown::Catalog>::code_block() in src/ui/find_viewer.rs (code_block + the 3 image-placeholder panels) with .style matched to self.appearance.
3. cargo fmt, clippy -D warnings, cargo test.
4. 'audit all colors and add shaders' from the issue is broader than this concrete bug; flagged to the user as separate follow-up rather than silently expanded into this task.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
theme::code_block() added (surface_alt bg, 0.5-alpha border, radius 4). Updated all 4 call sites in find_viewer.rs (code_block and the 3 image placeholder panels share the same container style). cargo fmt/clippy(-D warnings)/test all pass.

User confirmed light-theme code block background/contrast and placeholder styling verified on real desktop session.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added theme::code_block(appearance) matching the app's surface_alt/border colors in place of iced's fixed-dark default; applied to the code block and the 3 image-placeholder panels that share its style. All 4 ACs verified (visual contrast confirmed by user on a real desktop session). cargo fmt/clippy/test clean (621 tests).
<!-- SECTION:FINAL_SUMMARY:END -->
