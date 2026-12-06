---
# obelus-t6xj
title: Derive the lightbox's read-only mode from the live decision
status: todo
type: task
priority: low
created_at: 2026-12-06T12:46:59Z
updated_at: 2026-12-06T12:46:59Z
parent: obelus-mf3m
---

Raised in the ontological review of obelus-qah8 (a pre-existing finding).

LightboxMode (which tools the toolbar offers) is captured once when the lightbox opens, from decidable_session. The regions and the editable flag follow the live OpenDecision on every render. They agree today only because the window moves away from a session as soon as it leaves pending (follow_open_session_out_of_pending). If that ever changes, a lightbox opened while drafting would keep the Region tool over a decided session.

- [ ] the toolbar's tools and the region content come from one source
- [ ] a test pins a session decided under an open lightbox
