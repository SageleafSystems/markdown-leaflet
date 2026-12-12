# Repository guide for coding agents

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) when changing behavior or adding a feature. Read [DESIGN.md](docs/DESIGN.md) when changing the interface.

For each code change, run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. When changing `cfg`-gated or platform-specific code, also run `scripts/check-platforms.sh`, which lints the macOS, Linux and Windows targets. Record the OS and manual steps for visible behavior; automated tests do not validate the desktop appearance.

## Screenshots

To check visible behavior, capture a screenshot instead of describing it.

- **Linux**: `scripts/screenshot.sh <out.png>`. Runs the app headlessly in a Podman container (see the script's own comments for why — GNOME's screenshot APIs refuse non-interactive callers, and a nested compositor run directly on the host can disrupt the real session).
- **macOS**: not yet available.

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

The backlog lives outside this repo, in a standalone `markdown-leaflet.backlog` repo, symlinked in as `.backlog/` (never `backlog/`, and never committed). A new worktree — whether made with `EnterWorktree` or `git worktree add` directly — has no `.backlog` until it's linked. Before trusting `backlog board`, `backlog overview`, or any other `backlog` command inside a worktree, run `./scripts/link-backlog.sh <worktree-path>` once (idempotent, safe to rerun). `./scripts/worktree-add.sh <name>` creates a worktree and does this automatically; use it for worktrees made outside `EnterWorktree`.

<!-- groma:start -->
## Groma

This project uses Groma. Before you scan, inspect, or curate architecture, or change files for a Backlog task, run `groma agent-instructions` and read the guide it names for that job. When it reports a first scan, ask the user whether they want you to curate the architecture. Do not edit Groma-owned architecture files directly.
<!-- groma:end -->

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->
<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**At the beginning of each conversation in this project, run `backlog instructions overview` before answering or taking action. Re-read it only if you have not read it yet in the current conversation.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Before task lifecycle actions, read the matching detailed guide:
- `backlog instructions task-creation` before creating or splitting tasks
- `backlog instructions task-execution` before planning, changing status or assignee, adding a plan or implementation notes, or implementing task work
- `backlog instructions task-finalization` before checking acceptance criteria, writing final summaries, or moving tasks to terminal statuses

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->
