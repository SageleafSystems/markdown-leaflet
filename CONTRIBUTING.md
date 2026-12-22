# Contributing

Thanks for helping improve Markdown Leaflet. For a bug or feature request, open a GitHub issue with the operating system, the behavior you saw, and a small Markdown example when relevant. Remove private content from examples and screenshots.

## Task tracking

Work in this repo is tracked with [Backlog.md](https://github.com/MrLesk/Backlog.md), not Gitea issues — Gitea is legacy; its still-open issues are migrated to a Backlog task before being worked. Tasks live under `backlog/tasks/`, one per file, managed through the `backlog` CLI (install with `npm i -g backlog.md`, or see the project for other install options):

```sh
backlog task list              # what's open, by status
backlog task view TASK-123      # one task's description, AC, and notes
backlog task create "..." --ac "..." --ac "..."
backlog task edit TASK-123 -s "In Progress" -a @you
```

Don't hand-edit a task's Markdown file — metadata (status, ordinal, dependency links) is derived and goes stale if edited directly. A task typically moves through: `To Do` → `In Progress` (with an implementation plan recorded) → each acceptance criterion checked off with evidence → `Done` (with a final summary). GitHub issues stay the right place for an external bug/feature report (see above); Backlog tasks are for breaking that work down and tracking it through to done.

## Development

Install Rust and Cargo. From the repository root:

```sh
cargo run --locked -- path/to/a/markdown/folder
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

To install a user-local release build for use outside the repository, run `./scripts/install.sh`. It installs to `~/.local/bin`; run `./scripts/install.sh remove` to remove that copy. Set `PREFIX` to use a different install prefix.

To visually check the git footer/menu across states (ahead/behind, staged/unstaged, detached HEAD, no upstream, …) without hand-building a repo for each one, run with the hidden `--__ml-mock-git-status=<preset>` flag — see `src/domain/git_mock.rs` for the preset list. This replaces the real `git status` query with a canned one; write actions (fetch/push/stage/…) still run for real against whatever folder is open, so pair it with a throwaway or non-repo folder.

Use `cargo fmt --all` before submitting. The CI workflow runs the same checks. If you change a visible flow, describe the manual steps you tried and the OS in your pull request. A small focused change with an example of the behavior is easiest to review.

PRs are squash-merged, so the PR title becomes the commit message and feeds [CHANGELOG.md](CHANGELOG.md). Title it as a [Conventional Commit](https://www.conventionalcommits.org/): `<type>(<scope>): <description>`, scope optional, type one of `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `chore`. CI checks the title and fails the PR if it doesn't match.

The code map is in [docs/arch/ARCHITECTURE.md](docs/arch/ARCHITECTURE.md). Folder navigation and search are a useful first area to explore: [src/domain/folder.rs](src/domain/folder.rs) contains the rules and tests, while [src/app/](src/app/) connects them to the interface.

## License and sign-off

Markdown Leaflet is licensed under [GPL-3.0-or-later](LICENSE), copyright Sageleaf Systems. By contributing you agree that your work is released under the same license. There is no CLA; instead, certify the [Developer Certificate of Origin](https://developercertificate.org/) by signing off each commit:
