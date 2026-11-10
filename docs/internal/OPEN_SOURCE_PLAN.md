# Open-source launch plan

Status: local release candidate prepared on 2026-11-07. The original private history remains intact. A separate public preview at `/tmp/markdown-preview-rust-public-preview` has one local root commit, `2182494`, and no remote. Use `scripts/build-public-snapshot.sh` to rebuild it from committed source in a new directory; its explicit allowlist excludes this planning file, the snapshot script, and the stale devlog. Publication waits for the license and display checks.

## Build a local public snapshot

Commit the source changes you want to include, then run:

```sh
scripts/build-public-snapshot.sh /tmp/markdown-preview-rust-snapshot
```

The destination must be a new directory outside this repository. The script exports the allowlisted files from `HEAD`, creates a fresh `main` root commit using your configured Git author, and leaves the result local with no remote. Review its files and commit identity before any future publication. To rebuild, use another new destination directory.

## Current progress

- Public target: GitHub repository named `markdown-preview-rust`; owner account still needs to be selected.
- First release promise: Linux and macOS source builds. CI is configured for both but has not run on GitHub. The Linux debug and release builds, formatting, Clippy, and tests pass; GUI launch could not be visually checked because no compositor is available. macOS has not been checked locally. A repeatable display checklist is in `docs/MANUAL_TEST.md`.
- Formatting, Clippy, and 6 unit tests pass. Folder navigation rules now live in `src/folder.rs`, with architecture and contributor guidance in the public snapshot.
- A scan of all 67 historical file blobs found no credential markers, private home paths, or email addresses in file content. The 20 old commits carry the original author's name and email in metadata. This scan does not replace human review.
- The owner confirmed rights to release all code and hand-drawn icons. License: GPL-3.0-or-later, copyright Sageleaf Systems; contributions use the DCO. Owner confirmed Sageleaf holds all rights. A local public root commit exists; no GitHub repository has been created.

## Goal

Publish a small, credible Rust desktop project that someone else can build, understand, use, and contribute to. The public repository begins with a clean initial commit made from a reviewed snapshot. The private history remains an archive; rewriting the existing remote is unnecessary.

## What exists today

- Rust 2024 desktop binary using `iced` 0.14. A path argument opens a file or folder; file dialogs support interactive opening.
- `src/app.rs` owns the `iced` state, messages, subscriptions, tasks, and views. At 1,327 lines, it is the main navigation cost for a new contributor or coding agent.
- `src/document.rs` reads Markdown, parses rendered items, computes an outline, and reloads on modification. `src/outline.rs` extracts headings.
- `src/walk.rs` finds Markdown files with defaults from `src/config.rs`. `src/recent.rs` persists recent paths. `src/theme.rs` and `src/icons.rs` own presentation rules.
- Baseline on 2026-11-07: `cargo test --locked` passes 5 tests; `cargo clippy --locked --all-targets -- -D warnings` passes; `cargo fmt --all -- --check` fails because many files need formatting.
- No README, license, contributor guide, security policy, CI, or repo-local agent instructions are tracked. `ROADMAP.md` is mostly completed work; `DEVLOG.md` contains historical notes, some now stale.
- The tracked filenames across current history show source and documentation only. This is **not** a complete secret or rights audit.

## Architecture lesson: follow the data

```text
file or folder → config + folder walk → selected path → Document::open
                                                   → Markdown items → rendered view
                                                   → outline entries → heading navigation

keyboard, click, timer → Message → State::update → state change / Task → State::view
                                            └── recent-item persistence
```

The `Message`/`update` pair is the app's event loop: every user action and timed refresh enters at one place. `Document` is already a useful module because callers get parsing, outline, metadata, and reload through a small interface. Folder navigation is split between `walk.rs` and private types/functions in `app.rs`; that is a candidate for a deeper module if tests and planned changes justify moving it. We should split `app.rs` by behavior that has a clear interface, not by arbitrary line count.

## Phase 1 — Decide the public promise

- [ ] Write a one-sentence purpose and identify the intended user: someone reading Markdown files and folders in a native desktop window.
- [ ] Decide supported operating systems and minimum Rust version from verified builds. Label untested platforms honestly.
- [ ] Decide whether this is source-only for the first release or includes downloadable binaries. Source-only is the smaller first launch.
- [ ] Choose the public repository owner/name and a license after confirming ownership of all contributions and assets. Decided: GPL-3.0-or-later (see `docs/REFACTOR_PLAN.md`).
- [ ] Decide whether the public project accepts contributions now. If yes, state response expectations and scope.

**Exit:** the README's promise and support statement can be written without guessing.

## Phase 2 — Clean the product and code

- [ ] Apply `cargo fmt`, then keep format, Clippy, and tests passing.
- [ ] Exercise real flows: launch with file/folder path, dialogs, folder search/tree, outline jump, live reload, recent items, error recovery, narrow window, light/dark mode. Record platform-specific findings.
- [ ] Fix launch-blocking behavior found in those flows. Add focused tests for logic with plausible regressions: folder navigation/selection, Markdown reload, and config behavior. Do not add tests that merely restate private implementation.
- [ ] Simplify `app.rs` where a behavior can be named and tested through a small interface. Start with folder tree/search/selection or file-opening transitions; keep the `iced` wiring together unless the split reduces what callers must know.
- [ ] Review user-visible strings, editor launch choices, error behavior, and config persistence. Track nonblocking limitations as issues.
- [ ] Reconcile or archive `DEVLOG.md` and rewrite `ROADMAP.md` around actual future work. Keep `DESIGN.md` if it still describes the UI.

**Exit:** a clean checkout builds and the documented primary flows work on the stated platforms.

## Phase 3 — Make the repository usable by people and agents

- [ ] Add `README.md`: purpose, screenshot or short demo, supported platforms, prerequisites, build/run commands, path argument, shortcuts, config example, known limitations, and contribution link.
- [ ] Add `docs/ARCHITECTURE.md`: the data-flow diagram above, module responsibilities, `State`/`Message` lifecycle, filesystem and OS side effects, and where a new feature belongs.
- [ ] Add a concise repo-local `AGENTS.md`: commands to verify changes, architecture map, invariants, editing conventions, and how to report manual UI checks. It should help an agent navigate, not duplicate the entire README or impose speculative process.
- [ ] Add `CONTRIBUTING.md` with setup, issue/PR workflow, checks, and an approachable first contribution. Add a code of conduct if the repository will invite community contributions.
- [ ] Add `SECURITY.md` with a private reporting path and supported-version policy. Add a license file and matching Cargo metadata; set `publish = false` if crates.io publication is not intended.
- [ ] Add a small CI job on the chosen forge to run formatting, Clippy, and tests on a pinned or declared Rust toolchain. Expand the OS matrix only for platforms actually supported.
- [ ] Consider issue and PR templates after the basic contribution path is proven; avoid process files with no active use.

**Exit:** a new contributor or agent can answer “how do I run it, verify it, and change it?” from the repository alone.

## Phase 4 — Audit the publication snapshot

- [ ] Inspect every tracked file, plus all current and historical Git objects, for secrets, private paths/data, license or asset provenance, and commit author identity. An automated scanner helps but does not replace review.
- [ ] Review dependency licenses and the names/marks used in screenshots and documentation.
- [ ] If a credential was ever exposed, rotate or revoke it before treating Git cleanup as remediation.
- [ ] Verify `.gitignore` excludes build output and local-only files. Confirm the public snapshot contains only intended files with `git ls-files` or a staged-file review.
- [ ] Save a private archive of the current repository and note its final commit. Do not attach the old history, tags, or old remote to the public repository.

**Exit:** the exact tree to publish and its provenance have been reviewed.

## Phase 5 — Start a clean public history and launch

- [ ] Create a separate public repository from the approved snapshot with one initial commit. Keep the private repository and Gitea remote unchanged.
- [ ] Verify that the new repository has one root commit, no old refs/tags, the expected author identity, and only the approved files.
- [ ] Push after final review, set repository description/topics, enable appropriate security features and branch rules, then verify CI from a fresh clone.
- [ ] Tag an initial release only when its supported platforms and installation method are documented. Publish a concise announcement: the problem, what works today, limitations, and one specific invitation to contribute.

**Exit:** an independent user can discover, build, and use the public project; its history starts from the reviewed snapshot.

## Coaching and career angle

Treat this launch as evidence of engineering judgment, not a formatting exercise. The strongest portfolio story is: a working desktop app, a clear architectural map, reproducible checks, honest support boundaries, and a documented tradeoff or two. Capture one short architecture note and one before/after example from the cleanup. After launch, use real user feedback to choose the next feature or refactor; do not delay publication for a speculative rewrite.

## Decisions to make before publication

1. Public owner/forge and repository name.
2. License and confirmation that all code and assets can be released under it.
3. Supported platforms and whether the first release is source-only.
4. Contribution and security contact channels.
