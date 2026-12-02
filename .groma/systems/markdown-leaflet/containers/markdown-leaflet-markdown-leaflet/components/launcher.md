---
type: C4 Component
title: Detached launcher
status: stable
groma:
  id: launcher
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/process/launcher.rs
      symbol: spawn_detached
    - scanner: rust
      file: src/process/mode.rs
      symbol: detached_child_args
    - scanner: rust
      file: src/process/readiness.rs
    - scanner: rust
      file: src/process/mod.rs
description: Launches and tracks a detached child process
---

The detached-launcher lifecycle (issue #83 Milestone 2). mode.rs holds Mode (foreground vs. detached, what domain/cli.rs::parse resolves --foreground/--detached into) and detached_child_args, which builds the argv a detached parent passes to the child it spawns. launcher.rs::spawn_detached starts that child with no terminal attached and in its own session/process group, then blocks on the readiness handshake in readiness.rs rather than reporting success as soon as spawn() returns. A spawned-but-crashed child is reported as a failure, not a success.
