---
type: C4 Component
title: Subscription
status: stable
groma:
  id: subscription
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/subscription.rs
      symbol: subscription
description: Timers, key events, and window resize subscriptions
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [src/app/subscription.rs](../../../../../../src/app/subscription.rs) | [src/app/message.rs](../../../../../../src/app/message.rs) | Publishes as Message | iced subscription |
