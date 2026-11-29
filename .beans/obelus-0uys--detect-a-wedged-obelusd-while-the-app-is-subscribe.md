---
# obelus-0uys
title: Detect a wedged obelusd while the app is subscribed
status: todo
type: task
priority: low
created_at: 2026-11-29T17:39:33Z
updated_at: 2026-11-29T17:39:33Z
parent: obelus-255b
---

After subscribing, the client clears its read timeout, so a daemon that is alive but wedged (deadlocked, SIGSTOPped) leaves the app showing Connected forever, and the link thread blocks indefinitely even after its entity is dropped. Consider a heartbeat event or an idle timeout. Spawned by obelus-pr7y (code review suggestions 3 and 4).
