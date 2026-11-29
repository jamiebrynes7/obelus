---
# obelus-8ie6
title: Test that a lagging subscriber is disconnected and can resubscribe
status: todo
type: task
priority: low
created_at: 2026-11-29T17:39:33Z
updated_at: 2026-11-29T17:39:33Z
parent: obelus-255b
---

obelusd closes a subscriber that falls more than EVENT_BACKLOG (256) events behind, but nothing tests it because the backlog is a private constant. Let the test harness set a small backlog and pin down disconnect-then-resubscribe. Spawned by obelus-pr7y.
