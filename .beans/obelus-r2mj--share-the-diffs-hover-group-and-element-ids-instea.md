---
# obelus-r2mj
title: Share the diff's hover group and element ids instead of repeating strings
status: todo
type: task
priority: low
created_at: 2026-12-17T20:16:48Z
updated_at: 2026-12-17T20:16:48Z
parent: obelus-zkkb
---

Found in the concept review of obelus-idkd; just as true before it.

The hover group name `diff-line` is written in both obelus-diff and obelus-app. If either changes, the start-comment button stays invisible with no compile error. The row, gutter and source ids are likewise repeated in obelus-app's tests and UI scenarios.

## Acceptance criteria

- [ ] obelus-diff exports the hover group name and obelus-app uses it
- [ ] Tests and scenarios take the row, gutter and source ids from obelus-diff's test support
