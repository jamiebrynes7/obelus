---
# obelus-lh2l
title: Stop launchd restarting obelusd when another instance holds the lock
status: todo
type: task
priority: low
created_at: 2026-11-30T20:36:56Z
updated_at: 2026-11-30T20:36:56Z
---

Follow-up from obelus-j5fo. programs.obelus runs obelusd with KeepAlive = true. When another obelusd (e.g. a dev cargo run against the default home) holds obelusd.lock, the LaunchAgent's obelusd exits with "already running" and launchd restarts it every ~10s, appending to ~/Library/Logs/obelus/obelusd.log indefinitely (see also obelus-j0m8).

## Acceptance criteria

- [ ] Either KeepAlive = { SuccessfulExit = false; } with obelusd exiting 0 on a held lock, or the restart loop is accepted on purpose and recorded in the spec
