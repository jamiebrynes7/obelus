---
# obelus-vtsa
title: Give each diff comment's Remove button an accessible name
status: todo
type: task
priority: low
created_at: 2026-12-02T09:52:34Z
updated_at: 2026-12-02T09:52:34Z
---

Spawned by obelus-9eub (code review suggestion). Every comment card has a button labelled just Remove, so a screen reader cannot tell them apart. gpui-component's Button has no aria_label, so this needs a wrapper or an upstream change. Name it after the anchor, e.g. 'Remove the comment on src/lib.rs · new lines 4–7'.

- [ ] Each Remove button has an accessible name naming its anchor
