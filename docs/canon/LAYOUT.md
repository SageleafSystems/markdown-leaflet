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
