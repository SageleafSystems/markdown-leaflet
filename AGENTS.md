# Repository guide for coding agents

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) when changing behavior or adding a feature. Read [DESIGN.md](docs/DESIGN.md) when changing the interface.

For each code change, run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. When changing `cfg`-gated or platform-specific code, also run `scripts/check-platforms.sh`, which lints the macOS, Linux and Windows targets. Record the OS and manual steps for visible behavior; automated tests do not validate the desktop appearance.

## Issues

This repo tracks work as Backlog.md tasks (see `CLAUDE.md`), not GitHub or Gitea issues; a
still-open Gitea issue is legacy work from before the 2026-12-02 migration — turn it into a
Backlog task before working it. Open review PRs on GitHub (see Remotes section below).

Branch per task off `main` (for example `feat/<short-name>` or `issue-<n>-short-name` for legacy
work), and end the commit message body with `Refs #<n>` or the task ID when one applies. When the
work lands, comment with the fixing commit and close the issue/task.

## Remotes: gitea vs. origin/github

This repo has two remotes: `gitea` (`git@gitea-sageleaf:...`, the legacy issue tracker) and
`origin` (`git@github.com:...`, where PRs are opened). `origin`'s fetch refspec maps to
`refs/remotes/github/*` instead of the usual `refs/remotes/origin/*`, so a branch pushed with
`git push -u origin <branch>` tracks as `github/<branch>`, not `origin/<branch>`. `gh pr create`
resolves PR remotes from that tracking ref's remote *name*, and fails with `could not resolve
remote "github": no matching remote found` because no remote is actually named `github`. Work
around it by passing `--repo SageleafSystems/<name> --head <branch> --base main` explicitly to
`gh pr create` instead of relying on tracking-ref auto-detection.

Gitea issues: list them with `tea issues list`; read one with
`tea issue <n> --repo SageleafSystems/<name> --login git.sageleafsystems.com` (the `--repo` and
`--login` flags are needed because `tea` cannot infer the gitea login or repo from this working
directory's remotes alone, which otherwise fails with `remote repository required: specify id
via --repo or execute from a local git repo`). As of 2026-12-02 this repo tracks new work as
Backlog tasks, not new Gitea issues (see `CLAUDE.md`); treat a still-open Gitea issue as existing
legacy work to migrate into a Backlog task, not as the system of record going forward.

## Commit messages

Use Conventional Commits: a `type(scope): summary` subject in the imperative, under 72 characters. Types are `feat`, `fix`, `refactor`, `perf`, `test`, `docs`, `build`, and `chore`; the scope names the area touched (`preview`, `nav`, `gutters`, `menu`, `find`, `theme`, `agents`). The body is a one- or two-sentence summary of what the change does for the user, then a succinct bullet list of the notable changes. Close with `Refs #<n>` when there is an issue. Never add a co-author trailer or any agent-attribution line (global rule; no repository may override it).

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
