---
# obelus-xjfn
title: Keep a lightbox hover card off the regions it describes
status: todo
type: task
priority: low
created_at: 2026-12-06T12:46:59Z
updated_at: 2026-12-06T12:46:59Z
parent: obelus-mf3m
---

Raised in code review of obelus-qah8.

card_origin clamps a region card onto the stage. A recorded region that is wide, or zoomed until it fills the stage, gets its hover card placed over the region under the pointer, hiding what the comment is about; it can also cover a neighbouring region's outline. A stationary pointer also keeps a hover card up after a zoom moves its region away, until the next mouse move.

- [ ] a hover card is placed above or below its region when there is no room beside it
- [ ] a zoom or pan clears hover state for regions no longer under the pointer
