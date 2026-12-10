# Menu & gutter palette — prototypes (TASK-045)

Static HTML/CSS prototypes explored before touching the real app. No build
step: open either file directly in a browser.

- `menu-and-gutter-wells.html` — isolated windowing elements only: a
  context menu and a recessed sidebar "well" (with a floating icon rail),
  light and dark, side by side. This is where the palette and the
  bevel/groove details were worked out.
- `app-shell-applied.html` — the same tokens applied to a mock of the
  actual app chrome (title bar, file tree, markdown content, outline,
  status bar) plus a right-click context menu anchored to a file row.
  Dark only, matching the reference screenshot.

The token rationale and the finer visual details (bevels, the well vs.
gutter distinction, translucency) are written up in
`backlog doc view doc-002` — read that before porting any of this into
`docs/DESIGN.md` or the app's real stylesheets.
