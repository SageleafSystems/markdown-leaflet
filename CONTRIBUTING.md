# Contributing

Thanks for helping improve Markdown Preview. For a bug or feature request, open a GitHub issue with the operating system, the behavior you saw, and a small Markdown example when relevant. Remove private content from examples and screenshots.

## Development

Install Rust and Cargo. From the repository root:

```sh
cargo run --locked -- path/to/a/markdown/folder
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Use `cargo fmt --all` before submitting. The CI workflow runs the same checks. If you change a visible flow, describe the manual steps you tried and the OS in your pull request; [docs/MANUAL_TEST.md](docs/MANUAL_TEST.md) is the release checklist. A small focused change with an example of the behavior is easiest to review.

The code map is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). Folder navigation and search are a useful first area to explore: [src/folder.rs](src/folder.rs) contains the rules and tests, while [src/app.rs](src/app.rs) connects them to the interface.

Community support is currently best effort. Please keep reports and reviews specific and respectful.
