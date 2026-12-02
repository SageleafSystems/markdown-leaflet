---
id: TASK-010
title: 'investigate: window drag-and-drop (#92) has no effect on Wayland (gitea #97)'
status: To Do
assignee: []
created_date: '2026-12-02T12:31:48Z'
updated_date: '2026-12-02T16:57:26Z'
labels: []
dependencies: []
type: bug
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#97.

Follow-up to #92. Dropping a file/folder/zip onto the window only works on X11, Windows, and macOS. winit 0.30 (pinned by iced 0.14) never emits `FileDropped`/`FileHovered` on Wayland at all — confirmed via winit's own tracker: [winit#1881](https://github.com/rust-windowing/winit/issues/1881), only fixed by a breaking DnD API rewrite in [winit#4571](https://github.com/rust-windowing/winit/pull/4571), which ships in winit 0.31, not the 0.30.x iced 0.14 depends on.

Options, none investigated deeply enough to land yet:
- Wait for iced to move to a winit carrying the 0.31+ rewrite (cleanest, but out of our control and a breaking API change for iced itself).
- Vendor/patch the abandoned [winit#4009](https://github.com/rust-windowing/winit/pull/4009) (old, non-breaking API, got file drop working on Wayland per testers, but unmerged/unmaintained and reportedly incomplete — e.g. multi-file selection).
- Hand-roll Wayland DnD via smithay-client-toolkit's `wl_data_device` directly (bind `wl_data_device_manager`, handle enter/motion/drop/leave, read the fd), bypassing winit's event loop for this one thing. Real protocol code; winit doesn't expose a documented hook to attach to the same surface, so this needs investigating whether winit's Wayland window handle can be gotten at cleanly (`raw-window-handle` plus a registry lookup, or similar) without forking winit.
- Force XWayland (`WINIT_UNIX_BACKEND=x11`) as an opt-in escape hatch — blunt, and does nothing on Wayland-only setups with no XWayland.

Worth a spike to see how far the sctk-direct route gets before committing to it; this repo targets Linux as its primary platform right now (v0.1.0-alpha ships Linux only), so a Wayland-only gap in a flagship feature is worth closing properly rather than living with indefinitely.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Dropping a file, folder, or zip onto the window opens it on Wayland, matching X11/Windows/macOS behavior, or the investigation documents why that isn't currently possible with winit 0.30/iced 0.14
<!-- AC:END -->
