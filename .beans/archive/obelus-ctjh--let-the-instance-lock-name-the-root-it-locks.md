---
# obelus-ctjh
title: Let the instance lock name the root it locks
status: completed
type: task
priority: normal
created_at: 2026-12-03T20:36:58Z
updated_at: 2026-12-04T18:59:32Z
---

Spawned from obelus-xp20's code review. Store::open(root, Arc<InstanceLock>) accepts any lock with any root, so a lock held on one obelus home can vouch for a store opened at another. Have InstanceLock record the root it acquired and expose it, and have Store::open take its root from the lock so a mismatched pair cannot be built.

- [x] InstanceLock remembers the root it locked
- [x] Store::open derives its root from the lock instead of taking both

## Summary of Changes

InstanceLock now records the root it was acquired on and exposes it as root(). Store::open takes only the Arc<InstanceLock> and reads its root from it; Store no longer keeps a separate root field, so a store and its lock cannot name different homes. Daemon::start reports the root from the lock in StartError::OpenStore. The socket-replacement helper still takes its socket separately from the lock; that is filed as obelus-ziwn.
