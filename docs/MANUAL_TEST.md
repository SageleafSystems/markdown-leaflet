# Manual test notes

Checks that need a real desktop session — a GPU display, a live `git` binary, or a terminal
emulator to launch — rather than `cargo test`. Add a new section here when a feature's behavior
can't be covered by a unit test, instead of claiming it's verified from code alone.

## Git status footer (TASK-014, gitea #77)

Covers the single-row footer under the Files tab's file list, its actions menu, and its three
refresh triggers.

### Setup

Four workspace folders:

1. **A repo folder** — this repository itself works (has commits, a branch, likely an upstream).
2. **A non-repo folder** — any folder with no `.git` anywhere above it.
3. **A detached-HEAD checkout** — `git clone <repo> /tmp/detached && cd /tmp/detached && git
   checkout HEAD~1`.
4. **A branch with no upstream** — in any repo, `git checkout -b no-upstream-test`.

### Steps

1. Open the repo folder (1). Confirm the footer row appears under the Files tab's file list:
   branch icon + name, ahead/behind arrows if the branch has an upstream with divergence, a
   changed-files indicator if the working tree is dirty, and a chevron. Switch to the Recent tab
   and back — the row should not disappear or show a different repo's data.
2. Open the non-repo folder (2). Confirm the footer row is absent entirely (not a blank/error
   row) — this is the "outside a repo" case, not a failure.
3. Reopen the repo folder (1). Confirm the row reappears (AC1: refresh on workspace open/change).
4. Open the detached-HEAD checkout (3). Confirm the branch label reads as detached (a short SHA,
   not a branch name) rather than crashing or showing an empty branch.
5. Open the no-upstream branch (4). Confirm no ahead/behind arrows are shown (not "0 0" or an
   error) — "no upstream" is a normal case, not a degraded one.
6. With a repo folder open, switch away from the app (e.g. click another window) and back.
   Confirm the footer's status is current after refocusing (AC2: refresh on window focus regain)
   — most easily checked by making an edit in a terminal while the app is unfocused, then
   refocusing and seeing the changed-file count update without touching the menu.
7. Open the chevron menu on a repo folder and exercise each action:
   - **Refresh Status** — status re-queries; no UI freeze while it runs.
   - **Copy Branch Name** — paste elsewhere; matches the footer's branch label.
   - **View Changed Files** — opens a read-only dialog listing every changed path with a
     plain-language status (Staged/Unstaged/Untracked/Conflicted); Close is the only control.
   - **Open in Terminal** — opens a terminal at the repository root (not a subfolder, if the
     workspace is opened from inside one), on whichever OS this is run on.
8. While the repo folder is open, quickly switch to the non-repo folder (2). Confirm the footer
   disappears right away rather than briefly showing the previous repo's branch/counts under the
   new (non-repo) workspace.
