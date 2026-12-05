---
# obelus-qah8
title: Show a decided session's image regions
status: todo
type: task
priority: normal
created_at: 2026-12-05T18:45:17Z
updated_at: 2026-12-05T18:45:17Z
parent: obelus-mf3m
blocked_by:
    - obelus-akd7
---

**Spec:** `docs/specs/2026-12-05-image-region-comments.md` — §App: lightbox (decided session), §App: inline images

## What to build

A reviewer reopening a decided session sees where its region comments were, on the inline images and in a read-only lightbox.

## Acceptance criteria

- [ ] Inline images in a decided session outline the recorded decision's regions
- [ ] The lightbox in a decided session offers only zoom and pan, outlines the recorded regions, and shows a region's comment on hover
- [ ] No region can be drawn or edited in a decided session
- [ ] A UI scenario renders a decided session with image regions
