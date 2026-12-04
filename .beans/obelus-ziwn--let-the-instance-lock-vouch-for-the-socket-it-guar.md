---
# obelus-ziwn
title: Let the instance lock vouch for the socket it guards
status: completed
type: task
priority: normal
created_at: 2026-12-04T18:58:02Z
updated_at: 2026-12-04T21:33:27Z
---

Spawned from obelus-ctjh's ontological review. replace_stale_socket_and_bind(_held: &InstanceLock, socket: PathBuf) in crates/obelusd/src/daemon.rs takes the lock as proof of owning the home but the socket path separately, so a lock held on one home could vouch for replacing another home's socket — the same mismatch obelus-ctjh removed from Store::open. Decide between having the lock carry the Home (InstanceLock::acquire(&Home), home().socket()) or deriving the socket from instance.root() (which would duplicate Home::socket's layout).

- [x] Choose how the lock names the socket it guards
- [x] replace_stale_socket_and_bind derives its socket from the lock

## Summary of Changes

InstanceLock is now Instance (module instance.rs): Instance::claim(&Home) -> Result<Instance, ClaimError> stores the Home it was claimed on and exposes it via home(). Because it stops being only a lock and becomes this process's exclusive claim on a Home (the one obelusd instance for it), the user chose to rename it. replace_stale_socket_and_bind takes only the Instance and binds instance.home().socket(), so a claim on one home can no longer vouch for another home's socket. Store derives its root from instance.home().root(). The socket layout keeps a single definition in Home::socket.

The ontological review flagged StartError::Lock as keeping lock language beside ClaimError. It was left as is, deliberately, because that error names the file that failed to lock.
