---
# obelus-pzsz
title: Keep a deeply nested markdown snapshot from crashing or hanging the app
status: todo
type: bug
priority: low
created_at: 2026-11-30T19:59:03Z
updated_at: 2026-11-30T23:27:17Z
---

Spawned by obelus-hysz.

markdown-rs (`to_mdast`, and dropping its tree) recurses once per nesting level. On a 2 MiB stack a snapshot of 10,000 `>` characters overflows the stack and aborts Obelus.app the moment the session is opened. With a 256 MiB stack, 100k+ levels did not finish parsing within 20 minutes, so parse time also grows superlinearly. Snapshots can be up to 16 MiB (`MAX_REQUEST_BYTES`).

The crash only happens when the session is opened, not at startup, so the app does not crash-loop.

## Options
- Reject a snapshot before parsing when its container nesting goes past a bound, and show it as unrenderable (raw text plus a banner, like obelus-0axh's unparseable patch).
- Parse on a dedicated thread with a large stack, plus a time bound.
- Reject over-deep docs at filing time in the CLI (`obelus annotate`).

## Acceptance criteria
- [ ] Opening a session whose snapshot is `">".repeat(100_000)` neither aborts nor hangs the app
- [ ] Covered by a committed test
