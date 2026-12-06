---
id: TASK-014.10
title: 'feat(ui): V2 git actions manual test docs'
status: Done
assignee:
  - '@sean@gravener.net'
created_date: '2026-12-05T23:51:32Z'
updated_date: '2026-12-06T00:48:22Z'
labels: []
dependencies:
  - TASK-014.09
parent_task_id: TASK-014
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Parallel to TASK-014.05's V1 manual-test coverage, the V2 write operations (fetch/pull/push/stage/unstage/commit/open-in-client) need their own manual verification steps, since network and external-process behavior can't be fully covered by unit tests.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Manual test doc covers: fetch with/without upstream changes, pull with a clean fast-forward, pull with a conflict, push success, push rejected (non-fast-forward), stage all, unstage all, commit with/without a message, and open-in-git-client with/without a client configured
- [x] #2 Doc lives alongside TASK-014.05's V1 manual test docs (same location/format)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Add a new '### V2 write actions (TASK-014.09)' subsection to docs/MANUAL_TEST.md's existing 'Git status footer' section (same doc/location as V1's steps, per AC2), covering each case AC1 lists: fetch with/without upstream changes, pull clean fast-forward, pull with a conflict, push success, push rejected (non-fast-forward), stage all, unstage all, commit with/without a message, open-in-git-client with/without a client configured. Needs a remote-backed setup (a local bare repo as 'origin', two clones to simulate divergence) since these are real network/process behaviors, same rationale as the task's description.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added a '### V2 write actions (TASK-014.09)' subsection to docs/MANUAL_TEST.md, right after V1's existing 'Git status footer' steps (same doc/location, AC2). Setup uses a bare local 'remote' repo plus two clones, so fetch/pull/push exercise real network-shaped behavior rather than a stub. 12 numbered steps cover every case AC1 lists: fetch with/without upstream changes (2 steps, since 'nothing to fetch' and 'something to fetch' are observably different outcomes), pull clean fast-forward, pull with a conflict (explicitly checks the workspace is left unchanged per TASK-014.06's abort-on-conflict behavior), push success, push rejected, stage all, unstage all (checks it's a true round-trip back to the pre-stage state), commit with/without a message, and open-in-git-client with/without a client configured.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
docs/MANUAL_TEST.md gained a V2 write-actions subsection alongside V1's existing steps, with a bare-repo-plus-two-clones setup and 12 steps covering every case from fetch/pull/push (success, fast-forward, conflict, and rejection) through stage/unstage/commit to open-in-git-client, since none of these network/external-process behaviors can be verified by cargo test. This closes out TASK-014: all ten V1+V2 subtasks are now Done.
<!-- SECTION:FINAL_SUMMARY:END -->
