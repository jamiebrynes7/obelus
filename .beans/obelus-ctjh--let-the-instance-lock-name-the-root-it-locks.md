---
# obelus-ctjh
title: Let the instance lock name the root it locks
status: todo
type: task
created_at: 2026-12-03T20:36:58Z
updated_at: 2026-12-03T20:36:58Z
---

Spawned from obelus-xp20's code review. Store::open(root, Arc<InstanceLock>) accepts any lock with any root, so a lock held on one obelus home can vouch for a store opened at another. Have InstanceLock record the root it acquired and expose it, and have Store::open take its root from the lock so a mismatched pair cannot be built.

- [ ] InstanceLock remembers the root it locked
- [ ] Store::open derives its root from the lock instead of taking both
