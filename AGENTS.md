# Repository guide for coding agents

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) when changing behavior or adding a feature. Read [DESIGN.md](docs/DESIGN.md) when changing the interface.

For each code change, run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`. Record the OS and manual steps for visible behavior; automated tests do not validate the desktop appearance.

Keep filesystem and folder rules in their existing modules. Add a `Message` in `app.rs` for new user actions, and put the state transition in `State::update`. Keep the `iced` views focused on rendering current state.
