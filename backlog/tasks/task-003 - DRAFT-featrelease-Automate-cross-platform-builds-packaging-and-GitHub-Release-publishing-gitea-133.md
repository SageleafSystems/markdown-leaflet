---
id: TASK-003
title: >-
  DRAFT: feat(release): Automate cross-platform builds, packaging and GitHub
  Release publishing (gitea #133)
status: To Do
assignee: []
created_date: '2026-12-02T12:31:43Z'
updated_date: '2026-12-02T16:57:25Z'
labels:
  - Kind/Testing
  - Priority/Critical
dependencies: []
type: feature
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#133.

## Background

Markdown Leaflet should have a fully automated release pipeline capable of compiling, testing, packaging and distributing platform-specific binaries without requiring the developer to manually build or upload release assets.

GitHub-hosted runners will be used initially, taking advantage of the standard hosted compute available to open-source projects.

The implementation should remain compatible with future Sageleaf Systems self-hosted runner infrastructure.

## Objectives

- Eliminate manual compilation and distribution of release binaries.
- Produce consistent, versioned, platform-specific distribution packages.
- Automatically generate GitHub Releases and attach build outputs.
- Ensure release packages are built from the exact tagged source commit.
- Support local execution of build and packaging procedures.
- Reduce the operational effort required to ship new versions.
- Establish a reusable release architecture for future Sageleaf Systems applications.

## Design principles

GitHub Actions should orchestrate the build system, not be the build system.

Compilation, testing, packaging and verification logic should reside in version-controlled scripts within the application repository.

The same scripts should be executable locally, on GitHub-hosted runners and on future self-hosted infrastructure.

Avoid unnecessary coupling to a particular runner provider or host machine.

## Developer experience

The intended release process is:

1. Update the application version and changelog.
2. Commit and push the changes.
3. Create and push a versioned Git tag.
4. Allow the automated release pipeline to execute.
5. Review and publish the generated draft release.

Example:

```bash
git tag -a v0.5.0 -m "Release v0.5.0"
git push origin v0.5.0
```

No manual compilation, packaging or binary uploading should be necessary.

## Release pipeline architecture

```text
Versioned Git tag
       │
       ▼
Validate release metadata
       │
       ▼
Cross-platform build matrix
       │
       ├── Linux x86-64
       │   ├── Compile
       │   ├── Test
       │   ├── Package
       │   └── Upload artifacts
       │
       ├── macOS ARM64
       │   ├── Compile
       │   ├── Test
       │   ├── Package
       │   └── Upload artifacts
       │
       └── macOS x86-64
           ├── Compile
           ├── Test
           ├── Package
           └── Upload artifacts
       │
       ▼
Collect and verify artifacts
       │
       ▼
Generate checksums
       │
       ▼
Generate release notes
       │
       ▼
Create GitHub draft release
       │
       ▼
Attach distribution packages
       │
       ▼
Maintainer review and publication
```

## Supported targets

| Platform | Rust target | Distribution |
|---|---|---|
| Linux x86-64 | `x86_64-unknown-linux-gnu` | AppImage and/or tar.gz |
| macOS Apple Silicon | `aarch64-apple-darwin` | App bundle archive or DMG |
| macOS Intel | `x86_64-apple-darwin` | App bundle archive or DMG |

Confirm the existing supported platform matrix before implementation.

Intel macOS support should be included only if the available build environment and project dependencies support it. Native execution testing must not be claimed for cross-compiled binaries unless an appropriate test environment is available.

Additional platforms may be introduced in subsequent issues.

## Workflow structure

```text
.github/
└── workflows/
    ├── ci.yml
    └── release.yml

scripts/
├── build-linux.sh
├── build-macos.sh
├── bundle-linux.sh
├── bundle-macos.sh
├── verify-release.sh
└── checksums.sh

docs/
├── RELEASE.md
└── MANUAL_TEST.md

dist/
    # Generated distribution packages
```

This structure is proposed. Existing scripts and workflows should be reused and consolidated rather than duplicated.

## Continuous integration workflow

File: `.github/workflows/ci.yml`

### Triggers

- Pull requests.
- Pushes to the primary development branch.
- Manual workflow dispatch.

### Responsibilities

- [ ] Configure the appropriate Rust toolchain.
- [ ] Install platform-specific system dependencies.
- [ ] Restore compatible Cargo caches.
- [ ] Verify formatting with `cargo fmt`.
- [ ] Run Clippy using the project's lint policy.
- [ ] Execute automated tests.
- [ ] Verify compilation on supported platforms.
- [ ] Report failures through GitHub Actions.

CI workflows must not publish releases.

## Release workflow

File: `.github/workflows/release.yml`

### Triggers

- Push of a valid versioned Git tag matching `v*`.
- Manual dispatch with an explicit existing release tag.

### Job 1: Validate release

Validate the release before scheduling expensive build jobs.

- Confirm the tag represents a valid supported semantic version.
- Confirm the tag corresponds to the application version declared in Cargo metadata.
- Confirm the tagged commit belongs to the intended release branch.
- Extract and normalize the release version.
- Detect prerelease identifiers such as `alpha`, `beta` and `rc`.
- Reject conflicting or already-published releases.
- Export validated metadata for downstream jobs.

Example supported tags:

```text
v0.5.0
v0.5.1
v0.6.0-beta.1
v1.0.0-rc.1
```

### Job 2: Build and package

Execute platform-specific jobs in parallel using a build matrix.

Each job must:

1. Check out the exact validated release commit.
2. Install the required toolchain and system dependencies.
3. Restore compatible build caches.
4. Run applicable automated tests.
5. Compile an optimized release binary using locked dependencies.
6. Execute the platform-specific packaging script.
7. Verify the resulting distribution package.
8. Upload the package as a uniquely named workflow artifact.

Example compile command:

```bash
cargo build --release --locked --target "$TARGET"
```

A packaging script must operate on the explicitly selected release binary rather than discovering an arbitrary binary from a previous build.

Set matrix fail-fast to false so that platform failures can be diagnosed independently.

The release publishing job must require all mandatory build jobs to succeed.

### Job 3: Collect and verify

Download artifacts from all successful, required matrix jobs.

- Validate the expected artifact inventory.
- Reject missing, empty or incorrectly named distribution packages.
- Verify target architecture and executable format where practical.
- Generate SHA-256 checksums for final distribution packages.
- Ensure checksum filenames match release asset filenames.
- Produce a final release asset directory.

Checksums must be generated after all packaging, signing or notarization operations have completed.

### Job 4: Prepare release

Create a GitHub draft release using the validated tag.

- Generate release notes from the previous release and relevant repository history.
- Set release title and version.
- Set prerelease status when appropriate.
- Upload all validated platform packages.
- Upload `SHA256SUMS.txt`.
- Verify that all expected assets are attached.
- Print the release URL in the workflow summary.

Use GitHub's native release API or GitHub CLI rather than introducing an external release service.

The release must remain a draft until a maintainer explicitly publishes it.

## Artifact naming conventions

Distribution packages must use predictable filenames.

Proposed convention:

```text
markdown-leaflet-v{VERSION}-{OS}-{ARCH}.{EXT}
```

Example release assets:

```text
markdown-leaflet-v0.5.0-linux-x86_64.AppImage
markdown-leaflet-v0.5.0-linux-x86_64.tar.gz
markdown-leaflet-v0.5.0-macos-aarch64.dmg
markdown-leaflet-v0.5.0-macos-x86_64.dmg
SHA256SUMS.txt
```

Final extensions should reflect the packaging formats actually supported by the application.

Use consistent architecture identifiers:

- `x86_64`
- `aarch64`

Do not include unversioned binaries in published releases unless explicitly required by an established update mechanism.

## Build and packaging script contract

Scripts should expose a consistent interface across platforms.

Example:

```bash
./scripts/build-linux.sh \
  --target x86_64-unknown-linux-gnu \
  --version 0.5.0 \
  --output-dir ./dist
```

### Requirements

- Accept explicit target, version and output-directory arguments.
- Provide helpful usage information through `--help`.
- Exit with a nonzero status on failure.
- Produce clearly labeled diagnostic output.
- Avoid interactive prompts in CI environments.
- Avoid machine-specific absolute paths.
- Avoid requiring elevated privileges during normal builds.
- Support execution outside GitHub Actions.
- Avoid modifying application source files.
- Write generated distribution packages to the designated output directory.
- Validate required tools and dependencies before starting expensive operations.

Example output:

```text
[build]: Target x86_64-unknown-linux-gnu
[build]: Compiling markdown-leaflet v0.5.0
[bundle]: Creating Linux AppImage
[verify]: Checking packaged executable
[release]: Distribution package ready
```

## Linux distribution requirements

- Reuse the existing Linux packaging implementation where available.
- Include executable, application icon and desktop integration assets.
- Preserve Markdown file association support.
- Maintain compatibility with the project's supported Linux distributions.
- Select and document an appropriate glibc compatibility baseline.
- Avoid building against unnecessarily recent system libraries.
- Support Wayland and X11 where the application supports both.
- Verify package contents and executable permissions.
- Validate application startup in an appropriate test environment.

Prefer an explicitly versioned Linux build environment.

If containerized builds are introduced, the build environment should support standard OCI-compatible tooling, including Podman.

## macOS distribution requirements

- Reuse the existing macOS application bundling script.
- Generate an application bundle with the appropriate executable, resources and metadata.
- Include the application icon.
- Validate bundle structure and executable architecture.
- Ensure application and bundle versions match the release tag.
- Package the application bundle using the supported distribution format.
- Preserve executable permissions and required application metadata.

Code signing and notarization should be supported when appropriate credentials are available.

Production signing and notarization may be implemented in a separate follow-up issue. Unsigned builds must not be represented as signed or notarized.

## Caching strategy

Cache dependencies and compiler outputs where safe and beneficial.

Potential cache targets:

```text
~/.cargo/registry
~/.cargo/git
target/
```

Cache keys should account for:

- Operating system.
- Target architecture.
- Rust toolchain version.
- Cargo.lock contents.
- Build profile.
- Build environment version.

Release correctness must not depend on cache availability.

Release builds should not consume compiler outputs from untrusted workflows. Use appropriate cache isolation or disable shared compiler-output caching for release jobs.

## Security and permissions

- [ ] Use standard GitHub-hosted runners for public repository workloads.
- [ ] Default workflow permissions to `contents: read`.
- [ ] Grant `contents: write` only to the release publishing job.
- [ ] Pin third-party GitHub Actions to verified commit SHAs.
- [ ] Avoid exposing release credentials to pull-request workflows.
- [ ] Do not execute untrusted PR code in privileged workflow contexts.
- [ ] Protect release tags using available repository rules.
- [ ] Validate release metadata before using it in shell commands.
- [ ] Use locked Rust dependencies.
- [ ] Do not print secrets or signing credentials to workflow logs.
- [ ] Do not publish artifacts produced by unrelated workflow runs.
- [ ] Configure reasonable workflow timeouts.

## Failure handling and recovery

### Build failure

If any mandatory platform build fails:

- Do not create or publish a complete release.
- Preserve available build logs.
- Preserve relevant diagnostic artifacts.
- Identify the failed platform in the workflow summary.

### Packaging failure

If a binary compiles but packaging fails:

- Mark the corresponding matrix job as failed.
- Do not substitute an incomplete package.
- Prevent release publication.

### Upload failure

If release asset upload fails:

- Keep the release unpublished.
- Report which assets failed to upload.
- Allow the maintainer to retry the workflow.

### Workflow retry

Release preparation should be safely repeatable for the same unpublished tag.

A retry may reconcile an existing draft release and replace assets associated with that draft.

Published releases must not be silently overwritten or mutated.

Configure release concurrency by tag to prevent conflicting publication attempts.

## Release documentation

Create or update `docs/RELEASE.md` with:

- Supported platforms and architectures.
- Versioning conventions.
- Required local development tools.
- Instructions for preparing a release.
- Instructions for triggering the automated pipeline.
- Explanation of draft release review.
- Local build and packaging commands.
- Instructions for verifying downloaded packages.
- Signing and notarization status.
- Failure recovery procedures.
- Instructions for publishing prereleases.

Update `docs/MANUAL_TEST.md` with platform-specific installation and launch verification procedures.

## Future self-hosted runner compatibility

The initial implementation will use GitHub-hosted runners.

Future migration of trusted private projects to Sageleaf Systems infrastructure should require minimal changes to:

- Runner selection.
- Environment provisioning.
- Cache configuration.

Build scripts, packaging scripts, artifact conventions and release procedures should remain unchanged wherever practical.

Markdown Leaflet, as a public project, should continue using GitHub-hosted runners rather than exposing persistent personal infrastructure to untrusted contributor workloads.

## Implementation milestones

### Milestone 1: Audit and consolidate

- [ ] Review existing CI and release workflows.
- [ ] Review existing Linux and macOS packaging scripts.
- [ ] Confirm supported platform matrix.
- [ ] Identify missing build dependencies.
- [ ] Establish artifact naming conventions.
- [ ] Identify overlapping GitHub issues and dependencies.

### Milestone 2: Portable build tooling

- [ ] Implement or consolidate platform build scripts.
- [ ] Implement consistent script arguments.
- [ ] Validate local Linux builds.
- [ ] Validate local macOS builds.
- [ ] Ensure deterministic output paths.
- [ ] Implement package verification.

### Milestone 3: Cross-platform CI

- [ ] Configure hosted runner matrix.
- [ ] Configure Rust toolchain and dependencies.
- [ ] Configure caching.
- [ ] Execute platform-specific tests.
- [ ] Verify successful builds across required targets.

### Milestone 4: Release generation

- [ ] Implement release trigger and metadata validation.
- [ ] Implement release build matrix.
- [ ] Upload platform-specific workflow artifacts.
- [ ] Collect and validate distribution packages.
- [ ] Generate SHA-256 checksums.
- [ ] Generate release notes.
- [ ] Create draft GitHub Release.
- [ ] Attach verified release assets.

### Milestone 5: End-to-end validation

- [ ] Execute a test prerelease.
- [ ] Download generated packages directly from GitHub.
- [ ] Verify package checksums.
- [ ] Install and launch packages on supported platforms.
- [ ] Test a deliberately failed build.
- [ ] Test workflow retry behavior.
- [ ] Complete release documentation.

## Acceptance criteria

- [ ] Pushing a valid release tag automatically triggers the release pipeline.
- [ ] All mandatory target binaries are compiled without manual intervention.
- [ ] All mandatory distribution packages are generated automatically.
- [ ] Release packages originate from the exact tagged commit.
- [ ] Generated packages use consistent versioned filenames.
- [ ] A SHA-256 checksum manifest is generated and attached.
- [ ] A draft GitHub Release is created automatically.
- [ ] All required distribution packages are attached to the draft release.
- [ ] A failed mandatory build prevents successful release preparation.
- [ ] Retrying a failed workflow does not create conflicting releases.
- [ ] Published releases are protected against accidental replacement.
- [ ] Build and packaging scripts can execute outside GitHub Actions.
- [ ] No self-hosted infrastructure or paid compute service is required for the initial implementation.
- [ ] Release procedures are documented.
- [ ] Downloaded packages pass the applicable installation and launch tests.

## Out of scope

- Self-hosted runner provisioning.
- Windows support unless already part of the supported platform matrix.
- Package-manager distribution through Homebrew, Flatpak or distribution repositories.
- Automatic application updates.
- Production signing and notarization infrastructure.
- Fully unattended publication of stable releases.
- Deployment to third-party software marketplaces.

These capabilities may be introduced independently using the same standardized release assets.

## Definition of done

A maintainer can create and push a versioned Git tag, allow GitHub Actions to execute, and receive a complete draft GitHub Release containing verified, downloadable, platform-specific distribution packages.

The maintainer's remaining responsibility is to review, test and publish the release.

Manual binary compilation and manual distribution package uploads are no longer part of the normal release procedure.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: read the full Gitea issue body for the detailed background and requirements before starting
<!-- AC:END -->
