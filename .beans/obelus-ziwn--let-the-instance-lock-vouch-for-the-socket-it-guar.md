---
# obelus-ziwn
title: Let the instance lock vouch for the socket it guards
status: todo
type: task
created_at: 2026-12-04T18:58:02Z
updated_at: 2026-12-04T18:58:02Z
---

Spawned from obelus-ctjh's ontological review. replace_stale_socket_and_bind(_held: &InstanceLock, socket: PathBuf) in crates/obelusd/src/daemon.rs takes the lock as proof of owning the home but the socket path separately, so a lock held on one home could vouch for replacing another home's socket — the same mismatch obelus-ctjh removed from Store::open. Decide between having the lock carry the Home (InstanceLock::acquire(&Home), home().socket()) or deriving the socket from instance.root() (which would duplicate Home::socket's layout).

- [ ] Choose how the lock names the socket it guards
- [ ] replace_stale_socket_and_bind derives its socket from the lock
