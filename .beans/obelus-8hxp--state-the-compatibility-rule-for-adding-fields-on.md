---
# obelus-8hxp
title: State the compatibility rule for adding fields on the wire
status: todo
type: task
priority: low
created_at: 2026-12-02T16:10:53Z
updated_at: 2026-12-02T16:10:53Z
---

Spawned by obelus-hcp3 (ontological review, pre-existing).

The spec's Protocol section now states that adding a value to any closed enum on the wire bumps PROTOCOL_VERSION, but says nothing about fields. In practice adding a field is backward compatible (no type uses `deny_unknown_fields`, and some fields are optional through `serde(default)`, e.g. crates/obelus-protocol/src/decision.rs), but this is unstated.

- [ ] Add one sentence to the spec's Protocol section stating whether adding a field bumps the version (and that an old client ignores unknown fields / a new one defaults missing ones)
