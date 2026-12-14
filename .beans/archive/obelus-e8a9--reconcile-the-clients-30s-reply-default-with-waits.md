---
# obelus-e8a9
title: Reconcile the client's 30s reply default with wait's 5s poll ceiling
status: completed
type: task
priority: normal
created_at: 2026-12-02T08:48:07Z
updated_at: 2026-12-02T09:12:39Z
parent: obelus-255b
---

Spawned by obelus-lsb7 (ontological review, entrenched). The spec (Protocol) says every request but `subscribe` gets a prompt reply, bounded by "the same short timeout". obelus-client's `DEFAULT_REPLY_TIMEOUT` is 30s (used by `submit` and the app), while `obelus wait` now bounds each poll by `POLL_REPLY_CEILING` = 5s. A daemon stalled for 10s is "not answering" to `wait` (exit 2) but answering to `review` and the app.

- [ ] Decide: lower `DEFAULT_REPLY_TIMEOUT` to the short value and have `wait` reuse it (check `create` with a large snapshot fits), or keep two bounds on purpose and amend the spec to say why
- [x] Apply the decision in code or spec

## Summary of Changes

Decision (user): keep two reply bounds on purpose. The spec's Protocol section no longer claims one shared short timeout; it says the bound is chosen per caller and why. `obelus wait` bounds each poll reply by the time left, clamped to [1s, 5s] (POLL_REPLY_CEILING), because a false timeout there costs only a re-run of wait. Every other connection bounds each non-subscribe reply by 30s (DEFAULT_REPLY_TIMEOUT), because `create` stores up to 16 MiB durably before replying and a false timeout would make the agent file a duplicate. No code change.

Follow-ups: obelus-4eid (create timeout can still duplicate), obelus-8q5j (store lock held across create's disk I/O stalls decision).
