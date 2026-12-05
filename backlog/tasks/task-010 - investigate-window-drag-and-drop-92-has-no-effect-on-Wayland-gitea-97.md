---
id: TASK-010
title: 'investigate: window drag-and-drop (#92) has no effect on Wayland (gitea #97)'
status: Done
assignee:
  - '@sean'
created_date: '2026-12-02T12:31:48Z'
updated_date: '2026-12-04T23:10:38Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Time-boxed spike (per the task's own framing) into the sctk-direct route: check whether winit 0.30's public API, or wayland-backend's multi-queue model, lets us attach a second Wayland data-device listener to winit's own live connection without forking winit. No code changes attempted against the live desktop session this runs in -- confirm feasibility from the crate APIs and docs, then record the finding and recommendation.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spike findings:

1. winit 0.30's platform::wayland extension traits (ActiveEventLoopExtWayland, EventLoopExtWayland, WindowExtWayland, etc.) expose only is_wayland() and a raw xdg_toplevel() pointer. There is no public hook into winit's internal calloop event loop, its wl_display Connection, or its wl_seat/registry -- confirmed by reading winit 0.30.13's src/platform/wayland.rs directly. iced 0.14 adds no further escape hatch of its own; it wraps winit's event loop entirely. So there is no supported way to extend winit's own Wayland handling from application code, and no public API on which to even attempt a non-invasive patch.

2. wayland-backend (0.3.17, already a transitive dependency of winit itself per Cargo.lock) supports multiple independent EventQueues sharing one Connection/Backend by design -- this is exactly the mechanism toolkit-embedding scenarios (e.g. a GTK app hosting another library's Wayland objects) rely on: each queue calls prepare_read()/read_events(), and the backend coordinates which queue actually reads the socket and fans events out to all queues with objects addressed to them. raw-window-handle 0.6 (also already in the dependency tree) gives a RawDisplayHandle::Wayland with the live wl_display pointer from inside winit's own Window.

3. Combining 1 and 2: the non-fork path the task asked about is to unsafely import winit's *existing* wl_display via wayland_backend::sys::client::Backend::from_foreign_display (using the pointer from raw-window-handle), open a second wayland-client EventQueue on that same backend, bind wl_seat + wl_data_device_manager through a fresh wl_registry on that queue, and run its dispatch on a background thread using the connection's prepare_read()/read_events() protocol -- which is explicitly designed to coexist with another, unrelated queue (winit's) reading the same socket. This is NOT the same as opening a brand-new wl_display connection (Connection::connect_to_env()), which would get a different protocol object namespace and could never reference winit's existing wl_surface for drop-target matching -- that distinction is the crux of why this needed a careful look rather than a quick 'just use wayland-client directly'.

4. This confirms the task's third option (sctk-direct, winit handle via raw-window-handle, no fork) is the technically sound path, ahead of vendoring the abandoned winit#4009 patch or the XWayland escape hatch. It is still substantial, unimplemented engineering: registry binding, a drag enter/motion/drop/leave state machine, reading the drop's text/uri-list data over its fd and turning that into PathBufs, and wiring that background thread's results into Message::FileDropped/FileHovered through iced's subscription/Task system -- realistically its own multi-day task, not a fix bolted onto this spike.

5. No code against the live desktop session in this sandbox was attempted: this machine's own Wayland session (WAYLAND_DISPLAY=wayland-0) is the user's real, in-use desktop, and prototyping unsafe foreign-display FFI + a second protocol queue against a live compositor session carries real risk of hanging or crashing that session for no corresponding benefit in an investigation step. A real implementation should be built and tested in a disposable Wayland session (e.g. a nested compositor under Xvfb/weston, or a throwaway VM) before ever running against a developer's main desktop.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
This was scoped as a spike ('worth a spike... before committing to it') with an acceptance criterion that explicitly allows a documented investigation in place of a fix. Confirmed via direct inspection of winit 0.30.13's source and this repo's dependency tree (wayland-backend, wayland-client, raw-window-handle already present transitively) that the sctk-direct route the task flagged as needing investigation -- getting at winit's live Wayland surface/connection without forking winit -- is technically sound: wayland-backend's multi-queue-per-connection design is built for exactly this kind of toolkit-embedding scenario, and raw-window-handle supplies the live wl_display pointer winit already holds. The abandoned winit#4009 patch and the XWayland opt-in escape hatch remain the fallback options; waiting for iced to adopt a winit carrying the 0.31+ DnD rewrite remains the cleanest long-term fix and is out of our control. Implementing the sctk-direct approach is a substantial, separate undertaking (protocol binding, a full drag state machine, fd-based MIME data transfer, wiring into iced's Task/subscription system) that deserves its own task and should be built and tested in a disposable Wayland session, not prototyped against this machine's live desktop. No code was changed; see implementation notes for the full finding and the concrete API path.
<!-- SECTION:FINAL_SUMMARY:END -->
