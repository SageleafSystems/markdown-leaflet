# S2 — Engineer Rust changes

Apply the project standards in `AGENTS.md`; its `S1`–`S15` rule IDs are engineering standards, separate from this SOP number.

## Before editing

1. Trace the user action through `Message`, update, domain logic, effect, and view. Read `docs/ARCHITECTURE.md` for behavior changes and `docs/DESIGN.md` for interface changes.
2. Define the smallest public seam. Put filesystem, time, network, and platform calls at the edge; keep transitions and validation testable without a UI.
3. Check ownership before cloning or sharing. Borrow where a lifetime is clear; use `Arc` or locks only for actual shared ownership. Name the invariant before using `unsafe`.

## Implement and review

1. Represent distinct states with enums and domain types. Handle every variant deliberately. Avoid sentinel strings and boolean combinations that allow invalid states.
2. Return `Result` with context at I/O boundaries. Preserve path bytes with `Path` and `OsStr`; do not assume filesystem names are UTF-8.
3. Keep blocking work off the UI event loop. Give asynchronous results enough identity to reject stale completions after navigation or cancellation.
4. Keep `unsafe` scopes minimal. Document the safety invariant beside each block and test the safe interface around it. Measure before optimizing allocations or widening visibility.
5. Test behavior at public seams, including failure and cancellation paths. Run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. For platform-specific changes, run `scripts/check-platforms.sh`.
6. For visible behavior on Linux or macOS, capture a screenshot using `scripts/screenshot.sh` and record the manual steps and OS. Review the diff for accidental file moves, stale links, and unhandled errors.
