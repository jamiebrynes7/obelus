---
# obelus-xp20
title: Tie the instance lock's lifetime to the store that relies on it
status: completed
type: task
priority: normal
created_at: 2026-12-03T11:01:48Z
updated_at: 2026-12-03T20:36:58Z
---

Spawned from obelus-xo5g's code review. Store::open borrows &InstanceLock as proof of exclusive ownership of the obelus home, but the lock lives in Daemon and is released when Daemon drops (field order drops _instance before listener and queue), while Arc<Queue>/Store can outlive Daemon in connection tasks and spawn_blocking closures. Since obelus-xo5g the lock is released reliably at that drop, so a store may still be live after the lock is gone. Harmless today (the process exits in production; Runtime::drop waits in tests), but the guarantee is not in the types.

- [x] Have Store (or Queue) own the InstanceLock (or an Arc of it) instead of borrowing it at open, so the lock cannot be released while any store handle exists

## Summary of Changes

Store::open now takes an Arc<InstanceLock> and keeps it, so every Store (and every Arc<Queue> holding one, in connection tasks and spawn_blocking closures) keeps the obelus home locked. Daemon shares the same Arc, declared after its listener, because the listener's stale-socket replacement also relies on owning the home. Tests pin both: the lock is held until the store is dropped, and until the daemon is dropped.
