# Markdown Leaflet: mermaid diagram demo

A document for trying out `mermaid` fences next to ordinary text. Open this file on its own
(`cargo run --locked -- tests/fixtures/diagrams/demo.md`); diagrams need no other files in the
folder.

## A flowchart

The usual case: a fenced code block whose info string names it `mermaid`.

```mermaid
flowchart LR
    Start[Reader opens the file] --> Render[Fence renders to a diagram]
    Render --> Zoom{Change theme or zoom?}
    Zoom -->|Yes| Replan[Re-render, old bitmap stays until ready]
    Zoom -->|No| Done[Stays as drawn]
```

## A sequence diagram

```mermaid
sequenceDiagram
    participant Reader
    participant Preview
    participant Renderer
    Reader->>Preview: Opens document
    Preview->>Renderer: Render + rasterize (off the UI thread)
    Renderer-->>Preview: Bitmap ready
    Preview-->>Reader: Diagram appears in place of the source
```

## Theme

Toggle light/dark appearance from the toolbar. Every diagram above should redraw in matching
colors (background, text, and connecting lines should all read clearly in both palettes) without
ever flashing blank or reverting to its source while the new bitmap renders.

## Zoom

Zoom in and out (Ctrl/⌘ +/-). Each diagram should grow and shrink with the surrounding text,
remaining crisp rather than blurry, and the column should never need to scroll sideways to see
its full width.

## Narrow window

Shrink the window width, or open both gutters. Each diagram should shrink to fit the column,
never spilling past its right edge, and the sequence diagram's long arrows and labels should stay
legible rather than overlapping.

## Label fit

A diagram whose nodes carry long labels, to check that text is never clipped or drawn outside its
node:

```mermaid
flowchart TD
    A[This is a deliberately long label to check that mermaid's own text wrapping and node sizing keeps it inside the box] --> B[A shorter label]
    B --> C[Another node with a reasonably long label for a visual width check]
```

## Right-click

Right-click a drawn diagram for "Show Source" and "Copy Source". Choose "Show Source", then
right-click the source for "Show Diagram" to switch back. The choice should survive a live
reload of this file (edit and save it elsewhere) but reset if you open a different document and
come back.

## Find

Search for the word *Renderer* with Ctrl/⌘F. The match inside the sequence diagram's source
should count and be reachable even while that diagram is drawn, by showing its source for as long
as the match is active.

## Known limits

- A diagram's height can change once its render finishes, which can visibly shift content below
  it on a slow render; this is most noticeable right after the document opens.
- Diagrams are never interactive: clicking inside one only right-clicks or selects text behind
  it, the same as an image.
