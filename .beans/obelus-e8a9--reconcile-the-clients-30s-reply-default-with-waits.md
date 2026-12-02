---
# obelus-e8a9
title: Reconcile the client's 30s reply default with wait's 5s poll ceiling
status: todo
type: task
created_at: 2026-12-02T08:48:07Z
updated_at: 2026-12-02T08:48:07Z
parent: obelus-255b
---

Spawned by obelus-lsb7 (ontological review, entrenched). The spec (Protocol) says every request but `subscribe` gets a prompt reply, bounded by "the same short timeout". obelus-client's `DEFAULT_REPLY_TIMEOUT` is 30s (used by `submit` and the app), while `obelus wait` now bounds each poll by `POLL_REPLY_CEILING` = 5s. A daemon stalled for 10s is "not answering" to `wait` (exit 2) but answering to `review` and the app.

- [ ] Decide: lower `DEFAULT_REPLY_TIMEOUT` to the short value and have `wait` reuse it (check `create` with a large snapshot fits), or keep two bounds on purpose and amend the spec to say why
- [ ] Apply the decision in code or spec
