---
# obelus-w7pp
title: Do attachment I/O outside the obelusd store lock
status: completed
type: task
priority: low
created_at: 2026-12-06T00:00:41Z
updated_at: 2026-12-06T13:16:35Z
parent: obelus-mf3m
---

Raised in review of obelus-3zeb.

Queue::attach and Queue::attachment hold the global store mutex while writing/fsyncing or reading up to ~12 MiB of image bytes, so every list/get/decide/subscribe on every connection waits behind one image transfer. Once the app fetches several attachments per doc (obelus-5h5x) this serialises daemon traffic.

Resolve the path (or reserve the attach slot) under the lock and do the I/O outside it: a staging directory has a single writer, and committed attachment files are immutable until pruned.

- [x] attach and attachment do their file I/O without holding the store lock
- [x] a test shows a list answered while a large attachment is being read

## Summary of Changes

Queue::attach now takes the store lock only to prepare (validate, inspect, resolve the staged path) and to record. The bytes are written in between by PreparedAttachment::write, through write_staged_file (create_new + fsync). A second racing attach of the same name loses at create_new and gets AlreadyAttached. Queue::attachment resolves a CommittedAttachment under the lock and reads it outside. A session pruned in between reads as UnknownSession, not a storage failure. PreparedAttachment and WrittenAttachment carry their session id, so record_attachment cannot land on the wrong session, and Queue no longer touches the filesystem. A FIFO-backed test holds a read open and shows list answering within 5s; it fails with Err(Timeout) when the lock is held across the read. Follow-up: obelus-f864 (discard/commit racing an in-flight attach).
