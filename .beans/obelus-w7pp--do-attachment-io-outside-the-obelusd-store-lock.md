---
# obelus-w7pp
title: Do attachment I/O outside the obelusd store lock
status: todo
type: task
priority: low
created_at: 2026-12-06T00:00:41Z
updated_at: 2026-12-06T00:00:41Z
parent: obelus-mf3m
---

Raised in review of obelus-3zeb.

Queue::attach and Queue::attachment hold the global store mutex while writing/fsyncing or reading up to ~12 MiB of image bytes, so every list/get/decide/subscribe on every connection waits behind one image transfer. Once the app fetches several attachments per doc (obelus-5h5x) this serialises daemon traffic.

Resolve the path (or reserve the attach slot) under the lock and do the I/O outside it: a staging directory has a single writer, and committed attachment files are immutable until pruned.

- [ ] attach and attachment do their file I/O without holding the store lock
- [ ] a test shows a list answered while a large attachment is being read
