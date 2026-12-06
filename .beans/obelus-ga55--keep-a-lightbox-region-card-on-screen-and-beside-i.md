---
# obelus-ga55
title: Keep a lightbox region card on screen and beside its region
status: todo
type: task
created_at: 2026-12-06T09:30:02Z
updated_at: 2026-12-06T09:30:02Z
parent: obelus-mf3m
---

Spawned by obelus-akd7's code review. card_origin reserves a fixed 160px at the bottom of the stage, so a card being edited near the bottom can be clipped by the viewport. When zoom or pan moves a region out of view, its card is clamped to the stage edge and floats beside nothing.

## Acceptance criteria

- [ ] A card on a region near the bottom of the stage is shown whole
- [ ] A card whose region is out of view is hidden, or otherwise kept visibly attached to its region
- [ ] card_origin tests cover a region outside the stage
