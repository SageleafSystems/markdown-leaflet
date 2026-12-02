---
id: DRAFT-001
title: >-
  feat(infra): Establish self-hosted, cross-platform CI/CD runner infrastructure
  (gitea #132)
status: To Do
assignee: []
created_date: '2026-12-02T12:31:43Z'
updated_date: '2026-12-02T16:57:25Z'
labels:
  - Kind/Testing
  - Priority/Low
dependencies: []
type: feature
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Migrated from git.sageleafsystems.com/SageleafSystems/markdown-leaflet#132.

## Background

Sageleaf Systems should have the ability to build, test, package and distribute software using its own hardware without being dependent on paid third-party compute services.

GitHub-hosted runners currently satisfy the needs of our open-source projects. Self-hosted infrastructure is not an immediate requirement, but we want to establish a clear architectural direction that we can grow into as our portfolio of private and commercial software projects expands.

## Objectives

- Establish reusable, organization-level GitHub Actions runner infrastructure.
- Utilize existing hardware before acquiring dedicated servers.
- Maintain isolation between personal computing environments and CI/CD workloads.
- Support reproducible, cross-platform software builds.
- Minimize ongoing infrastructure costs and maintenance.
- Keep build systems portable and independent of the underlying CI/CD provider.

## Available hardware

| Host | Operating system | Architecture |
|---|---|---|
| Linux desktop | Fedora 44 | x86-64 (to be confirmed) |
| MacBook M3 | macOS | ARM64 |

## Proposed architecture

```text
SageleafSystems GitHub Organization
│
├── Public repositories
│   └── GitHub-hosted runners
│
└── Trusted private repositories
    └── Sageleaf self-hosted runner group
        │
        ├── Fedora 44 workstation
        │   └── KVM/QEMU virtual machine
        │       ├── GitHub Actions runner
        │       ├── Rootless Podman
        │       └── Project-specific build containers
        │
        └── MacBook M3
            └── Isolated macOS environment
                ├── GitHub Actions runner
                ├── Native ARM64 toolchain
                └── macOS build and packaging tools
```

GitHub Actions provides the orchestration layer. Sageleaf Systems provides the compute infrastructure.

Repository-owned scripts remain responsible for compiling, testing and packaging software.

## Linux runner

### Preferred implementation

Run the GitHub Actions runner inside a dedicated KVM/QEMU virtual machine on the Fedora host.

Install rootless Podman inside the VM to provide reproducible, project-specific build environments.

This separates two concerns:

- **Virtualization:** Isolation of CI/CD workloads from the personal workstation.
- **Containerization:** Reproducibility and management of build dependencies.

### Requirements

- Provision the VM using KVM/QEMU and libvirt.
- Use a supported Linux guest distribution.
- Run the GitHub Actions runner under an unprivileged service account.
- Manage the runner through systemd.
- Configure automatic VM startup, with a documented manual override.
- Set configurable CPU, memory and storage limits.
- Use rootless Podman for containerized builds.
- Support persistent, project-scoped dependency and compiler caches.
- Support pinned, version-controlled build container images.
- Do not mount personal host directories into the VM.
- Do not expose host-level container sockets or administrative credentials.

### Alternative implementation

A rootless Podman container running directly on Fedora may be evaluated as a lightweight alternative for trusted workloads.

The VM-based approach is preferred where stronger workload isolation is required.

## macOS runner

### Preferred implementation

Provision an isolated ARM64 macOS environment on the MacBook M3, preferably through native macOS virtualization.

A dedicated, non-administrative macOS user may be used as an interim solution for trusted workloads.

### Requirements

- Support native Apple Silicon builds.
- Install and configure the necessary Xcode command-line tools.
- Support Rust and other project-specific toolchains.
- Support macOS application bundling and distribution.
- Manage the runner lifecycle through launchd or VM lifecycle tooling.
- Keep signing credentials separate from personal credentials.
- Document sleep, reboot and login-related availability limitations.
- Evaluate Intel-target cross-compilation where required.

Podman-based Linux containers are not a substitute for a native macOS build environment.

## Runner registration and routing

Register runners at the SageleafSystems organization level, subject to available organization permissions and runner-group capabilities.

Restrict access to explicitly approved private repositories.

| Runner name | Default labels | Custom labels |
|---|---|---|
| `sageleaf-linux-01` | `self-hosted`, `Linux`, `X64` | `sageleaf`, `native-build`, `isolated-vm` |
| `sageleaf-macos-01` | `self-hosted`, `macOS`, `ARM64` | `sageleaf`, `native-build`, `apple-silicon` |

Example workflow routing:

```yaml
jobs:
  build-linux:
    runs-on: [self-hosted, Linux, X64, sageleaf]

  build-macos:
    runs-on: [self-hosted, macOS, ARM64, sageleaf]
```

Workflows should target capabilities through labels rather than individual physical machines.

Additional runners should be introduced without requiring structural changes to existing workflows.

## Security requirements

- [ ] Restrict persistent self-hosted runners to trusted private repositories.
- [ ] Never execute untrusted public pull-request workloads on persistent personal infrastructure.
- [ ] Apply least-privilege permissions to runner accounts and workflow tokens.
- [ ] Do not expose personal SSH keys, browser sessions, keychains or home directories.
- [ ] Do not expose privileged host sockets to build workloads.
- [ ] Keep registration tokens and credentials out of source control.
- [ ] Establish a runner update and security-patching procedure.
- [ ] Establish workspace cleanup and cache-isolation procedures.
- [ ] Restrict unnecessary network access, including access to personal network resources.
- [ ] Document runner removal and credential-revocation procedures.

A container or dedicated user alone must not be treated as a complete security boundary.

## Infrastructure repository

Maintain infrastructure configuration, provisioning scripts and operational documentation in a private repository.

```text
infrastructure/
├── README.md
├── runners/
│   ├── linux/
│   │   ├── config/
│   │   ├── provision-vm.sh
│   │   ├── bootstrap.sh
│   │   └── health-check.sh
│   └── macos/
│       ├── config/
│       ├── bootstrap.sh
│       └── health-check.sh
├── build-images/
│   └── rust-linux/
│       └── Containerfile
├── workflows/
│   ├── runner-smoke-test.yml
│   └── examples/
├── scripts/
│   ├── register-runner.sh
│   └── remove-runner.sh
└── docs/
    ├── ARCHITECTURE.md
    ├── RUNBOOK.md
    ├── SECURITY.md
    └── RECOVERY.md
```

Provisioning scripts should be idempotent wherever practical. Machine-specific settings should be configurable rather than hardcoded.

## Operational requirements

- Runner status must be observable through GitHub.
- Runner logs must be accessible locally.
- Runners must support graceful shutdown and restart.
- Infrastructure must tolerate temporary host unavailability.
- Resource consumption must not unnecessarily interfere with normal workstation usage.
- Build caches must have configurable storage limits and cleanup procedures.
- Runner environments must be reconstructable from version-controlled configuration.
- No inbound internet-facing ports should be required.

## Implementation roadmap

### Phase 0: Establish portable build conventions

- [ ] Continue using GitHub-hosted runners for public projects.
- [ ] Move project-specific build and packaging logic into repository-owned scripts.
- [ ] Establish consistent artifact naming and release conventions.

### Phase 1: Bootstrap infrastructure repository

- [ ] Create private infrastructure repository.
- [ ] Document architecture and security model.
- [ ] Create runner naming and labeling conventions.
- [ ] Create cross-platform smoke-test workflow.

### Phase 2: Establish Linux runner

- [ ] Provision dedicated Linux VM.
- [ ] Configure rootless Podman.
- [ ] Install and register GitHub Actions runner.
- [ ] Configure systemd service.
- [ ] Validate containerized Rust builds.
- [ ] Validate resource limits, restart behavior and workspace cleanup.

### Phase 3: Establish macOS runner

- [ ] Evaluate macOS virtualization options.
- [ ] Provision isolated ARM64 build environment.
- [ ] Install and register GitHub Actions runner.
- [ ] Configure service lifecycle.
- [ ] Validate native builds and application packaging.

### Phase 4: Operationalize

- [ ] Configure organization-level repository access.
- [ ] Establish maintenance and recovery procedures.
- [ ] Execute cross-platform build matrix.
- [ ] Validate runner replacement and reconstruction.
- [ ] Integrate a trusted private project.

### Phase 5: Scale as needed

- Disposable per-job runner environments.
- Additional physical build nodes.
- Automated runner provisioning.
- Centralized monitoring.
- Dedicated release-signing environments.
- Shared build-cache infrastructure.

## Acceptance criteria

- [ ] Linux and macOS runners are independently registered and operational.
- [ ] A trusted private repository can execute a cross-platform workflow on both runners.
- [ ] Linux builds execute inside controlled Podman environments.
- [ ] CI/CD workloads cannot access personal host files or credentials through configured mounts or permissions.
- [ ] Public repositories cannot schedule jobs on the persistent runner infrastructure.
- [ ] Runner installations can be reconstructed using documented procedures.
- [ ] Build scripts execute without being coupled to self-hosted infrastructure.
- [ ] No recurring paid compute service is required for normal operation.

## Out of scope

- Kubernetes or cluster orchestration.
- High-availability infrastructure.
- Untrusted multi-tenant workloads.
- Dedicated server purchases.
- Replacing GitHub-hosted runners for open-source projects.
- Automatic scaling before workload demand warrants it.

## Definition of done

Sageleaf Systems has a documented, reproducible and appropriately isolated cross-platform build infrastructure capable of serving trusted private software projects using company-controlled hardware.

The infrastructure can grow incrementally without requiring application repositories to redesign their build systems.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Needs scoping during execution: read the full Gitea issue body for the detailed background and requirements before starting
<!-- AC:END -->
