---
# obelus-llna
title: Carry a banner's session id in one place
status: todo
type: task
priority: low
created_at: 2026-12-11T17:28:57Z
updated_at: 2026-12-11T17:28:57Z
parent: obelus-fww2
---

Spawned by obelus-m4nw's ontological review.

A posted banner carries its session id twice: as the request identifier (`Banner::identifier`, used by `withdraw_delivered` to remove it once decided or pruned) and as the `url` in its userInfo (used by `route_click` to open the session). Both come from `session.metadata.id` in `Banner::for_session` (`crates/obelusd/src/notification_center.rs`), so they cannot drift today, but two consumers trust different copies.

Have click routing read the session from the request identifier, so a banner has one carrier of session identity. Update the spec's Notifications section (which documents the `url` key) and check `scripts/smoke/notifications.sh` still holds.

Todo:
- [ ] `route_click` derives the session url from the request identifier; the userInfo `url` is dropped
- [ ] Spec (Notifications) and the smoke script match
