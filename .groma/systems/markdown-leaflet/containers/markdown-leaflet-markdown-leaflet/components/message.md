---
type: C4 Component
title: Message
status: stable
groma:
  id: message
  parent: markdown-leaflet-markdown-leaflet
  code:
    - scanner: rust
      file: src/app/message.rs
description: The Message enum for all user actions and timer events
---

The Message enum carrying every user action and timer/async event. A new interaction adds a variant here and a handler in the matching app/update/ module.
