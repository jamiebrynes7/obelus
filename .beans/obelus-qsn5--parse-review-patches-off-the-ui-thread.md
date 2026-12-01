---
# obelus-qsn5
title: Parse review patches off the UI thread
status: completed
type: task
priority: normal
created_at: 2026-11-30T23:58:42Z
updated_at: 2026-12-01T12:26:28Z
---

Spawned by obelus-0axh. `ShownContent::show` runs `DiffFile::parse` on the foreground in `QueueWindow::open`, while markdown is parsed on the background executor. DiffFile is Arc-backed and Send, so the parse could move into the existing `background_spawn` (in ui/, since content/ must stay gpui-free), with only `DiffState::new` on the foreground. Worth doing if large patches (up to the 16 MiB request cap) cause visible stalls.

- [x] Patch parsing runs on the background executor
- [x] Stale loads still never create a DiffState

## Summary of Changes

`ShownContent` is now generic over its diff representation; `ParsedContent = ShownContent<Vec<DiffFile>>` is built by `ParsedContent::parse` inside the existing `background_spawn` in `QueueWindow::open`, and `ParsedContent::show` only creates the `DiffState` entity on the foreground. `OpenSession::resolve` now takes the `show` step as a closure and runs it only when the load is still current, so a stale load can structurally never create a `DiffState` (pinned by `a_dropped_load_is_never_shown`). Note: stale loads now still pay for parsing their patch off-thread (as markdown already did); only entity creation is skipped, which supersedes obelus-0axh's "stale loads skip parsing". Follow-up: obelus-cdi6.
