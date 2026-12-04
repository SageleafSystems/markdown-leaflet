---
id: TASK-007
title: 'feat(config): Allow file/folder patterns to be excluded (gitea #125)'
status: Done
assignee:
  - '@sean'
created_date: '2026-12-02T12:31:46Z'
updated_date: '2026-12-04T23:57:10Z'
labels: []
dependencies: []
type: feature
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#125.

- eg, a user may want to ignore node_modules, or .claude for example
- let's add a list of common programmer defaults to ignore
- NOTE: I'm not sure if its wise to keep the entire ignore list in the config toml (but maybe its okay). 
- ideally this can also be set from the UI with an icon and dialog
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A configurable list of file/folder exclude patterns is supported
- [x] #2 An icon and dialog let the user view, add, and remove exclude patterns without hand-editing config.toml, and changes apply (trigger a rescan) immediately
- [x] #3 The exclude-patterns dialog is reachable from the Files tab's right-click dropdown menu (filter icon) — the sole entry point, after the standalone toolbar icon was removed
- [x] #4 Common programmer presets (node_modules, .git, etc.) are excluded by default — a fresh config starts with them in the exclude list — but each is a plain, removable entry, not a hidden auto-ignore the user can't turn off
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
7. (Reopened) Build the UI the description actually asked for: an icon + dialog to view/add/remove exclude patterns, writing back to config.toml and triggering a rescan. No settings UI exists yet anywhere in this app, so this is the first one -- scope it as a single-purpose dialog (not a general settings screen) reachable from the toolbar, consistent with the task's own 'icon and dialog' framing.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
(Second reopen, same session) Reversed the default-ignore behavior and added two more entry points, per follow-up feedback after the first UI pass:

1. Nothing is excluded by default any more. src/domain/walk.rs: renamed DEFAULT_IGNORED_DIRS to COMMON_EXCLUDE_PRESETS (same 23 names) -- now suggestion data, not auto-applied. Removed ScanRules::include and ScanRules::new(); ScanRules now derives Default and ignores() only checks self.exclude. src/config/mod.rs: removed Config::include; Config::scan_rules() now builds ScanRules::default().with_exclude(...).with_text(...). Fixed 5 tests across domain/walk.rs and domain/workspace.rs whose fixtures assumed node_modules was hidden by default.

2. The exclude dialog (src/app/view/exclude_dialog.rs) now shows COMMON_EXCLUDE_PRESETS as quick-add chips (filtered to patterns not already excluded) so the removed defaults are still one click away; Message::AddExcludePreset adds directly, bypassing the text input.

3. Added the filter icon to the Files tab's own right-click dropdown (src/app/update/context_menu.rs, Message::OpenNavLayoutDropdown): appends a divider + an "Excluded Files and Folders..." entry (icons::FILTER) after the existing Tree/List rows, without touching the pure layout_entries() helper its own test asserts on.

Verified: cargo test (619 passing, incl. new tests for the preset chips, the dropdown entry, and the reversed default), clippy --all-targets and fmt clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added the UI component the task actually asked for (previously closed too narrowly as config-only -- see notes). A funnel icon in the file nav header opens a dialog listing the current excluded file/folder patterns, with add and remove controls that persist to config.toml and rescan the open folder immediately. Built on the existing config-only backend (commit cb97d95: Config::exclude -> ScanRules::with_exclude, composed with the built-in defaults). Verified with cargo test (615 passing), clippy, fmt, and a manual run of the release binary (did not script the UI click-through; ask the user to confirm add/remove behave as expected in the running app).

Follow-up (same session): reversed the auto-ignore default -- nothing is excluded unless the user adds a pattern -- and kept the former defaults available as quick-add chips in the dialog. Also added the exclude dialog as an entry in the Files tab's own right-click dropdown, alongside the toolbar icon. 619 tests passing, clippy and fmt clean.

Follow-up (same session): removed the standalone toolbar funnel icon -- the dialog is now reached only via the Files tab's right-click dropdown entry. cargo test (619 passing), clippy and fmt clean.

Follow-up (same session): reversed course again, per feedback -- the common presets are now active in Config::exclude by default (Config's exclude field defaults to COMMON_EXCLUDE_PRESETS via serde(default = "default_exclude"), and Config::default() mirrors it), so a fresh install starts with node_modules/.git/etc. excluded, same as before issue #125's first fix, but now as an ordinary editable list the user can remove entries from (or clear entirely) via the dialog, not a hidden scan-rules ignore. Also fixed the remove (x) button sitting under the list's scrollbar by reserving SCROLL_GUTTER padding on its right edge. cargo test (621 passing), clippy and fmt clean.
<!-- SECTION:FINAL_SUMMARY:END -->
