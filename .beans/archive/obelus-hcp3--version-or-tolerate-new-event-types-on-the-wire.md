---
# obelus-hcp3
title: Version or tolerate new event types on the wire
status: completed
type: task
priority: normal
created_at: 2026-12-02T10:37:48Z
updated_at: 2026-12-02T16:12:44Z
---

Spawned by obelus-vqx3 (ontological review).

The spec's rule that a new wire value bumps the protocol version is written only for error codes (spec Protocol section), but `Event` is also a closed, internally tagged serde enum. obelus-vqx3 added `pruned` (and earlier 2e63fe5 added `decided`) without a bump, so an older client talking to a newer daemon fails to decode the event, treats the link as lost, and resubscribes (showing Disconnected).

Decide one:
- [x] Widen the spec rule to every tagged enum on the wire and bump `PROTOCOL_VERSION` for new events, or
- [x] ~~declare events additive and have clients skip unknown event types instead of failing.~~ (not chosen)

## Summary of Changes

Chose the version bump (user decision). `PROTOCOL_VERSION` goes 1 → 2 to cover the `decided` and `pruned` events that landed after v1. The spec's Protocol section now applies the version-bump rule to every closed enum on the wire, including nested payload enums, rather than only to error codes. It says the hello's own shape is frozen across versions, and explains why clients do not skip unknown events. The CLI's version-mismatch fixture now uses `PROTOCOL_VERSION` instead of a hard-coded 1.
