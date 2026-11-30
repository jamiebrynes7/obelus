---
# obelus-j0m8
title: Bound the growth of obelus log files
status: todo
type: task
priority: low
created_at: 2026-11-30T11:08:00Z
updated_at: 2026-11-30T11:08:00Z
parent: obelus-255b
---

Spawned by obelus-qqsc. obelus-app appends to `obelus-app.log` without rotating it, and gpui's `log` output goes there too. launchd's `obelusd.log` also grows without bound. Pick a bound: rotate in-process, have newsyslog/launchd rotate it, or truncate at startup.

- [ ] Choose and implement a rotation or truncation policy for both log files
