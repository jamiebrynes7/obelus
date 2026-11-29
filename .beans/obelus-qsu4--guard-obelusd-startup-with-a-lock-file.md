---
# obelus-qsu4
title: Guard obelusd startup with a lock file
status: todo
type: task
priority: low
created_at: 2026-11-29T12:17:56Z
updated_at: 2026-11-29T12:17:56Z
parent: obelus-255b
---

bind_socket in crates/obelusd/src/daemon.rs probes then unlinks a stale socket (check-then-act). Two daemons starting together can unlink each other's socket, leaving one unreachable. Hold an flock on <root>/obelusd.lock for the process lifetime. From code review of obelus-c3u2.
