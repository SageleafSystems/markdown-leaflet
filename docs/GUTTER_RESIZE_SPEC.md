# Gutter resize interaction: implementation spec

Status: implemented. Issue #25 later moved the resize target from a 20 px column beside each card to a 10 px strip overlaid inside the card's inner edge, costing no layout width; the 20 px figures below are historical. Issue #6 later removed the centered grip box and the card-edge cue and dimmed the line to 30%; `DESIGN.md` describes the current visuals, and the grip and edge-cue details below are historical. The baseline below describes behavior before this iteration; verification results are recorded in `docs/MANUAL_TEST.md`.

## Goal

Make both desktop gutter dividers easier to acquire and drag, give each a clear centered grip, and let a near-miss drag settle on useful gutter widths without causing a surprise responsive layout change. Preserve the existing quiet orange edge cue and the current left Files / right Outline and Details structure.

## Baseline behavior and constraints

- `src/app.rs` renders a 6 px `mouse_area` for each divider. A 2 px orange line and the adjacent 1 px card edge appear on hover or drag. A global mouse subscription already tracks motion and release outside the divider.
- Both gutter widths are clamped to 180–480 px. Defaults are 260 px (Files) and 220 px (right gutter).
- Below 1120 px, or when the current widths leave under 420 px for the preview, only the active gutter is shown. Below 720 px, that gutter overlays the preview and the resize dividers are absent.
- `both_gutters_fit` includes divider widths in its width budget. The toolbar has separate 900 px and 560 px wrapping thresholds; gutter snapping must not change toolbar behavior.
- SVG icons are defined in `src/icons.rs`, tinted per appearance. The interface uses flat panels, 1 px borders, no panel shadows, and orange only for transient resize feedback.

## Interaction contract

### Hit zone and visual grip

1. Give each divider a **20 px wide full-height pointer target**. Center its visual elements inside the target. The full target, including empty space around the grip, must report the horizontal resize cursor and accept press, hover, and drag. Do not add a gap between the target and the adjacent card edge.
2. Keep the **2 px full-height orange line** and the **1 px adjacent card-edge cue** on hover or drag at their existing 48% tint. Only the edge next to the divider changes; the other card edges retain their ordinary border.
3. Place a vertically centered **18 × 44 px flat box** inside the target. Draw a small inline SVG grip in it: two short parallel vertical strokes, with rounded caps and the same 1.75 px stroke vocabulary as other app icons. Give the box a 1 px border and 6 px radius. Show the grip only while the zone is hovered or an active drag is in progress. On hover or drag, tint its border and icon with the existing translucent resize orange. Fade the grip, line, and adjacent edge in and out with a fast ease-in opacity transition. Use the same geometry in light and dark appearances. The box and SVG must be inside the divider's `mouse_area`, so crossing them never emits a spurious exit.
4. Pressing anywhere in the 20 px target starts a drag **without changing the width until the pointer moves**. Record the initial pointer x and initial gutter width, then apply horizontal pointer delta to that width: positive delta grows the left gutter; negative delta grows the right gutter. Continue tracking through the global subscription until left-button release, even after leaving the target. A zone-exit event must not cancel an active drag or hide its feedback.
5. Release clears the active state and applies the snap rule below. A release outside the divider works identically. Hidden and overlaid gutters show no grip or resize target.

### Snap widths

Use these shared, named width anchors in logical pixels: **180, 220, 260, 320, 400, 480**. They cover the existing minimum and maximum, both default widths, and two useful expanded widths. Let users set any intervening width by dragging.

- Snap **on release only**, never while the pointer moves. This keeps dragging continuous and avoids a sticky feeling around anchors.
- Snap to the nearest anchor only when the released width is **within 14 px** of it. A tie chooses the smaller anchor. Outside that radius, keep the exact released width. Do not show persistent snap guides or add animation.
- At widths **720 px and above**, an anchor is eligible only if it preserves at least **420 px of preview width** in the layout that is currently visible. When both gutters are visible, account for both card widths, their wells, and both 20 px targets; when one is visible, account for only that gutter and target. Do not let the snap itself switch from two gutters to one or make the preview smaller than 420 px. If the nearest anchor is ineligible, try the next-nearest anchor within the 14 px radius; otherwise retain the released width, clamped to the feasible range.
- Apply the same preview-width cap **during drag** at widths 720 px and above, so releasing cannot leave the preview squeezed below 420 px. At widths under 720 px, the overlay has no resize target; retain the stored width for when a wider layout returns.
- Keep the existing responsive thresholds of **1120 px** for the preferred two-gutter layout and **720 px** for overlay. Update the width-budget calculation for the wider targets. The snap anchors are gutter widths, not new window breakpoints. If a window resize changes which gutters fit, the current active-gutter rule still decides which panel remains visible.

Examples: a left gutter released at 252 px settles at its 260 px default; a right gutter released at 228 px settles at 220 px; a release at 350 px remains 350 px. Near 1120 px, a candidate such as 400 px must be rejected when it would consume the preview space needed alongside the other visible gutter.

## Implementation tasks

1. **Extract resize rules.** Put the shared anchors, snap radius, drag-delta calculation, and feasible-width calculation in small testable functions or a focused module. Make the width budget use the actual rendered well and target dimensions; avoid separate numbers that can drift. Add unit tests for nearest-anchor choice, free widths, both drag directions, minimum/maximum clamping, and rejection of a snap that would cross the 420 px preview limit or the two-gutter fit boundary.
2. **Update state transitions in `src/app.rs`.** Add or adjust `Message` variants as needed to capture pointer origin on press, update width from drag delta, and snap at release. `mouse_area::on_press` does not carry pointer coordinates, so use a pointer-aware divider widget or another reliable press-position path; do not infer the origin from the first drag move. Keep the rule in `State::update`; views should only render current state. Preserve global pointer tracking and the current hover/drag cue when the pointer leaves the target.
3. **Build the shared grip.** Add the SVG fragment to `src/icons.rs`; add the fading active box style to `src/theme.rs`; render the same 20 px target for left and right in `src/app.rs`. Verify the `mouse_area` covers the SVG and box. Keep the edge-only cue and card border behavior.
4. **Update design and architecture notes.** Revise `DESIGN.md` for the target, box, and snapping; revise `docs/ARCHITECTURE.md` for the resize state/rules and responsive width budget. Extend `docs/MANUAL_TEST.md` with grip hover, no-jump press, out-of-zone drag, snap, free width, both-gutter boundary, and light/dark checks.
5. **Verify and record.** Run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. On a real desktop, check both gutters at about 1400, 1120, 900, 720, and 600 px window widths, plus a width where adjusted gutters nearly consume the 420 px preview minimum. Record OS, steps, result, and any remaining visual limitation in `docs/MANUAL_TEST.md`. Commit with a conventional commit message; the commit log is the ledger for this iteration.

## Acceptance criteria

- A pointer can press anywhere in each 20 px divider and drag smoothly without an initial jump or losing the drag outside the target.
- The centered boxed SVG grip is hidden at rest, fades in orange with the existing edge cue during hover/drag, fades out on exit/release, and never interrupts pointer handling.
- Released widths within 14 px of an eligible anchor settle exactly on that anchor; other widths remain freely adjustable.
- A drag or snap cannot take a side-by-side preview below 420 px or make two visible gutters collapse solely because a snap widened one.
- The existing 1120/720 px layout modes, toolbar wrapping, tabs, and gutter reveal behavior still work in light and dark appearances.
