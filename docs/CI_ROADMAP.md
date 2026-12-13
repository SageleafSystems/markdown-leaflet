# CI roadmap

`.github/workflows/ci.yml` and `.github/workflows/release.yml` run on
GitHub-hosted runners. Both call the shared job definitions in
`.github/workflows/bundle.yml` so the packages checked on every push and the
packages published in a release are built from the exact same steps.

## Jobs (`ci.yml`, on every push to `main` and every pull request)

| Job | What it checks |
| --- | --- |
| `check` (`ubuntu-latest`, `macos-latest`, `windows-latest`) | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, and a build. On `main`, the build is a release build. |
| `msrv` | Builds with the exact MSRV toolchain (`1.93.0`) pinned in `Cargo.toml`, so a newer language or library feature can't silently slip in. |
| `deny` | `cargo-deny` advisories/licenses/sources scan. |
| `docs` | `cargo doc --document-private-items` with warnings as errors. |
| `bundle` → `bundle-windows` | Builds a Windows x86-64 release executable, archives it with the license, then extracts it and checks `--version` on the Windows runner. The GUI needs a separate desktop test. |
| `bundle` → `bundle-macos` (`aarch64-apple-darwin`, `x86_64-apple-darwin`) | Builds and verifies the ad-hoc-signed `.app`/`.dmg`. `x86_64-apple-darwin` is cross-compiled on the arm64 runner — GitHub has no Intel macOS hosted runner, so this leg builds and packages the binary but never runs it; treat x86_64 macOS as unverified on real hardware until it's tested there. |
| `bundle` → `bundle-linux` | Builds the AppImage and smoke-tests it under Xvfb. |
| `bundle` → `bundle-linux-deb` | Builds the `.deb` with `cargo-deb` and installs it in a Debian container. |
| `bundle` → `bundle-linux-rpm` | Builds the `.rpm` with `cargo-generate-rpm` and installs it in a Fedora container. |

On `ci.yml` runs these bundle jobs build and verify the packages but discard
them — they're a correctness check, not a publishable artifact.

## Cutting a release

Use `scripts/release.sh` to bump the version, regenerate `CHANGELOG.md`,
commit, and tag (dry run by default; `--write` applies it, see the script's
own usage comment for modes). Pushing the new tag to `github` is what does
the rest: `release.yml` triggers on `v*` tags, calls `bundle.yml` again with
`upload-artifacts: true` so each bundle job also checksums its package and
uploads it as a workflow artifact, then a `publish` job downloads all of
them, renders that version's changelog section with `git cliff --latest`,
and runs `gh release create` to publish the GitHub release with every
package and its `.sha256` attached. A tag with a `-` in it (e.g.
`-alpha.N`) is published as a prerelease automatically.

The Windows asset is `markdown-leaflet-v<VERSION>-windows-x86_64.zip` with a matching `.zip.sha256`. It is a portable executable archive; see [Installing](INSTALLING.md) for checksum and launch steps and [Manual test notes](MANUAL_TEST.md) for the desktop check.

Watch it with `gh run list --workflow=release.yml` / `gh run watch`. If a
leg fails, fix the problem and re-push — `gh release create` on an existing
tag with no release errors out, so delete the partial release first with
`gh release delete <tag>` (the tag itself stays) before retrying.
