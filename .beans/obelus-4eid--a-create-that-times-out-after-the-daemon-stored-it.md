---
# obelus-4eid
title: A create that times out after the daemon stored it leaves a duplicate on retry
status: todo
type: bug
priority: low
created_at: 2026-12-02T09:12:34Z
updated_at: 2026-12-02T09:12:34Z
parent: obelus-255b
---

Spawned by obelus-e8a9 (review). `create` is not idempotent: if the client's 30s reply bound (DEFAULT_REPLY_TIMEOUT) expires while obelusd is still storing the snapshot, the daemon's blocking task finishes and stores the session anyway, but `obelus review`/`annotate` exit 2. An agent that retries files a duplicate. The spec (Protocol) names this as the reason the bound is 30s rather than 5s, which makes it rarer but not impossible.

- [ ] Decide on a fix (e.g. a client-chosen idempotency key on `create`, or accept the risk and document it)
- [ ] Apply it
