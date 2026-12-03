---
# obelus-t155
title: Tune the remaining stock dark keys and secondary hover in the warm-grey palette
status: todo
type: task
priority: low
created_at: 2026-12-03T22:13:32Z
updated_at: 2026-12-03T22:13:32Z
---

Spawned by obelus-75yh (code review suggestions).

The warm-grey dark palette in crates/obelus-app/src/theme.rs leaves some gpui-kit dark keys at their near-black stock values: list.even / list.head (#17171766), table.row.border (#262626b3) and scrollbar.background. It also sets secondary_hover to #4a4745, a much bigger jump above secondary (#2f2d2b) than stock, and muted text on that surface is about 4.3:1 contrast. obelus-app does not visibly use these today; check if any gpui-kit list, table or secondary button that obelus renders looks off.

- [ ] Check list/table/scrollbar stock keys against the warm greys
- [ ] Decide whether secondary_hover should be closer to secondary
