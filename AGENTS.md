# Repository guide for coding agents

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) when changing behavior or adding a feature. Read [DESIGN.md](docs/DESIGN.md) when changing the interface.

For each code change, run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. When changing `cfg`-gated or platform-specific code, also run `scripts/check-platforms.sh`, which lints the macOS, Linux and Windows targets. Record the OS and manual steps for visible behavior; automated tests do not validate the desktop appearance.

## Screenshots

To check visible behavior, capture a screenshot instead of describing it.

- **Linux**: `scripts/screenshot.sh <out.png>`. Runs the app headlessly in a Podman container (see the script's own comments for why — GNOME's screenshot APIs refuse non-interactive callers, and a nested compositor run directly on the host can disrupt the real session).
- **macOS**: `scripts/screenshot.sh <out.png>`. Opens a window on the real desktop and captures only that window. Needs an unlocked session and Screen Recording access for the terminal.

## Cleanup

`target/` (cargo build output) and `.claude/release-test-repo/` (a scratch clone used for manual release testing) are both gitignored and regenerable, but can grow very large (`target/debug` especially, from incremental compilation). Run `scripts/clean.sh` to see what would be freed, or `scripts/clean.sh --write` to actually remove it.

## Issues

This repo tracks work as Backlog.md tasks (see `CLAUDE.md`), not GitHub or Gitea issues; Open
review PRs on GitHub.

Branch per task off `main` (for example `feat/<short-name>` or `<n>-short-name` for legacy
work), and end the commit message body with `Refs #<n>` or the task ID when one applies. When the
work lands, comment with the fixing commit and close the issue/task.

## Commit messages

Use Conventional Commits: a `type(scope): summary` subject in the imperative, under 72 characters. Types are `feat`, `fix`, `refactor`, `perf`, `test`, `docs`, `build`, and `chore`; the scope names the area touched (`preview`, `nav`, `gutters`, `menu`, `find`, `theme`, `agents`). The body is a one- or two-sentence summary of what the change does for the user, then a succinct bullet list of the notable changes. Close with `Refs #<n>` when there is an issue. 

Never add a co-author trailer or any agent-attribution line.

```text
feat(preview): select and copy rendered Markdown text

Drag across the rendered preview to highlight text and copy it with
Ctrl/Cmd+C, the way selecting text on a web page works.

- Add a pure selection model in domain/selection.rs with range tests.
- Copy with Ctrl/Cmd+C; clear with Escape.

Refs #26
```

## Changelog

`CHANGELOG.md` is generated from the Conventional Commit subjects by [git-cliff](https://git-cliff.org) using `cliff.toml`; do not edit it by hand. Regenerate it with `git cliff -o CHANGELOG.md` when cutting a release (tag first, or pass `--tag vX.Y.Z`). Commits that are not Conventional Commits, and `docs`, `test`, `build` and `chore` commits, are left out.

## Code layout

Keep filesystem and folder rules in their existing modules. Add a `Message` in `src/app/message.rs` for new user actions, and handle it in the matching `src/app/update/` module (route it in `update/mod.rs`). Keep `src/app/view/` free of state transitions; keep `src/domain/` free of `iced` widgets. Keep the `iced` views focused on rendering current state.

## Worktrees and the backlog

The backlog lives outside this repo, in a standalone `markdown-leaflet.backlog` repo, symlinked in as `.backlog/` (never `backlog/`, and never committed). A worktree made with `EnterWorktree` gets `.backlog` linked automatically via a global Claude Code hook. For a worktree made by hand, use `git-worktree-add <path> <branch> [base-ref]` (in `~/.local/bin`), which links `.backlog` by default. See `~/.agents/BACKLOG_WORKTREES.md` for the full pattern.

<!-- BACKLOG.MD MCP GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->

<CRITICAL_INSTRUCTION>

## BACKLOG WORKFLOW INSTRUCTIONS

This project uses Backlog.md MCP for all task and project management activities.

**CRITICAL GUIDANCE**

- If your client supports MCP resources, read `backlog://workflow/overview` to understand when and how to use Backlog for this project.
- If your client only supports tools or the above request fails, call `backlog.get_backlog_instructions()` to load the tool-oriented overview. Use the `instruction` selector when you need `task-creation`, `task-execution`, or `task-finalization`.

- **First time working here?** Read the overview resource IMMEDIATELY to learn the workflow
- **Already familiar?** You should have the overview cached ("## Backlog.md Overview (MCP)")
- **When to read it**: BEFORE creating tasks, or when you're unsure whether to track work

These guides cover:
- Decision framework for when to create tasks
- Search-first workflow to avoid duplicates
- Links to detailed guides for task creation, execution, and finalization
- MCP tools reference

You MUST read the overview resource to understand the complete workflow. The information is NOT summarized here.

</CRITICAL_INSTRUCTION>

<!-- BACKLOG.MD MCP GUIDELINES END -->
