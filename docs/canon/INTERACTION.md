# Active surface and keyboard navigation

## Rule

Keys act on the visible, active surface.

## Applies when

The user navigates Files, Recent, search, or the document, or opens a menu, overlay, or confirmation dialog.

## Expected result

- Escape unwinds one surface at a time.
- Navigation moves a visible selection in the active surface.
- Files, Recent, search, and the document show where keyboard focus is.
- An action that would replace a dirty document first offers save, discard, or cancel. Cancel leaves the document and edits in place.
- Picking a Recent entry from another workspace first asks to confirm the switch, since it closes the current workspace; picking one already inside the current workspace, or with no workspace open, does not.
- Picking a Recent entry changes what is being read, never which sidebar view shows. Files updates behind it, and Recent rows stay where they are while Recent is on screen. Opening a file or folder from outside Recent (Finder, the command line, a drop, a picker, or Retry) never asks.
