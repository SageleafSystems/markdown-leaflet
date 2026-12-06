---
id: TASK-039
title: >-
  feat(ui): status-reactive color wash + visual differentiation for the git
  status card
status: Done
assignee:
  - sean
created_date: '2026-12-06T13:31:11Z'
updated_date: '2026-12-06T13:34:13Z'
labels: []
dependencies: []
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-036/TASK-037: iterate on the git status card's visual design, per the user's ask
to "add shaders and differentiation in the UI design."

Clarified scope (via AskUserQuestion):
- "Shaders" = a status-reactive color wash: a subtle background/border tint that shifts with git
  state, using existing solid-color styling (no literal GPU shader widget, no new gradient
  system).
- "Differentiation" = both (a) give the git card its own visual identity distinct from the file
  nav card beside it (today both use the same plain accent_card ring), and (b) make clean / dirty
  / diverged / conflicted states look visually distinct from each other, beyond today's icon+count
  treatment. Hover/active-vs-idle differentiation was explicitly NOT requested.

Implementation: a new `theme::status_card(appearance, CardTint)` style (border, gradient fill and
glow all lean toward a `CardTint { color, strength }`), applied only to the git footer's card via
a new `CardSkin` enum in `gutters.rs::ring_card` (the nav card keeps today's `accent_card`
unchanged). `git_footer.rs` maps git state to a tint: conflicted -> danger (strength 1.0), dirty
(staged/unstaged/untracked) -> warning (0.8), diverged-only (ahead/behind) -> accent (0.65), clean
-> accent at a calm baseline (0.45) so the card always carries a little identity even at rest.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The git status card renders with its own styling distinct from the file nav card's plain accent ring, even in the fully clean/synced state -- the two cards no longer look like identical twins
- [x] #2 The card's border/fill/glow lean toward a color tied to git state: danger-leaning when there's a conflict, warning-leaning when the tree has uncommitted (staged/unstaged/untracked) changes, accent-leaning (calmer) when only ahead/behind of upstream, and a quiet baseline accent lean when clean and synced -- each state visually distinguishable from the others
- [x] #3 Conflicted outranks dirty outranks diverged-only when more than one is true at once (e.g. conflicted and dirty together reads as conflicted)
- [x] #4 No hover/active-vs-idle styling was added -- this is a state-only visual change
- [x] #5 cargo build, cargo test, cargo clippy --all-targets -- -D warnings and cargo fmt -- --check all pass; verified visually via headless screenshots across clean, dirty (mixed), diverged (ahead), and conflicted presets
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add theme::CardTint + theme::status_card(appearance, tint): border/fill/glow lean toward tint.color by tint.strength, same CARD_RADIUS/CARD_BORDER as accent_card so it stays a sibling of the nav card in shape.
2. Add CardSkin enum in gutters.rs::ring_card (Accent | Status(CardTint)); Status skin skips the ring/inner split and paints border+gradient+glow in one container via status_card.
3. Change gutter_card's footer param to Option<(Element, CardTint)>; nav card keeps CardSkin::Accent, footer card uses CardSkin::Status(tint).
4. git_footer.rs: map git state to a CardTint -- conflicted>0 -> danger/1.0, dirty (staged/unstaged/untracked)>0 -> warning/0.8, ahead/behind>0 -> accent/0.65, clean -> accent/0.45 baseline. Thread the tint through folder_sidebars/folder_overlays (type alias GitFooter<'a> for clippy's type-complexity lint).
5. cargo build/test/clippy/fmt, then verify visually via Xvfb screenshots across clean/mixed/ahead/conflicted presets; retune STATUS_BORDER_MIX/STATUS_FILL_MIX/STATUS_GLOW_ALPHA and the per-state strengths if the wash reads too faint or too loud.
6. Finalize: check ACs, write final summary, mark Done.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified visually via headless Xvfb screenshots across clean, mixed (dirty), ahead (diverged), and conflicted presets. In the Harbor (default teal) theme the accent color sits close to the background hue, so the clean/diverged baseline wash is intentionally subtle (a whisper of identity, not a shout); the warning/danger washes for dirty/conflicted contrast much more clearly since those hues differ from the ambient palette. This is consistent with the design intent: calm states stay calm, actionable states stand out.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added theme::status_card/CardTint and a CardSkin enum in gutters.rs::ring_card so the git status card paints its own state-reactive border/fill/glow instead of reusing the nav card's plain accent_card ring. git_footer.rs maps git status to a tint: conflicted -> danger (strength 1.0), dirty -> warning (0.8), diverged-only -> accent (0.65), clean/synced -> accent baseline (0.45) so the card always carries a bit of its own identity. Same corner radius/border width as the nav card, so the two still read as siblings in one card system, just no longer visual twins. Verified: cargo build/test(684 passed)/clippy -D warnings/fmt all clean, fixtures untouched, and the wash confirmed visually across all four states via Xvfb screenshots.
<!-- SECTION:FINAL_SUMMARY:END -->
