---
# obelus-hcp3
title: Version or tolerate new event types on the wire
status: todo
type: task
created_at: 2026-12-02T10:37:48Z
updated_at: 2026-12-02T10:37:48Z
---

Spawned by obelus-vqx3 (ontological review).

The spec's rule that a new wire value bumps the protocol version is written only for error codes (spec Protocol section), but `Event` is also a closed, internally tagged serde enum. obelus-vqx3 added `pruned` (and earlier 2e63fe5 added `decided`) without a bump, so an older client talking to a newer daemon fails to decode the event, treats the link as lost, and resubscribes (showing Disconnected).

Decide one:
- [ ] Widen the spec rule to every tagged enum on the wire and bump `PROTOCOL_VERSION` for new events, or
- [ ] declare events additive and have clients skip unknown event types instead of failing.
