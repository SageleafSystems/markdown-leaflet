# Repository guide for coding agents

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) when changing behavior or adding a feature. Read [DESIGN.md](docs/DESIGN.md) when changing the interface.

For each code change, run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. When changing `cfg`-gated or platform-specific code, also run `scripts/check-platforms.sh`, which lints the macOS, Linux and Windows targets. Record the OS and manual steps for visible behavior; automated tests do not validate the desktop appearance.

## Issues and Gitea

Gitea issues are the primary way this repo tracks work: features, UX fixes, and bugs. Check them before starting, work from one, and file a new issue for anything you find but do not fix. The repo is `SageleafSystems/markdown-preview-rust` on https://git.sageleafsystems.com. `origin` uses the SSH alias `gitea-sageleaf`, which covers git only; issues need the API through `tea`, logged in as `git.sageleafsystems.com`. Never print or store the access token.

- Always pass `--repo SageleafSystems/markdown-preview-rust`. `tea` cannot match the SSH-alias remote to its login, and prints a harmless "no login matched" note.
- List and read: `tea issues list --repo … --state open`. For a body and its image attachments, use `tea api repos/SageleafSystems/markdown-preview-rust/issues/<n>`; screenshots download with `tea api -o <file> <attachment url>`.
- Create: `tea issues create --repo … -t "<title>" -d "<body>"`. Titles use a `feat:` or `UX:` prefix where it fits; add a `Kind/` label.
- Status is tracked with labels, not the Development project board (Gitea's API cannot move board cards). Use `Status/In Progress` while working on an issue; remove it and close the issue when the fix is on `main`. Use `Status/Blocked` and `Status/Need More Info` as they read.
- `tea issues edit -L <label>` reports success without applying the label. Add labels through the API using the label's id from `tea labels list`: `tea api -X POST repos/SageleafSystems/markdown-preview-rust/issues/<n>/labels -d '{"labels":[<id>]}'`. Remove one with `tea api -X DELETE …/issues/<n>/labels/<id>`.
- Branch per issue off `main` (for example `issue-<n>-short-name`), and end the commit message body with `Refs #<n>`. When the work lands, comment with the fixing commit, remove the status label, and close the issue. Verify label and state changes by reading the issue back.

## Commit messages

Use Conventional Commits: a `type(scope): summary` subject in the imperative, under 72 characters. Types are `feat`, `fix`, `refactor`, `perf`, `test`, `docs`, `build`, and `chore`; the scope names the area touched (`preview`, `nav`, `gutters`, `menu`, `find`, `theme`, `agents`). The body is a one- or two-sentence summary of what the change does for the user, then a succinct bullet list of the notable changes. Close with `Refs #<n>` when there is an issue, then the co-author trailer.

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
