# Gutters and document space

## Rule

The document remains readable while Files or Recent and Outline or Details open beside it.

## Applies when

The user opens, closes, resizes, or switches a gutter, or resizes the window.

## Expected result

- The left gutter shows Files or Recent; the right shows Outline or Details. Switching a tab preserves the document.
- When both gutters and the document fit, both gutters remain visible. When they do not fit, the most recently activated gutter remains visible.
- In a narrow window, Files uses a compact strip and the right gutter overlays the document. The toolbar stays accessible.
- Resizing keeps a usable document width. Exact limits and breakpoints live in [`src/layout/budget.rs`](../../src/layout/budget.rs) and [`src/layout/breakpoint.rs`](../../src/layout/breakpoint.rs).

# Folder tab strip

## Rule

With two or more folders open, a window-wide strip of tabs sits above the toolbar and gutters so a tab visibly owns everything below it (STORY-018, doc-008 variant A).

## Applies when

A second folder is opened as a tab, a tab is closed back down to one, or any tab is focused, closed, or added while two or more stay open.

## Expected result

- Hidden with one folder open; shown, full width, below the in-window menu row (Linux/Windows) and above the toolbar and gutter cards, with two or more.
- Each tab shows the folder icon, its name, a close button, and a dirty dot when that folder holds unsaved edits. Folders sharing a name also show their parent folder's name. An add button follows the last tab and opens another folder in a new tab.
- Tabs share the strip's width evenly down to a floor, then the strip scrolls sideways and keeps the active tab in view. Limits live in [`src/layout/tab_strip.rs`](../../src/layout/tab_strip.rs).
- The strip sits outside the gutter cards' own floating layer, so opening or closing it never changes how a docked or overlaid gutter is sized or positioned — only how far down the whole toolbar-and-content block sits.
