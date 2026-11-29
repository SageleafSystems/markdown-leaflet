# CI roadmap

`.github/workflows/ci.yml` runs on GitHub-hosted runners.

## Jobs

| Job | What it checks |
| --- | --- |
| `check` (`ubuntu-latest`, `macos-latest`) | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `cargo build --release`. |
| `msrv` | Builds with the exact MSRV toolchain (`1.93.0`) pinned in `Cargo.toml`, so a newer language or library feature can't silently slip in. |
| `deny` | `cargo-deny` advisories/licenses/sources scan. |
| `docs` | `cargo doc --document-private-items` with warnings as errors. |
| `bundle-macos` (`aarch64-apple-darwin`, `x86_64-apple-darwin`) | Builds and verifies the ad-hoc-signed `.app`/`.dmg`. `x86_64-apple-darwin` is cross-compiled on the arm64 runner — GitHub has no Intel macOS hosted runner, so this leg builds and packages the binary but never runs it; treat x86_64 macOS as unverified on real hardware until it's tested there. |
| `bundle-linux` | Builds the AppImage and smoke-tests it under Xvfb. |
| `bundle-linux-deb` | Builds the `.deb` with `cargo-deb` and installs it in a Debian container. |
| `bundle-linux-rpm` | Builds the `.rpm` with `cargo-generate-rpm` and installs it in a Fedora container. |

## Cutting a release

Use `scripts/release.sh` to bump the version, regenerate `CHANGELOG.md`,
commit, and tag (dry run by default; `--write` applies it, see the
script's own usage comment for modes). It stops short of building release
artifacts: once the tag is pushed, build and verify them by hand with
`scripts/bundle-linux.sh`, `scripts/bundle-linux-deb.sh`,
`scripts/bundle-linux-rpm.sh`, and `scripts/bundle-macos.sh`, then attach
them to a `gh release create` for the new tag.
