# Manual test notes

Checks that need a real desktop session — a GPU display, a live `git` binary, or a terminal
emulator to launch — rather than `cargo test`. Add a new section here when a feature's behavior
can't be covered by a unit test, instead of claiming it's verified from code alone.

## Windows release archive (STORY-052)

On a Windows x86-64 desktop, download the versioned `.zip` and matching `.sha256` from a GitHub release. Follow the checksum and extraction steps in [Installing](INSTALLING.md).

1. Confirm the archive contains `markdown-leaflet.exe` and `LICENSE`, and that `markdown-leaflet.exe --version` prints the release version.
2. Launch the extracted executable from Explorer. If Windows warns about an unsigned app, approve the launch and confirm the main window appears.
3. Open a Markdown file and a folder from the app. Relaunch with a Markdown file path on the command line and confirm it opens.
4. Close and reopen the app. Confirm it still starts and can open a file without the source tree or Rust installed.

Record the Windows version and results when performing this check. CI verifies archive extraction and the `--version` command on a Windows runner; it does not verify the graphical window, Explorer integration, or SmartScreen behavior.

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

### V2 write actions (TASK-014.09)

Covers the chevron menu's Fetch/Pull/Push/Stage All/Unstage All/Commit.../Open in Git Client...
actions, added on top of V1's read-only menu. These exercise real network and external-process
behavior, so they can't be covered by `cargo test`.

#### Setup

A bare "remote" and two working clones of it, to simulate push/pull/fetch against something real
rather than a configured-but-unreachable URL:

```sh
git init -q --bare /tmp/leaflet-remote.git
git clone -q /tmp/leaflet-remote.git /tmp/leaflet-a
git -C /tmp/leaflet-a commit -q --allow-empty -m "initial"
git -C /tmp/leaflet-a push -q -u origin main
git clone -q /tmp/leaflet-remote.git /tmp/leaflet-b
```

Open `/tmp/leaflet-a` as the workspace folder for most steps below; `/tmp/leaflet-b` is only
needed to create divergence (steps 2 and 5).

#### Steps

1. **Fetch, no upstream changes.** With `/tmp/leaflet-a` open and nothing pushed from elsewhere
   since cloning, open the chevron menu and run Fetch. Confirm it completes (label returns from
   "Fetching…" to "Fetch", menu re-enabled) with no change to the footer's ahead/behind arrows.
2. **Fetch, with upstream changes.** In `/tmp/leaflet-b`, `git commit --allow-empty -m "from b"
   && git push`. Back in the app (still `/tmp/leaflet-a`), run Fetch. Confirm the footer's
   "behind" count updates after the fetch completes (a fetch alone does not move the local
   branch, so ahead/behind — not the file tree — is what should change).
3. **Pull, clean fast-forward.** Immediately after step 2, run Pull (rebase). Confirm it
   succeeds and the "behind" count clears to zero.
4. **Pull, with a conflict.** In `/tmp/leaflet-a`, edit a tracked file and commit locally without
   pushing. In `/tmp/leaflet-b`, edit the *same line* of the same file, commit, and push. Back in
   the app, run Pull (rebase). Confirm it reports the conflict through the app's error banner
   (not a crash or a silently-wrong result) and that `git status` in a terminal shows the
   workspace unchanged (rebase aborted, not left half-applied) — the error message should say so.
5. **Push, success.** With a local commit not yet on the remote (e.g. after fetching in step 1
   with nothing to push, make one: `git -C /tmp/leaflet-a commit --allow-empty -m "local"` in a
   terminal, then back in the app run Refresh Status so the footer shows "ahead 1"), run Push.
   Confirm it succeeds and "ahead" clears to zero.
6. **Push, rejected (non-fast-forward).** Repeat step 2's divergence setup (a commit pushed from
   `/tmp/leaflet-b` that the app's clone hasn't fetched), then make a local commit in the app's
   workspace and run Push without fetching first. Confirm the push is rejected and the error
   banner says so in plain language (not a raw git stderr dump), and that the footer's status is
   unchanged (not corrupted into a false "pushed" state).
7. **Stage all.** With an untracked and a modified tracked file present, run Stage All. Confirm
   the footer's staged count becomes the total of both and unstaged count becomes zero,
   immediately (no spinner needed — this is a local, synchronous operation).
8. **Unstage all.** Immediately after step 7, run Unstage All. Confirm staged returns to zero and
   unstaged/untracked counts return to what they were before step 7 (working tree is untouched).
9. **Commit, with a message.** Stage a change, open Commit..., type a message, and submit.
   Confirm the dialog closes, the footer's staged count clears, and `git log -1` in a terminal
   shows the new commit with that exact message.
10. **Commit, without a message.** Open Commit... with something staged but leave the message
    field empty. Confirm the Commit button is disabled (or submitting shows an inline error) and
    the dialog stays open — no empty-message commit is created.
11. **Open in Git Client..., no client configured.** With no `git.client` set in `config.toml`,
    confirm the menu item is disabled with a reason ("No Git client configured") rather than
    doing nothing silently when clicked.
12. **Open in Git Client..., a client configured.** Set `git.client` in `config.toml` to one of
    `domain::git_clients::GIT_CLIENTS`'s commands that's actually installed (e.g. `gitkraken` if
    GitKraken is on this machine). Confirm the menu item is enabled and clicking it launches that
    client at the repository root (not a subfolder, matching Open in Terminal's behavior).

## V3 layout: status row as its own card (TASK-036)

Covers the git status row's container, not its content or menu (both unchanged from V2) — a
visual regression here wouldn't be caught by `cargo test`.

### Steps

1. Open a repo folder with the Files tab active. Confirm the file nav and the git status row
   render as two separate rounded, bordered cards stacked vertically with a visible gap between
   them — not one card with the row nested inside it, and not the row flush against the nav
   card's bottom edge.
2. Confirm both cards share the same corner radius and border color/weight (they should read as
   siblings in one visual system, not two different styles).
3. Hover and click anywhere on the status row other than the chevron. Confirm there is no pill
   shape, hover highlight, or pressed-button look anywhere on the row — it should look like a
   static panel, the same as the nav card above it.
4. Click the row (or its chevron). Confirm the actions menu still opens, anchored to the row,
   exactly as before this change.
5. Open a folder with no changes (clean working tree, or a branch with nothing to show beyond the
   name). Confirm the status card still renders as its own bordered section, just a single row
   tall, rather than collapsing its border or merging back into the nav card.
6. Open a non-repo folder. Confirm the status card disappears entirely and the nav card alone
   fills the sidebar's height, with no empty bordered box left behind where the status card was.
