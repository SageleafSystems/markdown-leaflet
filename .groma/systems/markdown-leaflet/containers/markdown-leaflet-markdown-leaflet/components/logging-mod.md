---
type: C4 Component
title: Logging
status: stable
groma:
  id: logging-mod
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/logging/mod.rs
    - scanner: rust
      file: src/logging/rotation.rs
description: Wires the process's tracing subscriber and log rotation
---

Wires the process's one tracing subscriber (init, called once from main before anything else runs): human-readable or JSON (LogFormat) to the terminal (foreground only, unless --quiet) and to a rotating file (always, unless --no-file-log). LogLevel, LogFormat, and LogOptions are the CLI-facing flag types. rotation.rs holds the daily-rotation/7-day-retention policy (tracing_appender rotates by schedule only; prune is the age-based backstop run on every init). Every call site names its subsystem with a context field.
