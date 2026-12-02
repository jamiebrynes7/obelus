---
# obelus-g211
title: Tell an outage apart from a daemon that answered wrongly in the sidebar
status: todo
type: task
priority: low
created_at: 2026-12-02T20:46:45Z
updated_at: 2026-12-02T20:46:45Z
---

Spawned by obelus-uj8e (ontology review, pre-existing finding).

`Connection::Disconnected { reason: String }` in obelus-app's daemon link flattens `ClientError` the same way `OpenSession::Unavailable` used to. The sidebar says "obelusd is not reachable. Retrying…" for every error, including `VersionMismatch` or a rejected handshake, which retrying will not fix. `ClientError::means_daemon_gone` (added in obelus-uj8e) is the partition to reuse.

## Acceptance criteria
- [ ] The sidebar distinguishes obelusd being gone (retrying) from a daemon that answered with something retrying will not fix
