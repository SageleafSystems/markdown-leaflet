---
id: TASK-042
title: >-
  fix(deps): resolve RUSTSEC-2026-0649/0650 advisories against serde_json
  1.0.154
status: Done
assignee:
  - '@sean'
created_date: '2026-12-08T06:13:16Z'
updated_date: '2026-12-08T06:20:32Z'
labels: []
dependencies: []
references:
  - https://rustsec.org/advisories/RUSTSEC-2026-0649
  - https://rustsec.org/advisories/RUSTSEC-2026-0650
ordinal: 51000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while verifying TASK-009's PR: the 'deny' CI job fails cargo-deny's advisories check because serde_json 1.0.154 (pinned in Cargo.lock on main, not introduced by that PR) is now flagged by two freshly published RUSTSEC advisories — RUSTSEC-2026-0649 (RawValue deserialized from a Map skips JSON validation) and RUSTSEC-2026-0650 (parsing Value from untrusted input can overflow the stack). This will fail CI on main and every PR until resolved.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 cargo deny check advisories passes in CI with no ignored/unresolved serde_json advisories
- [x] #2 serde_json is upgraded past the advisories, or the advisories are confirmed not to apply to this crate's usage and explicitly ignored in deny.toml with a comment citing the RUSTSEC IDs and rationale
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. cargo update -p serde_json to pull in the fix for RUSTSEC-2026-0649/0650 (no direct dependency on serde_json; it's transitive via syntect and tracing-subscriber, so no Cargo.toml change needed).
2. Verify with cargo deny check advisories licenses sources that the serde_json advisories are gone.
3. Run cargo fmt --check, clippy --locked --all-targets -D warnings, cargo test --locked to confirm nothing else broke.
4. Open a PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
serde_json is a transitive dep (via syntect->two-face->iced_highlighter and tracing-subscriber), not direct, so no Cargo.toml edit needed. cargo update -p serde_json moved Cargo.lock from 1.0.154 to 1.0.157. cargo deny check advisories licenses sources now reports 'advisories ok, licenses ok, sources ok' (serde_json advisories no longer present; deny.toml's ignore list never referenced serde_json so nothing to remove there). fmt/clippy/test (697 passed) all clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Updated serde_json (transitive, via syntect and tracing-subscriber) from 1.0.154 to 1.0.157 via 'cargo update -p serde_json', which resolves RUSTSEC-2026-0649 and RUSTSEC-2026-0650. Verified locally: 'cargo deny check advisories licenses sources' reports 'advisories ok, licenses ok, sources ok' with no serde_json advisory remaining and no new ignore entries needed (it was never in deny.toml's ignore list). cargo fmt --check, clippy --locked --all-targets -D warnings, and cargo test --locked (697 passed) all clean. Diff is a one-line Cargo.lock bump, no Cargo.toml or code change.
<!-- SECTION:FINAL_SUMMARY:END -->
