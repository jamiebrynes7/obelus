---
# obelus-qsu4
title: Guard obelusd startup with a lock file
status: completed
type: task
priority: low
created_at: 2026-11-29T12:17:56Z
updated_at: 2026-11-29T12:59:55Z
parent: obelus-255b
---

bind_socket in crates/obelusd/src/daemon.rs probes then unlinks a stale socket (check-then-act). Two daemons starting together can unlink each other's socket, leaving one unreachable. Hold an flock on <root>/obelusd.lock for the process lifetime. From code review of obelus-c3u2.

## Summary of Changes

obelusd now takes an exclusive flock on <root>/obelusd.lock (InstanceLock, std File::try_lock) before touching the store or socket and holds it for the process lifetime; a held lock means StartError::AlreadyRunning. With the lock held, any existing socket file is stale and is replaced unconditionally (replace_stale_socket_and_bind takes the lock as a witness), removing the connect-probe check-then-act race. Root creation (0700) is one helper used by Daemon::start and Store::open, with its own StartError::CreateRoot. The spec lists obelusd.lock under <root>. A unit test pins the race (lock held, socket not yet live) and fails against the old code.
