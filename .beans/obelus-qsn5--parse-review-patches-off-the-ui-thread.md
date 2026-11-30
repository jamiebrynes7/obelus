---
# obelus-qsn5
title: Parse review patches off the UI thread
status: todo
type: task
created_at: 2026-11-30T23:58:42Z
updated_at: 2026-11-30T23:58:42Z
---

Spawned by obelus-0axh. `ShownContent::show` runs `DiffFile::parse` on the foreground in `QueueWindow::open`, while markdown is parsed on the background executor. DiffFile is Arc-backed and Send, so the parse could move into the existing `background_spawn` (in ui/, since content/ must stay gpui-free), with only `DiffState::new` on the foreground. Worth doing if large patches (up to the 16 MiB request cap) cause visible stalls.

- [ ] Patch parsing runs on the background executor
- [ ] Stale loads still never create a DiffState
