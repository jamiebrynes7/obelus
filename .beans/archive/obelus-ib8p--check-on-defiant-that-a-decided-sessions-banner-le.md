---
# obelus-ib8p
title: Check on defiant that a decided session's banner leaves Notification Center
status: completed
type: task
priority: normal
created_at: 2026-12-11T17:28:57Z
updated_at: 2026-12-16T12:16:05Z
parent: obelus-fww2
---

Spawned by obelus-m4nw, which withdraws a session's banner once it is decided or pruned. That needs a deployed build to check, so it was split out to run after the change lands.

Todo:
- [x] After darwin-rebuild deploys obelus-m4nw, file a session, see its banner, decide it in Obelus.app, and confirm the banner leaves Notification Center

## Summary of Changes

Checked on defiant on 2026-12-16 after darwin-rebuild deployed obelus-m4nw (b9182c7). The running obelusd was the new build (/nix/store/xkarv34…-obelus-0.1.0, which contains removeDeliveredNotificationsWithIdentifiers). Filed test document session ob-ua32bk, its banner appeared, and when it was decided in Obelus.app the banner left Notification Center. No code changes.
