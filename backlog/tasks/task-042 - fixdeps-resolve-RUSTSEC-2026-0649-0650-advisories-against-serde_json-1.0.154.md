---
id: TASK-042
title: >-
  fix(deps): resolve RUSTSEC-2026-0649/0650 advisories against serde_json
  1.0.154
status: To Do
assignee: []
created_date: '2026-12-08T06:13:16Z'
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
- [ ] #1 cargo deny check advisories passes in CI with no ignored/unresolved serde_json advisories
- [ ] #2 serde_json is upgraded past the advisories, or the advisories are confirmed not to apply to this crate's usage and explicitly ignored in deny.toml with a comment citing the RUSTSEC IDs and rationale
<!-- AC:END -->
