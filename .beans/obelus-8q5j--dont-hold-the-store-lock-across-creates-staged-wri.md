---
# obelus-8q5j
title: Don't hold the store lock across create's staged write and syncs
status: todo
type: task
priority: low
created_at: 2026-12-02T09:12:34Z
updated_at: 2026-12-02T09:12:34Z
parent: obelus-255b
---

Spawned by obelus-e8a9 (review). `Queue::create` holds the `Mutex<Store>` for the whole staged write and fsyncs of a snapshot of up to 16 MiB (crates/obelusd/src/queue.rs). `decision`, which the spec says is answered from in-memory state, takes the same lock, so a slow disk during a `create` can hold an `obelus wait` poll past its 5s reply bound and make it exit 2 against a healthy daemon.

- [ ] Stage and sync the session directory outside the lock, taking it only to pick the id and to publish into the index
- [ ] Test that a `decision` is answered while a `create` is blocked on disk
