# Active surface and keyboard navigation

## Rule

Keys act on the visible, active surface.

## Applies when

The user navigates Files, Recent, search, or the document, or opens a menu, overlay, or confirmation dialog.

## Expected result

- Escape unwinds one surface at a time.
- A dialog owns the keyboard and pointer: nothing behind it can be focused, typed into, or clicked, and clicking the backdrop does nothing. Closing it returns focus to the search field, editor, or Find bar it covered.
- Every dialog control is reachable with Tab, Shift+Tab, and arrows, shows a ring when the keyboard is on it, and is pressed with Enter. A dialog starts on its text field, else on a choice that is safe to press by reflex. In a read-only list, Up, Down, and Page keys scroll.
- Navigation moves a visible selection in the active surface.
- Files, Recent, search, and the document show where keyboard focus is.
- An action that would replace a dirty document first offers save, discard, or cancel. Cancel leaves the document and edits in place.
- Picking a Recent entry inside a folder that already has a tab focuses that tab; any other entry opens in a new tab. Neither ever asks to confirm.
- Picking a Recent entry changes what is being read, never which sidebar view shows. Files updates behind it, and Recent rows stay where they are while Recent is on screen. Opening a file or folder from outside Recent (Finder, the command line, a drop, a picker, or Retry) never asks.
